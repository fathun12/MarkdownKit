use iced::widget::{container, row, text};
use iced::{Center, Element, Fill, Right};

use super::theme;
use crate::ux::message::Message;
use crate::ux::state::State;

pub fn view(state: &State) -> Element<'_, Message> {
    let marker = if state.dirty { " •" } else { "" };
    let name = format!("{}{}", state.file_name(), marker);
    let info = if state.busy {
        "Mengonversi...".to_string()
    } else {
        state
            .status
            .clone()
            .unwrap_or_else(|| state.position())
    };

    let saved = state.saved_until.is_some().then(|| {
        Element::from(
            text("Tersimpan")
                .size(theme::TEXT_SMALL)
                .style(theme::success),
        )
    });

    let left = row![text(name).size(theme::TEXT_SMALL).style(theme::muted)]
        .extend(saved)
        .spacing(theme::SPACING_LG);

    container(
        row![
            left,
            container(text(info).size(theme::TEXT_SMALL).style(theme::muted))
                .width(Fill)
                .align_x(Right),
        ]
        .align_y(Center),
    )
    .padding(theme::BAR_PAD)
    .width(Fill)
    .style(theme::bar)
    .into()
}