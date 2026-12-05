use iced::widget::{column, row};
use iced::Element;

use super::{editor, preview, statusbar, toolbar};
use crate::ux::message::Message;
use crate::ux::state::{State, ViewMode};

pub fn view(state: &State) -> Element<'_, Message> {
    let body = match state.mode {
        ViewMode::Edit => editor::view(state),
        ViewMode::Preview => preview::view(state),
        ViewMode::Split => row![editor::view(state), preview::view(state)].into(),
    };

    column![toolbar::view(state), body, statusbar::view(state)].into()
}