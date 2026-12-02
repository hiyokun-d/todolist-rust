use clap::builder::styling::{AnsiColor, Color, Effects, Style, Styles};
use clap::{Command, arg, command, value_parser};

fn styles() -> Styles {
    let orange = Style::new()
        .fg_color(Some(Color::Ansi256(208.into())))
        .effects(Effects::BOLD);
    Styles::styled()
        .header(orange)
        .usage(orange)
        .literal(AnsiColor::Green.on_default().effects(Effects::BOLD))
        .placeholder(AnsiColor::Cyan.on_default())
        .error(AnsiColor::Red.on_default().effects(Effects::BOLD))
}

pub fn build() -> Command {
    command!()
        .about("🦀 A tiny TODO list, supervised by Ferris the crab")
        .styles(styles())
        .after_help("made with ❤️ by hiyo")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("add")
                .about("Add a task to your list")
                .arg(arg!(<TASK> "What you need to do")),
        )
        .subcommand(
            Command::new("delete")
                .about("Delete a task (the rest get renumbered)")
                .visible_alias("rm")
                .arg(arg!(<TASKID> "Task number from `list`").value_parser(value_parser!(u32))),
        )
        .subcommand(
            Command::new("list")
                .about("Show all your tasks")
                .visible_alias("ls"),
        )
        .subcommand(
            Command::new("crab")
                .about("hehehe crab: watch Ferris dance")
                .arg(arg!(-f --forever "Keep dancing until you press Ctrl+C")),
        )
        .subcommand(
            Command::new("mark")
                .about("Mark a task as done or undone")
                .arg(arg!(<TASKID> "Task number from `list`").value_parser(value_parser!(u32)))
                .arg(
                    arg!([STATE] "done or undone")
                        .value_parser(["done", "undone"])
                        .default_value("done"),
                ),
        )
}
