mod add;
mod crab;
mod delete;
mod list;
mod mark;

use clap::ArgMatches;

use crate::todo::{Result, TodoList};

pub fn dispatch(list: &mut TodoList, matches: &ArgMatches) -> Result<()> {
    match matches.subcommand() {
        Some(("add", m)) => {
            let text = m.get_one::<String>("TASK").expect("required");
            add::run(list, text)
        }
        Some(("delete", m)) => {
            let id = *m.get_one::<u32>("TASKID").expect("required");
            delete::run(list, id)
        }
        Some(("mark", m)) => {
            let id = *m.get_one::<u32>("TASKID").expect("required");
            let state = m.get_one::<String>("STATE").expect("has default");
            mark::run(list, id, state == "done")
        }
        Some(("list", _)) => list::run(list),
        Some(("crab", m)) => crab::run(m.get_flag("forever")),
        _ => unreachable!("main only dispatches when a subcommand is given"),
    }
}
