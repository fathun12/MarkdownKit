use iced::widget::{container, pick_list, row};
use iced::{Center, Element, Fill};

use super::controls::{action, action_if, mode};
use super::theme;
use crate::ux::convert::Ocr;
use crate::ux::message::Message;
use crate::ux::state::{State, ViewMode};

pub fn view(state: &State) -> Element<'_, Message> {
    let files = row![
        action("Buka", Message::Open),
        action_if("Simpan", Message::Save, state.dirty || state.path.is_none()),
        action("Simpan sebagai", Message::SaveAs),
        action_if("Impor", Message::Import, !state.busy),
        pick_list(Ocr::ALL, Some(state.ocr), Message::SetOcr)
            .text_size(theme::TEXT_TOOL)
            .padding(theme::BUTTON_PAD)
            .style(theme::dropdown)
            .menu_style(theme::dropdown_menu),
    ]
    .spacing(theme::SPACING_SM);

    let modes = row![
        mode("Edit", ViewMode::Edit, state.mode),
        mode("Split", ViewMode::Split, state.mode),
        mode("Preview", ViewMode::Preview, state.mode),
    ]
    .spacing(theme::SPACING_SM);

    let theme_label = if state.dark { "Terang" } else { "Gelap" };

    container(
        row![
            container(files).width(Fill),
            modes,
            action(theme_label, Message::ToggleTheme),
        ]
        .spacing(theme::SPACING_LG)
        .align_y(Center),
    )
    .padding(theme::BAR_PAD)
    .width(Fill)
    .style(theme::bar)
    .into()
}