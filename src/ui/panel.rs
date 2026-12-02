//! The boxed task list and progress bar.

use super::style::{self, paint};
use super::text::{spaces, width, wrap};
use crate::todo::Task;

const MIN_INNER: usize = 40;
const MAX_INNER: usize = 72;
const BAR_WIDTH: usize = 28;

pub fn task_panel(tasks: &[Task]) -> String {
    let total = tasks.len();
    let done = tasks.iter().filter(|t| t.done).count();

    let id_w = tasks.iter().map(|t| t.id.to_string().len()).max().unwrap_or(1);
    // " 12  ✔  "
    let prefix_w = 1 + id_w + 2 + 1 + 2;
    let longest = tasks.iter().map(|t| width(&t.text)).max().unwrap_or(0);
    let inner = (prefix_w + longest + 1).clamp(MIN_INNER, MAX_INNER);
    let text_w = inner - prefix_w - 1;

    let border = |s: &str| paint(s, style::RUST_ORANGE);
    let mut out = String::new();

    // ╭─ TODO ──────────── 1/4 ─╮
    let title = " TODO ";
    let counter = format!(" {done}/{total} ");
    let fill = inner.saturating_sub(2 + title.len() + counter.len());
    out.push_str(&format!(
        "  {}{}{}{}{}\n",
        border("╭─"),
        paint(title, &format!("{};{}", style::BOLD, style::RUST_ORANGE)),
        border(&"─".repeat(fill)),
        paint(&counter, style::DIM),
        border("─╮"),
    ));

    for task in tasks {
        let (mark, text_style) = if task.done {
            (paint("✔", style::GREEN), style::DONE_TEXT)
        } else {
            (paint("○", style::RUST_ORANGE), "")
        };
        let id = paint(&format!("{:>id_w$}", task.id), style::DIM);

        for (i, line) in wrap(&task.text, text_w).iter().enumerate() {
            let lead = if i == 0 {
                format!(" {id}  {mark}  ")
            } else {
                spaces(prefix_w)
            };
            let body = if text_style.is_empty() {
                line.clone()
            } else {
                paint(line, text_style)
            };
            out.push_str(&format!(
                "  {}{lead}{body}{}{}\n",
                border("│"),
                spaces(inner - prefix_w - width(line)),
                border("│"),
            ));
        }
    }

    out.push_str(&format!("  {}\n", border(&format!("╰{}╯", "─".repeat(inner)))));
    out.push_str(&progress_bar(done, total));
    out
}

pub fn progress_bar(done: usize, total: usize) -> String {
    let ratio = if total == 0 { 0.0 } else { done as f64 / total as f64 };
    let filled = (ratio * BAR_WIDTH as f64).round() as usize;
    let color = if done == total { style::GREEN } else { style::RUST_ORANGE };
    let pct = (ratio * 100.0).round() as u32;
    format!(
        "  {}{} {} {}\n",
        paint(&"█".repeat(filled), color),
        paint(&"░".repeat(BAR_WIDTH - filled), style::DIM),
        paint(&format!("{pct:>3}%"), &format!("{};{color}", style::BOLD)),
        paint(&format!("· {} left", total - done), style::DIM),
    )
}
