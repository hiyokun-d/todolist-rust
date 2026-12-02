use std::fmt;
use std::io;

#[derive(Debug)]
pub enum TodoError {
    Io(io::Error),
    NotFound(u32),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::Io(e) => write!(f, "couldn't touch the TODO file: {e}"),
            TodoError::NotFound(id) => write!(f, "there's no task with ID {id}"),
        }
    }
}

impl std::error::Error for TodoError {}

impl From<io::Error> for TodoError {
    fn from(e: io::Error) -> Self {
        TodoError::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, TodoError>;
