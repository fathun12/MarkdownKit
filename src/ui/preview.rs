use iced::widget::{column, container, markdown, scrollable};
use iced::{Element, Fill, Right};

use super::{controls, theme};
use crate::ux::message::Message;
use crate::ux::state::State;

pub fn view(state: &State) -> Element<'_, Message> {
    let content = markdown::view(state.preview.items(), theme::theme(state))
        .map(Message::LinkClicked);

    let header = container(controls::copy_button(state.copied_until.is_some()))
        .width(Fill)
        .align_x(Right)
        .padding(theme::BAR_PAD);

    let body = scrollable(container(content).padding(theme::PANE_PAD))
        .width(Fill)
        .height(Fill);

    container(column![header, body])
        .width(Fill)
        .height(Fill)
        .style(theme::pane_alt)
        .into()
}