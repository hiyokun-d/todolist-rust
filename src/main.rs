// let mut s = String::new();
// stdin().read_line(&mut s).expect("Inputting wrong string");
//
// println!("{}", s);
//
// .arg(arg!(-a --add <Task> "adding task"))
// .arg(arg!(-d --delete <TASKID>).required(false))

use std::fs::{self, OpenOptions};
use std::io::{self, Write};

use clap::error::ErrorKind::Format;
use clap::{Command, arg, command, value_parser};

const FILE: &str = "TODO.md";

fn parse_id(line: &str) -> Option<u32> {
    let rest = line
        .strip_prefix("- [ ] ")
        .or_else(|| line.strip_prefix("- [x] "))?;
    let (id, _) = rest.split_once(' ')?;
    id.parse().ok()
}

fn next_id() -> io::Result<u32> {
    let max = read_task()?.iter().filter_map(|i| parse_id(i)).max();
    Ok(max.map_or(1, |f| f + 1))
}

fn read_task() -> io::Result<Vec<String>> {
    match fs::read_to_string(FILE) {
        Ok(content) => Ok(content
            .lines()
            .filter(|l| l.starts_with("- [")) // skip junk lines
            .map(String::from)
            .collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()), // no file yet = empty list
        Err(e) => Err(e),
    }
}

fn add_task(task: &str) -> io::Result<()> {
    let id = next_id()?;
    let mut file = OpenOptions::new().create(true).append(true).open(FILE)?;
    writeln!(file, "- [ ] {id} - {task}")?;
    println!("adding to your `list` [{id}] - {task}");
    Ok(())
}

fn delete_task(task_id: u32) -> io::Result<String> {
    let mut task = read_task()?;

    let Some(index) = task.iter().position(|line| parse_id(line) == Some(task_id)) else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("there are no task with ID {task_id}"),
        ));
    };

    let removed = task.remove(index);
    let mut out = task.join("\n");

    println!("Removing task from your list {task_id} - {}", task[index]);

    if !out.is_empty() {
        out.push('\n');
    }

    fs::write(FILE, out)?;
    Ok(removed)
}

fn main() {
    let matches = command!()
        .subcommand_required(true)
        .subcommand(
            Command::new("add")
                .about("adding your task into this")
                .arg(arg!(<TASK> "To add in your list")),
        )
        .subcommand(Command::new("delete").about("Deleting your task").arg(
            arg!(<TASKID> "task number from your `list`").value_parser(value_parser!(u32)), // validate the args of the user, it's built-in so why not we used
        ))
        .get_matches();

    match matches.subcommand() {
        Some(("add", sub_matches)) => {
            let task = sub_matches.get_one::<String>("TASK").expect("required");
            add_task(task);
        }

        Some(("delete", sub_matches)) => {
            let task = *sub_matches.get_one::<u32>("TASKID").expect("required");
            delete_task(task);
        }

        _ => unreachable!(),
    };
}
