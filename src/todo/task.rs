/// A single line of the TODO file, e.g. `- [x] 3 - buy milk`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub done: bool,
    pub text: String,
}

impl Task {
    pub fn new(id: u32, text: impl Into<String>) -> Self {
        Self {
            id,
            done: false,
            text: text.into(),
        }
    }

    /// Parses a markdown checklist line. Returns `None` for anything that
    /// isn't a task line, so headings or notes in the file are ignored.
    pub fn parse(line: &str) -> Option<Self> {
        let (done, rest) = if let Some(rest) = line.strip_prefix("- [ ] ") {
            (false, rest)
        } else if let Some(rest) = line
            .strip_prefix("- [x] ")
            .or_else(|| line.strip_prefix("- [X] "))
        {
            (true, rest)
        } else {
            return None;
        };

        let (id, text) = rest.split_once(' ')?;
        let id = id.parse().ok()?;
        let text = text.strip_prefix("- ").unwrap_or(text).to_string();
        Some(Self { id, done, text })
    }

    pub fn to_line(&self) -> String {
        let mark = if self.done { 'x' } else { ' ' };
        format!("- [{mark}] {} - {}", self.id, self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for line in ["- [ ] 1 - hello world", "- [x] 12 - done thing"] {
            assert_eq!(Task::parse(line).unwrap().to_line(), line);
        }
    }

    #[test]
    fn rejects_junk() {
        assert!(Task::parse("# heading").is_none());
        assert!(Task::parse("- [ ] notanumber - x").is_none());
    }
}
