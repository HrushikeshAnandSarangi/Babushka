use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Workspace {
    pub root: PathBuf,
    pub entries: Vec<PathBuf>,
}

impl Workspace {
    pub fn discover() -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let root = git_root(&cwd).unwrap_or(cwd);
        let mut entries: Vec<PathBuf> = fs::read_dir(&root)
            .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default();
        entries.sort();
        Self { root, entries }
    }

    pub fn is_dir_entry(&self, entry: &Path) -> bool {
        entry.is_dir()
    }
}

fn git_root(start: &Path) -> Option<PathBuf> {
    let mut dir = Some(start.to_path_buf());
    while let Some(d) = dir {
        if d.join(".git").exists() {
            return Some(d);
        }
        dir = d.parent().map(|p| p.to_path_buf());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_git_root() {
        let cwd = std::env::current_dir().expect("cwd");
        let root = git_root(&cwd).expect("git root");
        assert!(root.join(".git").is_dir(), "root must contain .git");
        assert!(cwd.starts_with(&root), "cwd must live under the git root");
    }

    #[test]
    fn lists_top_level_entries() {
        let ws = Workspace::discover();
        assert!(ws.entries.iter().any(|e| e.file_name().is_some()));
    }
}
