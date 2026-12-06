use iced::widget::{button, column, container, row, text};
use iced::{Element, Length};

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

#[derive(Default)]
struct Counter {
    value: u64,
}

pub fn main() -> iced::Result {
    iced::run(update, view)
}

fn update(counter: &mut Counter, message: Message) {
    match message {
        Message::Increment => counter.value += 1,
        Message::Decrement => counter.value -= 1,
    }
}

fn view(counter: &Counter) -> Element<'_, Message> {
    let header = text("Hello, World!").size(24);

    let controls = row![
        button("-").on_press(Message::Decrement),
        text(counter.value).size(20),
        button("+").on_press(Message::Increment),
    ]
    .spacing(10);

    let content = column![header, controls].spacing(20);

    container(content)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
