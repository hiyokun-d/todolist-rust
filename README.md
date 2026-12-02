# 🦀 todolist-rust

A tiny command-line TODO list, supervised by **Ferris the crab**, Rust's
unofficial mascot, drawn as colorful pixel art.

```
     ▄█▄                ▄█▄
      ▀   ▄█▄▄█▄▄█▄▄█▄   ▀
   ▄▀▀▄ ▄██████████████▄ ▄▀▀▄   ╭────────────────────────────────────────────╮
   ▀██▀▄███▀▄▀████▀▄▀███▄▀██▀  ◀┤ Added #1: write the README                 │
     ▀▀▀██████▄▀▀▄██████▀▀▀     │ Pushed onto the Vec. Compiles on the first │
        ▄▀▀█▀▀█▀▀█▀▀█▀▀▄        │ try!                                       │
      ▄▀ ▄▀  ▀    ▀  ▀▄ ▀▄      ╰────────────────────────────────────────────╯

  ╭─ TODO ─────────────────────────── 1/2 ─╮
  │ 1  ✔  write the README                 │
  │ 2  ○  pet the crab                     │
  ╰────────────────────────────────────────╯
  ██████████████░░░░░░░░░░░░░░  50% · 1 left
```

> hehehehe crab 🦀

## Features

- **Ferris reacts to everything you do.** There's a different pixel-art pose
  for every situation, each with a speech bubble and a random Rust joke.
- **A neat task box** with a done counter, ✔ / ○ marks, crossed-out finished
  tasks and a progress bar.
- **Plain markdown storage.** Tasks live in `TODO.md`, so you can read or edit
  them in any editor.
- **Long tasks wrap** inside the box, and wide characters (日本語, emoji) line
  up correctly.
- **Pipe-friendly.** Colors switch off automatically when output isn't a
  terminal, or when `NO_COLOR` is set.

## Ferris's moods

| What happened          | Ferris                                            |
| ---------------------- | ------------------------------------------------- |
| List is empty          | 😴 Napping, with little z-bubbles                 |
| `add`                  | 😊 Happy eyes, smile, green sparkles              |
| `list` with tasks left | 😐 On the job, with a bead of sweat               |
| `mark` a task done     | 😉 Winks and raises one claw, with a yellow star  |
| Every task done        | 🥳 Both claws up, cheering, with confetti         |
| `delete`               | ✂️ Angry `> <` eyes, claws shut, snip sparks       |
| `mark … undone`        | 🤷 Shrugs, with a pixel `?`                        |
| Something went wrong   | 😱 Wide eyes, claws up, `!!`                      |

## Install

You need [Rust](https://rustup.rs) installed.

```sh
git clone <this repo>
cd todolist-rust
cargo install --path .
```

That puts `todolist-rust` in `~/.cargo/bin`. Or run it straight from the
project folder with `cargo run -- <command>`.

## Usage

```sh
todolist-rust add "buy milk"     # add a task
todolist-rust list               # show tasks (alias: ls)
todolist-rust mark 1             # mark task 1 as done
todolist-rust mark 1 undone      # reopen task 1
todolist-rust delete 1           # delete task 1 (alias: rm)
todolist-rust --help             # see everything
```

When you delete a task, the remaining tasks are renumbered so IDs always run
1, 2, 3...

Tasks are saved to `TODO.md` in the folder you run the command from, so each
project folder can have its own list:

```markdown
- [x] 1 - write the README
- [ ] 2 - pet the crab
```

## Project layout

```
src/
├── main.rs          # entry point; Ferris panics nicely on errors
├── cli.rs           # command-line definition (clap)
├── commands/        # one file per command: add, delete, list, mark
├── todo/            # data: Task, TodoList, file storage, errors
└── ui/
    ├── ferris.rs    # pixel-art Ferris: poses, colors, speech bubble
    ├── panel.rs     # the task box and progress bar
    ├── style.rs     # ANSI colors (respects NO_COLOR)
    └── text.rs      # width-aware wrapping for wide characters
```

### Drawing your own Ferris pose

Each pose in `src/ui/ferris.rs` is built from one shared body grid plus
swappable eyes, mouth, claws and extras. Every part is a little grid of
letters, and each letter is one colored pixel:

| Letter | Pixel                    | Letter          | Pixel                   |
| ------ | ------------------------ | --------------- | ----------------------- |
| `o`    | orange shell             | `w`             | eye white               |
| `s`    | golden spikes            | `k`             | pupils / mouth          |
| `r`    | red-orange claws         | `p`             | pink tongue             |
| `d`    | belly and legs           | `a`             | the mood's accent color |
| `.`    | transparent              | `y` `g` `c` `m` | confetti colors         |

For example, the happy `^` eye is:

```rust
const EYE_HAPPY: &[&str] = &["...", ".k.", "k.k"];
```

## Development

```sh
cargo build     # debug build → target/debug/todolist-rust
cargo test      # run the tests
cargo run -- ls # build and run
```

---

<p align="center">made with ❤️ by hiyo</p>
