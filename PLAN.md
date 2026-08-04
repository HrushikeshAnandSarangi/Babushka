# Babushka — Agentic Coding IDE (TUI) Plan

## 1. Vision

Babushka is a keyboard-first, terminal-native agentic coding IDE. Like a matryoshka
doll, it stacks nested layers: editor -> project -> agent -> tools, each one
opening into the next.

The agent is a **peer, not a silent editor**: every mutation it proposes is staged
as a diff, reviewed by the user, then applied. Local-first by default; sessions
and config live on disk; no mandatory cloud dependency.

## 2. Guiding principles

- **Keyboard-first, modal** editing (vim-style normal/insert/visual).
- **Everything the agent does is reviewable**: tool calls are visible, file
  mutations land in a pending plan and require approval (with an opt-in
  auto-apply mode behind a command allow-list).
- **Local-first**: conversations, plans, and config persist to disk; works offline
  against local models.
- **Fast**: instant startup, incremental rendering, highlighting off the UI thread.
- **Single binary, single workspace** until the code demands otherwise.

## 3. Architecture overview

### 3.1 Module layout

```
babushka_tui/src/
  main.rs            entry point; runtime + terminal bootstrap
  app.rs             root App state, Mode, Focus, action dispatch, event pump
  event.rs           event enum, key parsing, tick, async bridge
  ui/
    mod.rs           render orchestration
    layout.rs        panel layout + focus management
    theme.rs         colors, styles (themed, configurable)
    panels/
      editor.rs      editor buffer view widget (code)
      explorer.rs    file tree widget
      chat.rs        agent conversation + streaming markdown
      diff.rs        staged-change review widget
      terminal.rs    embedded PTY widget
      status.rs      status bar
  editor/
    buffer.rs        text buffer: lines, cursor(s), selection, undo/redo, viewport
    syntax.rs        highlighting (tree-sitter, fallback syntect)
    keymap.rs        modal keybindings (configurable)
  project/
    tree.rs          file tree, gitignore-aware
    watch.rs         filesystem notifications (notify)
    workspace.rs     root detection, open-file registry, session persistence
  agent/
    mod.rs           agent loop + state machine
    provider.rs      LLM provider abstraction (streaming)
    message.rs       chat message model + JSONL persistence
    tools.rs         tool registry + executors
    plan.rs          proposed-edit lifecycle (propose -> approve -> apply)
  diff/
    edit.rs          edit application engine (exact-match hunks)
    render.rs        unified diff rendering
  git.rs             git status/diff/log/commit (gix or git CLI)
  command.rs         command palette + fuzzy action lookup
  config.rs          config, keymaps, themes (serde + toml)
```

### 3.2 Event model

Single event bus over a `tokio::sync::mpsc` channel. The UI renders from a
snapshot of app state; the agent and editor run as async tasks:

```
Input(KeyEvent, focused_panel)
Tick                      cursor blink / idle re-render
Fs(notify::Event)         external file changes
AgentEvent                token delta | tool_call_started | tool_call_done | message_done
TerminalEvent             PTY output bytes
Action(...)               internal commands (apply diff, open file, run tool)
```

### 3.3 Concurrency

- `tokio` runtime: agent I/O, tool exec, PTY, file watching.
- Rendering stays synchronous on the main thread; heavy work (parsing,
  highlighting) runs on a dedicated worker thread and posts `AgentEvent`/`Action`
  messages back.
- Backpressure: tool output is capped/streamed; chat history is truncated with
  context budget management.

## 4. Core subsystems

### 4.1 Editor engine

- `Buffer`: line-based text (`Vec<String>` lines) + cursor, selection ranges,
  multi-viewport support.
- Undo/redo as grouped command stacks (per keystroke run).
- Syntax highlighting: tree-sitter incremental parse on a worker; syntect as a
  lightweight fallback for languages without a tree-sitter grammar.
- Modal keymap: normal / insert / visual. Remappable via config file.
- Multiple buffers in a tab bar; workspace session persists open files and cursor
  positions across launches.

### 4.2 Project layer

- File tree filtered by `.gitignore`; lazy directory expansion.
- Fuzzy file open (nucleo).
- `notify` watcher detects external edits; UI prompts to reload conflicting
  buffers.
- Workspace root auto-detected (git root, `Cargo.toml`, `package.json`, ...).

### 4.3 Agent

State machine: `Idle -> Running -> AwaitingApproval -> Idle` (plus `Error`, `Cancelled`).

- **Provider abstraction**: streaming chat completions over
  Anthropic / OpenAI / OpenRouter / local (Ollama). Model and keys configured via
  config file and env vars.
