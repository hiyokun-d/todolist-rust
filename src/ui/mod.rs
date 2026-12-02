mod ferris;
mod panel;
pub mod style;
mod text;

pub use ferris::{Mood, dance_frame, say};
pub use panel::task_panel;

/// The little signature shown under every screen.
pub fn watermark() -> String {
    format!(
        "  {} {} {}",
        style::paint("made with", style::DIM),
        style::paint("❤️", "38;5;204"),
        style::paint("by hiyo", style::DIM)
    )
}
