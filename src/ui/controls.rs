use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, container, stack, text, tooltip, Space};
use iced::{Element, Fill, Theme};

use super::theme;
use crate::ux::message::Message;
use crate::ux::state::ViewMode;

pub fn action(label: &'static str, message: Message) -> Element<'static, Message> {
    action_if(label, message, true)
}

pub fn action_if(
    label: &'static str,
    message: Message,
    enabled: bool,
) -> Element<'static, Message> {
    button(text(label).size(theme::TEXT_TOOL))
        .on_press_maybe(enabled.then_some(message))
        .padding(theme::BUTTON_PAD)
        .style(theme::tool_button)
        .into()
}

pub fn mode(label: &'static str, target: ViewMode, current: ViewMode) -> Element<'static, Message> {
    button(text(label).size(theme::TEXT_TOOL))
        .on_press(Message::SetMode(target))
        .padding(theme::BUTTON_PAD)
        .style(theme::tab_button(target == current))
        .into()
}

fn bar(width: f32, height: f32) -> Element<'static, Message> {
    container(Space::new().width(width).height(height))
        .style(theme::icon_line)
        .into()
}

fn layer(
    content: Element<'static, Message>,
    x: Horizontal,
    y: Vertical,
) -> Element<'static, Message> {
    container(content)
        .width(Fill)
        .height(Fill)
        .align_x(x)
        .align_y(y)
        .into()
}

/// Dua lembar: tepi atas+kiri lembar belakang, kotak lembar depan di kanan-bawah.
fn copy_glyph() -> Element<'static, Message> {
    let (size, sheet, line) = (theme::ICON_SIZE, theme::ICON_SHEET, theme::ICON_LINE);
    let front = container(Space::new().width(sheet).height(sheet)).style(theme::icon_sheet);

    stack![
        Space::new().width(size).height(size),
        layer(bar(sheet, line), Horizontal::Left, Vertical::Top),
        layer(bar(line, sheet), Horizontal::Left, Vertical::Top),
        layer(front.into(), Horizontal::Right, Vertical::Bottom),
    ]
    .width(size)
    .height(size)
    .into()
}

fn check_glyph() -> Element<'static, Message> {
    container(text("✓").size(13.0))
        .width(theme::ICON_SIZE)
        .height(theme::ICON_SIZE)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

/// Tombol salin: ikon dua lembar, berubah jadi centang hijau setelah diklik.
pub fn copy_button(copied: bool) -> Element<'static, Message> {
    let (glyph, style, hint): (
        Element<'static, Message>,
        fn(&Theme, button::Status) -> button::Style,
        &str,
    ) = if copied {
        (check_glyph(), theme::copied_button, "Tersalin")
    } else {
        (copy_glyph(), theme::tool_button, "Salin Markdown")
    };

    let content = button(glyph)
        .on_press(Message::CopyMarkdown)
        .padding(theme::ICON_PAD)
        .style(style);

    tooltip(
        content,
        container(text(hint).size(theme::TEXT_SMALL))
            .padding(theme::TIP_PAD)
            .style(theme::tooltip),
        tooltip::Position::Left,
    )
    .gap(theme::TIP_GAP)
    .into()
}