- **Tool protocol**: JSON-schema tool descriptions sent to the model; the agent
  requests calls, the app executes them and streams results back.
- **Tools (v0)**: `read_file`, `edit_file` (exact-match hunks), `write_file`,
  `list_dir`, `grep`, `run_command`, `web_search` (opt-in). Extensible registry.
- **Context assembly**: workspace tree, open buffers, git status, terminal tail;
  the agent may request file contents on demand.
- **Rendering**: tokens stream into the chat panel; tool calls render as
  collapsible cards with status/exit code; command output appears in the terminal
  panel.
- **Persistence**: append-only JSONL per project (`.babushka/session.jsonl` or
  XDG data dir); sessions can be resumed and replayed.

### 4.4 Approval / diff flow (the safety core)

1. Agent emits `EditRequest` -> staged into a `Plan` (never written to disk).
2. Diff panel shows colorized unified hunks with origin context.
3. Commands: **apply all / apply hunk / reject**.
4. Applied edits update both editor buffers and disk, and are recorded in the
   session log.
5. Optional auto-apply mode: config flag + command allow-list, clearly shown in
   the status bar.

### 4.5 Embedded terminal

- `portable-pty` for a real PTY; output streams into a scrollback buffer.
- Agent `run_command` executes in this terminal; the agent can read the last N
  lines as context.

### 4.6 Git

- Dedicated views for status / diff / log.
- Stage, unstage, commit from the command palette (delegate to `gix` or `git`
  CLI).

### 4.7 Status bar & command palette

- Status bar: mode, focused panel, branch, file path, cursor position, agent
  state, pending-plan indicator, errors.
- Command palette: fuzzy-searchable actions and keybindings; config for
  keymap/theme.

### 4.8 Security

- Every tool/command runs **with approval by default**.
- `run_command` supports allow/deny patterns; no shell injection (argv-based).
- API keys only from env vars; never written to logs or session files.

## 5. Dependency shortlist

| Area            | Crates                                                          |
|-----------------|-----------------------------------------------------------------|
| TUI             | ratatui, crossterm                                               |
| Async           | tokio, futures                                                   |
| Parsing         | tree-sitter, syntect                                             |
| Project         | notify, nucleo, dirs                                             |
| HTTP/LLM        | reqwest (rustls), serde, serde_json                              |
| Chat rendering  | tui-markdown                                                     |
| Terminal        | portable-pty                                                     |
| Git             | gix (optional; fallback to git CLI)                              |
| Errors/config   | color-eyre, toml                                                 |

## 6. Delivery phases

Each phase ships and is testable on its own.

| Phase | Scope | Exit criteria |
|-------|-------|---------------|
| 0 | **Foundation**: module scaffold, tokio event loop, app state, layout + theme, status bar | menu replaced by workspace shell; keys routed to panels |
| 1 | **Editor**: buffers, cursor, scroll, selection, undo/redo, syntax highlighting, tabs | open/edit/undo a file end-to-end |
| 2 | **Project**: file tree, fuzzy find, file watching, session persistence | navigate and open files; external edits detected |
| 3 | **Chat**: provider client, streaming chat panel, markdown, JSONL sessions | converse with a fake + real provider |
| 4 | **Agent core**: tool registry, read/edit/write/run tools, context assembly | agent can read files and propose edits |
| 5 | **Approval flow**: diff panel, apply-hunk/reject, auto-apply mode | full propose->review->apply loop |
| 6 | **Terminal + Git**: embedded PTY, status/diff/log, commit | run commands; see/commit changes |
| 7 | **Polish**: command palette, config/keymap/themes, docs | configurable, documented, v0 release |

## 7. Testing strategy

- Unit tests: editor buffer ops, undo/redo, diff application engine, tool
  executors, plan lifecycle.
- Integration: agent loop against a fake provider (scripted responses) asserting
  the propose -> approve -> apply sequence.
- Manual/scripted: keymap smoke tests via crossterm backend mock.

## 8. Open decisions (confirm before Phase 1)

1. **Keybindings**: modal vim-style (recommended) vs classic CUA.
2. **Highlighting**: full tree-sitter parsing (recommended, IDE-grade) vs syntect only.
3. **Editor widget**: build custom buffer widget (recommended, needed for diffs +
   agent integration) vs start from `tui-textarea`.
4. **Git**: `gix` library vs shelling out to `git`.
5. **Crate layout**: single crate now (recommended), split when it outgrows.
6. **First-class provider**: which LLM provider should be the default/ship target?
