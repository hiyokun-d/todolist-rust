use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::Task;

/// Reads and writes tasks to a markdown checklist file.
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn load(&self) -> io::Result<Vec<Task>> {
        match fs::read_to_string(&self.path) {
            Ok(content) => Ok(content.lines().filter_map(Task::parse).collect()),
            // no file yet = empty list
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, tasks: &[Task]) -> io::Result<()> {
        let out: String = tasks.iter().map(|t| t.to_line() + "\n").collect();
        fs::write(&self.path, out)
    }
}
