#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;
mod ux;

use ux::state::State;

fn main() -> iced::Result {
    iced::application(State::new, ux::update::update, ui::view::view)
        .title(State::title)
        .subscription(ux::subscription::subscription)
        .theme(ui::theme::theme)
        .window_size(ui::theme::WINDOW)
        .centered()
        .exit_on_close_request(false)
        .run()
}
