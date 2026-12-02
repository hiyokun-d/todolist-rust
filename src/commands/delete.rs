use super::list::show_panel;
use crate::todo::{Result, TodoList};
use crate::ui::{self, Mood};

pub fn run(list: &mut TodoList, id: u32) -> Result<()> {
    let removed = list.remove(id)?;
    let headline = format!("Snipped #{}: {}", removed.id, removed.text);
    print!("\n{}", ui::say(Mood::Snip, &headline));
    show_panel(list);
    Ok(())
}
