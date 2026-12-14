use iced::widget::{Column, button, column, row, scrollable, text, text_input};
use iced::{Element, Length};

use crate::FILE;
use crate::todo::{Store, Task, TodoList};

// #[derive(Default)]
struct App {
    input: String,  // what's typed in the text box right now
    list: TodoList, // the tasks loaded from TODO.md (also saves them back)
}

#[derive(Debug, Clone)]
enum Message {
    InputChanged(String),
    AddTodo,
    ToggleTodo(u32), // id, not index
    DeleteTodo(u32),
}

pub fn main() -> iced::Result {
    iced::application(boot, update, view).run()
}

pub fn boot() -> App {
    let store = Store::new(FILE);
    let todo = TodoList::open(store).expect("there's an error loading the .md file");

    App {
        input: String::new(),
        list: todo,
    }
}

// COMPONENT todo card
fn todo_card<'a, Message: Clone + 'a>(
    todo: &'a Task,
    on_toggle: Message,
    on_delete: Message,
) -> Element<'a, Message> {
    row![
        text(if todo.done { "done" } else { "" }),
        text(&todo.text).width(Length::Fill),
        button(if todo.done { "Undo" } else { "Done" }).on_press(on_toggle),
        button("Delete").on_press(on_delete),
    ]
    .spacing(8)
    .into()
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::InputChanged(value) => app.input = value,
        Message::AddTodo => {
            let title = app.input.trim().to_string();
            if !title.is_empty() {
                let _ = app.list.add(&app.input);
                app.input.clear();
            }
        }
        Message::ToggleTodo(id) => {
            let _ = app.list.toggle(id);
        }
        Message::DeleteTodo(id) => {
            let _ = app.list.remove(id);
        }
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let header = text("Todo list in RUST!").size(24);

    boot();
    let input = text_input("What's in your mind?", &app.input)
        .on_submit(Message::AddTodo)
        .on_input(Message::InputChanged);

    let todo = Column::with_children(app.list.tasks().iter().map(|todo| {
        todo_card(
            todo,
            Message::ToggleTodo(todo.id),
            Message::DeleteTodo(todo.id),
        )
    }))
    .spacing(8);

    column![
        header,
        row![input, button("add").on_press(Message::AddTodo)].spacing(8),
        scrollable(todo),
    ]
    .spacing(16)
    .padding(20)
    .into()
}
