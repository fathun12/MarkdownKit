use std::path::PathBuf;

use iced::widget::{markdown, text_editor};

use super::convert::Ocr;
use super::files::{CloseChoice, FileError};
use super::state::ViewMode;

/// Aksi yang menimpa isi editor, sehingga perlu konfirmasi jika ada perubahan.
#[derive(Debug, Clone, Copy)]
pub enum Intent {
    Open,
    Import,
}

#[derive(Debug, Clone)]
pub enum Message {
    Edit(text_editor::Action),
    Open,
    Import,
    Confirmed(Intent, bool),
    ImportPicked(Result<PathBuf, FileError>),
    Imported(Result<String, FileError>),
    Opened(Result<(PathBuf, String), FileError>),
    Save,
    SaveAs,
    Saved(Result<PathBuf, FileError>),
    SetMode(ViewMode),
    ToggleTheme,
    Tick,
    CopyMarkdown,
    LinkClicked(markdown::Uri),
    CloseRequested,
    CloseAnswered(CloseChoice),
    CloseSaved(Result<PathBuf, FileError>),
    PreviewScrolled(f32, f32),
    ChunkMeasured(usize, f32),
    JumpTo(usize),
    SetOcr(Ocr),
}