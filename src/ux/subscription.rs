use std::time::Duration;

use iced::keyboard::{self, Event, Key};
use iced::{time, window, Subscription};

use super::message::Message;
use super::state::State;

const AUTOSAVE: Duration = Duration::from_secs(30);
const TICK: Duration = Duration::from_millis(100);

pub fn subscription(state: &State) -> Subscription<Message> {
    let mut subs = vec![
        keyboard::listen().filter_map(shortcut),
        window::close_requests().map(|_| Message::CloseRequested),
    ];

    if state.dirty && state.path.is_some() {
        subs.push(time::every(AUTOSAVE).map(|_| Message::Save));
    }
    if state.has_timers() {
        subs.push(time::every(TICK).map(|_| Message::Tick));
    }

    Subscription::batch(subs)
}

fn shortcut(event: Event) -> Option<Message> {
    let Event::KeyPressed {
        key,
        modifiers,
        repeat: false,
        ..
    } = event
    else {
        return None;
    };

    if !modifiers.command() {
        return None;
    }

    let Key::Character(c) = key else {
        return None;
    };

    match (c.to_ascii_lowercase().as_str(), modifiers.shift()) {
        ("s", false) => Some(Message::Save),
        ("s", true) => Some(Message::SaveAs),
        ("o", _) => Some(Message::Open),
        _ => None,
    }
}