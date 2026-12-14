mod cli;
mod commands;
mod gui;
mod todo;
mod ui;

use todo::{Store, TodoList};
use ui::Mood;

pub const FILE: &str = "TODO.md";

fn main() {
    let matches = cli::build().get_matches();

    // No subcommand (e.g. double-clicking the app) → open the GUI.
    if matches.subcommand().is_none() {
        if let Err(e) = gui::main() {
            eprint!("\n{}\n", ui::say(Mood::Panic, &format!("GUI error: {e}")));
            std::process::exit(1);
        }
        return;
    }

    let result = TodoList::open(Store::new(FILE))
        .and_then(|mut list| commands::dispatch(&mut list, &matches));

    if let Err(e) = result {
        eprint!("\n{}\n", ui::say(Mood::Panic, &format!("Error: {e}")));
        std::process::exit(1);
    }
}
