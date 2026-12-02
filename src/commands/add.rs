use super::list::show_panel;
use crate::todo::{Result, TodoList};
use crate::ui::{self, Mood};

pub fn run(list: &mut TodoList, text: &str) -> Result<()> {
    let task = list.add(text)?;
    let headline = format!("Added #{}: {}", task.id, task.text);
    print!("\n{}", ui::say(Mood::Happy, &headline));
    show_panel(list);
    Ok(())
}
