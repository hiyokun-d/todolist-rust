use super::list::show_panel;
use crate::todo::{Result, TodoList};
use crate::ui::{self, Mood};

pub fn run(list: &mut TodoList, id: u32, done: bool) -> Result<()> {
    let task = list.set_done(id, done)?;

    let (mood, headline) = if !done {
        (Mood::Shrug, format!("Reopened #{}: {}", task.id, task.text))
    } else if list.all_done() {
        (Mood::Celebrate, format!("Finished #{}, and that was the last one!", task.id))
    } else {
        (Mood::Proud, format!("Done #{}: {}", task.id, task.text))
    };

    print!("\n{}", ui::say(mood, &headline));
    show_panel(list);
    Ok(())
}
