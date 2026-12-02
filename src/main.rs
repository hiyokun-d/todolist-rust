// let mut s = String::new();
// stdin().read_line(&mut s).expect("Inputting wrong string");
//
// println!("{}", s);
//
// .arg(arg!(-a --add <Task> "adding task"))
// .arg(arg!(-d --delete <TASKID>).required(false))

use std::fs::{self, OpenOptions};
use std::io::{self, Write};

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

fn write_task(tasks: &[String]) -> io::Result<()> {
    let mut out = tasks.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }

    fs::write(FILE, out)?;
    Ok(())
}

fn set_done(task_id: u32, done: bool) -> io::Result<String> {
    let mut tasks = read_task()?;
    let Some(line) = tasks
        .iter_mut()
        .find(|line| parse_id(line) == Some(task_id))
    else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("no task with ID {task_id}"),
        ));
    };

    let mark = if done { 'x' } else { ' ' };
    *line = format!("- [{mark}] {}", &line[6..]);
    let updated = line.clone();

    write_task(&tasks)?;
    Ok(updated)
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

fn renumber(tasks: &mut [String]) {
    for (i, line) in tasks.iter_mut().enumerate() {
        let Some((prefix, rest)) = line.split_at_checked(6) else {
            continue;
        };
        let Some((_old_id, text)) = rest.split_once(' ') else {
            continue;
        };
        *line = format!("{prefix}{} {text}", i + 1);
    }
}

fn list_task() {
    println!("Your current task");
    match read_task() {
        Ok(tasks) if tasks.is_empty() => println!(
            "No task yet buddy, add one with `add` command or see the other command with `help`"
        ),
        Ok(tasks) => {
            for line in &tasks {
                let shown = line.strip_prefix("- ").unwrap_or(line);
                println!("{shown}")
            }
        }

        Err(e) => {
            eprint!("Error {e}");
            std::process::exit(1);
        }
    }
}

fn add_task(task: &str) -> io::Result<()> {
    let id = next_id()?;
    let mut file = OpenOptions::new().create(true).append(true).open(FILE)?;
    writeln!(file, "- [ ] {id} - {task}")?;
    // println!("adding to your `list` [{id}] - {task}");
    list_task();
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

    list_task();

    let removed = task.remove(index);

    // rewriting the task file here
    renumber(&mut task);
    match write_task(&task) {
        Ok(()) => (),
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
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
        .subcommand(
            Command::new("list")
                .about("Show the user a list of their task")
                .visible_alias("ls"),
        )
        .subcommand(
            Command::new("mark")
                .about("mark a task as done or undone")
                .arg(arg!(<TASKID> "task ID from `list`").value_parser(value_parser!(u32)))
                .arg(
                    arg!([STATE] "done or undone")
                        .value_parser(["done", "undone"])
                        .default_value("done"),
                ),
        )
        .get_matches();

    match matches.subcommand() {
        Some(("add", sub_matches)) => {
            let task = sub_matches.get_one::<String>("TASK").expect("required");
            // add_task(task);
            match add_task(task) {
                Ok(()) => println!("adding {task} your task into the list"),
                Err(e) => {
                    eprint!("Error: {e}");
                    std::process::exit(1);
                }
            }
        }

        Some(("delete", sub_matches)) => {
            let task = *sub_matches.get_one::<u32>("TASKID").expect("required");
            match delete_task(task) {
                Ok(removed) => println!("removed: {removed}"),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }

        Some(("mark", sub_matches)) => {
            let task_id = *sub_matches.get_one::<u32>("TASKID").expect("required");
            let state = sub_matches.get_one::<String>("STATE").expect("has default");
            let done = state == "done";
            match set_done(task_id, done) {
                Ok(line) => {
                    println!("marked {state}: {line}");
                    list_task();
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }

        #[warn(unused_variables)]
        Some(("list", _sub_matches)) => {
            list_task();
        }

        _ => unreachable!(),
    };
}
