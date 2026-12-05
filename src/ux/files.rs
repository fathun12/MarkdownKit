use std::path::PathBuf;

use rfd::{AsyncFileDialog, AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};

use super::convert::{self, Ocr};

#[derive(Debug, Clone)]
pub enum FileError {
    Cancelled,
    Io(String),
}

fn dialog() -> AsyncFileDialog {
    AsyncFileDialog::new().add_filter("Markdown", &["md", "markdown", "txt"])
}

pub async fn open() -> Result<(PathBuf, String), FileError> {
    let handle = dialog().pick_file().await.ok_or(FileError::Cancelled)?;
    let path = handle.path().to_path_buf();
    let text = tokio::fs::read_to_string(&path)
        .await
        .map_err(|e| FileError::Io(e.to_string()))?;
    Ok((path, text))
}

pub async fn save(path: Option<PathBuf>, text: String) -> Result<PathBuf, FileError> {
    let path = match path {
        Some(path) => path,
        None => dialog()
            .set_file_name("untitled.md")
            .save_file()
            .await
            .ok_or(FileError::Cancelled)?
            .path()
            .to_path_buf(),
    };
    tokio::fs::write(&path, text)
        .await
        .map_err(|e| FileError::Io(e.to_string()))?;
    Ok(path)
}

pub async fn confirm_discard() -> bool {
    let answer = AsyncMessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title("Perubahan belum disimpan")
        .set_description("Buang perubahan dan buka file lain?")
        .set_buttons(MessageButtons::YesNo)
        .show()
        .await;

    matches!(answer, MessageDialogResult::Yes)
}

#[derive(Debug, Clone, Copy)]
pub enum CloseChoice {
    Save,
    Discard,
    Cancel,
}

pub async fn confirm_close() -> CloseChoice {
    let answer = AsyncMessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title("Perubahan belum disimpan")
        .set_description("Simpan perubahan sebelum keluar?")
        .set_buttons(MessageButtons::YesNoCancel)
        .show()
        .await;

    match answer {
        MessageDialogResult::Yes => CloseChoice::Save,
        MessageDialogResult::No => CloseChoice::Discard,
        _ => CloseChoice::Cancel,
    }
}

pub async fn pick_import() -> Result<PathBuf, FileError> {
    let handle = AsyncFileDialog::new()
        .add_filter("Dokumen dan gambar", convert::EXTENSIONS)
        .pick_file()
        .await
        .ok_or(FileError::Cancelled)?;
    Ok(handle.path().to_path_buf())
}

pub async fn convert_file(path: PathBuf, engine: Ocr) -> Result<String, FileError> {
    tokio::task::spawn_blocking(move || convert::to_markdown(&path, engine))
        .await
        .map_err(|e| FileError::Io(e.to_string()))?
        .map_err(FileError::Io)
}