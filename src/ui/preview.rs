use iced::widget::{column, container, markdown, scrollable, sensor, Space};
use iced::{Element, Fill, Right};

use super::{controls, theme};
use crate::ux::message::Message;
use crate::ux::state::State;

/// Hanya potongan di sekitar layar yang dirender; sisanya ruang kosong setinggi aslinya.
fn content(state: &State) -> Element<'_, Message> {
    let items = state.preview.items();
    let height = |index: usize| {
        state
            .chunk_heights
            .get(index)
            .copied()
            .flatten()
            .unwrap_or(theme::PREVIEW_CHUNK_ESTIMATE)
    };

    let total: f32 = (0..items.len().div_ceil(theme::PREVIEW_CHUNK)).map(height).sum();
    let scroll = state
        .preview_scroll
        .min((total - state.preview_height).max(0.0));
    let from = scroll - theme::PREVIEW_OVERSCAN;
    let to = scroll + state.preview_height + theme::PREVIEW_OVERSCAN;

    let mut top = 0.0;
    let chunks = items
        .chunks(theme::PREVIEW_CHUNK)
        .enumerate()
        .map(|(index, chunk)| {
            let size = height(index);
            let visible = top + size >= from && top <= to;
            top += size + theme::PREVIEW_GAP;

            if visible {
                let rendered =
                    markdown::view(chunk, theme::theme(state)).map(Message::LinkClicked);
                sensor(rendered)
                    .on_resize(move |size| Message::ChunkMeasured(index, size.height))
                    .into()
            } else {
                Element::from(Space::new().height(size))
            }
        });

    column(chunks).spacing(theme::PREVIEW_GAP).into()
}

pub fn view(state: &State) -> Element<'_, Message> {

    let header = container(controls::copy_button(state.copied_until.is_some()))
        .width(Fill)
        .align_x(Right)
        .padding(theme::BAR_PAD);

    let body = scrollable(container(content(state)).width(Fill).padding(theme::PANE_PAD))
        .on_scroll(|view| Message::PreviewScrolled(view.absolute_offset().y, view.bounds().height))
        .width(Fill)
        .height(Fill);

    container(column![header, body])
        .width(Fill)
        .height(Fill)
        .style(theme::pane_alt)
        .into()
}