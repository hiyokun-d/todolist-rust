//! Tiny ANSI styling helpers. Colors switch off automatically when output
//! isn't a terminal or when `NO_COLOR` is set.

use std::io::IsTerminal;
use std::sync::OnceLock;

pub const RUST_ORANGE: &str = "38;5;208";
pub const GREEN: &str = "38;5;114";
pub const DIM: &str = "2";
pub const BOLD: &str = "1";
pub const DONE_TEXT: &str = "2;9"; // dim + strikethrough
pub const QUIP: &str = "2;3"; // dim + italic

pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
            return false;
        }
        if std::env::var_os("CLICOLOR_FORCE").is_some_and(|v| v != "0") {
            return true;
        }
        std::io::stdout().is_terminal()
    })
}

pub fn paint(text: &str, codes: &str) -> String {
    if enabled() && !text.is_empty() {
        format!("\x1b[{codes}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}
