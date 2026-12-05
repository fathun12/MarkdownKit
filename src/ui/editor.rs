use iced::widget::{container, text_editor};
use iced::{Element, Fill};

use super::theme;
use crate::ux::message::Message;
use crate::ux::state::State;

pub fn view(state: &State) -> Element<'_, Message> {
    container(
        text_editor(&state.editor)
            .placeholder("Mulai menulis...")
            .on_action(Message::Edit)
            .font(theme::FONT_EDITOR)
            .size(theme::TEXT_EDITOR)
            .padding(theme::PANE_PAD)
            .height(Fill)
            .style(theme::editor),
    )
    .width(Fill)
    .height(Fill)
    .style(theme::pane)
    .into()
}