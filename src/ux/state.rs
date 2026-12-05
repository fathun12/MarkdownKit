use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::{markdown, text_editor};

const PREVIEW_DELAY: Duration = Duration::from_millis(300);
const FLASH: Duration = Duration::from_millis(1500);

use super::convert::Ocr;
use super::files::FileError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Edit,
    Split,
    Preview,
}

pub struct State {
    pub editor: text_editor::Content,
    pub preview: markdown::Content,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub mode: ViewMode,
    pub dark: bool,
    pub status: Option<String>,
    pub preview_due: Option<Instant>,
    pub copied_until: Option<Instant>,
    pub saved_until: Option<Instant>,
    pub busy: bool,
    pub closing: bool,
    pub preview_scroll: f32,
    pub preview_height: f32,
    pub chunk_heights: Vec<Option<f32>>,
    pub ocr: Ocr,
}

impl State {
    pub fn new() -> Self {
        Self {
            editor: text_editor::Content::new(),
            preview: markdown::Content::new(),
            path: None,
            dirty: false,
            mode: ViewMode::Split,
            dark: false,
            status: None,
            preview_due: None,
            copied_until: None,
            saved_until: None,
            busy: false,
            closing: false,
            preview_scroll: 0.0,
            preview_height: 2000.0,
            chunk_heights: Vec::new(),
            ocr: Ocr::Windows,
        }
    }

    pub fn file_name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Tanpa judul".to_string())
    }

    pub fn title(&self) -> String {
        let marker = if self.dirty { "*" } else { "" };
        format!("{}{} - MarkdownKit", self.file_name(), marker)
    }

    /// Preview hanya di-parse saat sedang terlihat.
    pub fn refresh_preview(&mut self) {
        self.preview_due = None;
        if self.mode != ViewMode::Edit {
            self.preview = markdown::Content::parse(&self.editor.text());
        }
    }

    /// Tunda parsing preview sampai pengetikan berhenti sejenak.
    pub fn schedule_preview(&mut self) {
        if self.mode != ViewMode::Edit {
            self.preview_due = Some(Instant::now() + PREVIEW_DELAY);
        }
    }

    /// Posisi kursor, mis. "Baris 120 / 5965".
    pub fn position(&self) -> String {
        let line = self.editor.cursor().position.line + 1;
        format!("Baris {line} / {}", self.editor.line_count())
    }

    pub fn measure_chunk(&mut self, index: usize, height: f32) {
        if index >= self.chunk_heights.len() {
            self.chunk_heights.resize(index + 1, None);
        }
        self.chunk_heights[index] = Some(height);
    }

    pub fn flash_copied(&mut self) {
        self.copied_until = Some(Instant::now() + FLASH);
    }

    pub fn flash_saved(&mut self) {
        self.saved_until = Some(Instant::now() + FLASH);
    }

    /// True selama ada yang menunggu waktu (preview atau umpan balik).
    pub fn has_timers(&self) -> bool {
        self.preview_due.is_some() || self.copied_until.is_some() || self.saved_until.is_some()
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        if self.preview_due.is_some_and(|due| now >= due) {
            self.refresh_preview();
        }
        for flash in [&mut self.copied_until, &mut self.saved_until] {
            if flash.is_some_and(|until| now >= until) {
                *flash = None;
            }
        }
    }

    pub fn load(&mut self, path: PathBuf, text: String) {
        self.editor = text_editor::Content::with_text(&text);
        self.path = Some(path);
        self.dirty = false;
        self.status = None;
        self.refresh_preview();
    }

        /// Hasil impor: dokumen baru tanpa path, dianggap belum tersimpan.
    pub fn load_text(&mut self, text: String) {
        self.editor = text_editor::Content::with_text(&text);
        self.path = None;
        self.dirty = true;
        self.status = None;
        self.refresh_preview();
    }

    pub fn report(&mut self, error: FileError) {
        if let FileError::Io(message) = error {
            self.status = Some(message);
        }
    }
}