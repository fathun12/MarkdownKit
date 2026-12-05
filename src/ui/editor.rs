use iced::widget::{container, row, text_editor, vertical_slider};
use iced::{Element, Fill};

use super::theme;
use crate::ux::message::Message;
use crate::ux::state::State;

pub fn view(state: &State) -> Element<'_, Message> {
    let input = text_editor(&state.editor)
        .placeholder("Mulai menulis...")
        .on_action(Message::Edit)
        .font(theme::FONT_EDITOR)
        .size(theme::TEXT_EDITOR)
        .padding(theme::PANE_PAD)
        .height(Fill)
        .style(theme::editor);

    // Slider vertikal bernilai maksimum di atas, jadi nomor baris dibalik.
    let last = state.editor.line_count().saturating_sub(1) as u32;
    let line = state.editor.cursor().position.line as u32;
    let scrollbar = (last > 0).then(|| {
        vertical_slider(0..=last, last.saturating_sub(line), move |value| {
            Message::JumpTo((last - value) as usize)
        })
        .width(theme::SCROLL_WIDTH)
        .height(Fill)
        .style(theme::scrollbar)
    });

    container(row![input].extend(scrollbar.map(Element::from)))
        .width(Fill)
        .height(Fill)
        .style(theme::pane)
        .into()
}