use iced::widget::text_editor::{Cursor, Position};
use iced::{clipboard, Task};

use super::convert::Ocr;
use super::files::{self, CloseChoice};
use super::message::{Intent, Message};
use super::state::State;

pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::Edit(action) => {
            let is_edit = action.is_edit();
            state.editor.perform(action);
            if is_edit {
                state.dirty = true;
                state.status = None;
                state.schedule_preview();
            }
        }
        Message::Open => return begin(state, Intent::Open),
        Message::Import => return begin(state, Intent::Import),
        Message::Confirmed(intent, true) => return run(intent),
        Message::Confirmed(_, false) => {}
        Message::ImportPicked(result) => match result {
            Ok(path) => {
                state.busy = true;
                return Task::perform(files::convert_file(path, state.ocr), Message::Imported);
            }
            Err(error) => state.report(error),
        },
        Message::Imported(result) => {
            state.busy = false;
            match result {
                Ok(text) => state.load_text(text),
                Err(error) => state.report(error),
            }
        }
        Message::Opened(result) => match result {
            Ok((path, text)) => state.load(path, text),
            Err(error) => state.report(error),
        },
        Message::Save => {
            return Task::perform(
                files::save(state.path.clone(), state.editor.text()),
                Message::Saved,
            );
        }
        Message::SaveAs => {
            return Task::perform(files::save(None, state.editor.text()), Message::Saved);
        }
        Message::Saved(result) => match result {
            Ok(path) => {
                state.path = Some(path);
                state.dirty = false;
                state.status = None;
                state.flash_saved();
            }
            Err(error) => state.report(error),
        },
        Message::SetMode(mode) => {
            state.mode = mode;
            state.refresh_preview();
        }
        Message::ToggleTheme => state.dark = !state.dark,
        Message::Tick => state.tick(),
        Message::CopyMarkdown => {
            state.flash_copied();
            return clipboard::write(state.editor.text());
        }
        Message::LinkClicked(uri) => {
            if uri.starts_with("http://") || uri.starts_with("https://") {
                let _ = open::that_detached(uri);
            }
        }
        Message::CloseRequested => {
            if !state.dirty {
                return iced::exit();
            }
            if !state.closing {
                state.closing = true;
                return Task::perform(files::confirm_close(), Message::CloseAnswered);
            }
        }
        Message::CloseAnswered(choice) => match choice {
            CloseChoice::Save => {
                return Task::perform(
                    files::save(state.path.clone(), state.editor.text()),
                    Message::CloseSaved,
                );
            }
            CloseChoice::Discard => return iced::exit(),
            CloseChoice::Cancel => state.closing = false,
        },
        Message::CloseSaved(result) => match result {
            Ok(_) => return iced::exit(),
            Err(error) => {
                state.closing = false;
                state.report(error);
            }
        },
        Message::PreviewScrolled(offset, height) => {
            state.preview_scroll = offset;
            state.preview_height = height;
        }
        Message::ChunkMeasured(index, height) => state.measure_chunk(index, height),
        Message::JumpTo(line) => state.editor.move_to(Cursor {
            position: Position { line, column: 0 },
            selection: None,
        }),
        Message::ToggleOcr => {
            state.ocr = match state.ocr {
                Ocr::Windows => Ocr::Paddle,
                Ocr::Paddle => Ocr::Windows,
            }
        }
    }
    Task::none()
}

/// Jika ada perubahan belum tersimpan, minta konfirmasi dulu.
fn begin(state: &State, intent: Intent) -> Task<Message> {
    if state.dirty {
        Task::perform(files::confirm_discard(), move |yes| {
            Message::Confirmed(intent, yes)
        })
    } else {
        run(intent)
    }
}

fn run(intent: Intent) -> Task<Message> {
    match intent {
        Intent::Open => Task::perform(files::open(), Message::Opened),
        Intent::Import => Task::perform(files::pick_import(), Message::ImportPicked),
    }
}