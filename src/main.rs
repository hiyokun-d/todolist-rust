mod cli;
mod commands;
mod todo;
mod ui;

use todo::{Store, TodoList};
use ui::Mood;

const FILE: &str = "TODO.md";

fn main() {
    let matches = cli::build().get_matches();

    let result = TodoList::open(Store::new(FILE))
        .and_then(|mut list| commands::dispatch(&mut list, &matches));

    if let Err(e) = result {
        eprint!("\n{}\n", ui::say(Mood::Panic, &format!("Error: {e}")));
        std::process::exit(1);
    }
}
