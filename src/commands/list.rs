use crate::todo::{Result, TodoList};
use crate::ui::{self, Mood};

pub fn run(list: &TodoList) -> Result<()> {
    let total = list.tasks().len();
    let left = total - list.done_count();

    let (mood, headline) = if total == 0 {
        (Mood::Sleepy, "No tasks yet. Add one with `add \"...\"`".to_string())
    } else if list.all_done() {
        (Mood::Celebrate, format!("All {total} tasks done!"))
    } else {
        let s = if left == 1 { "" } else { "s" };
        (Mood::Working, format!("{left} task{s} left to go."))
    };

    print!("\n{}", ui::say(mood, &headline));
    show_panel(list);
    Ok(())
}

/// Prints just the task box (skipped when the list is empty).
pub fn show_panel(list: &TodoList) {
    if !list.tasks().is_empty() {
        print!("\n{}", ui::task_panel(list.tasks()));
    }
    println!("\n{}\n", ui::watermark());
}
