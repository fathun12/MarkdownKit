mod docx;
mod html;
mod ocr;
mod paddle;
mod pdf;
mod pptx;
mod util;
mod xlsx;

use std::fs::File;
use std::io::Read;
use std::path::Path;

use zip::ZipArchive;

pub type Archive = ZipArchive<File>;

pub const EXTENSIONS: &[&str] = &[
    "docx", "pptx", "xlsx", "html", "htm", "pdf", "png", "jpg", "jpeg", "bmp", "tif", "tiff",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ocr {
    Windows,
    Paddle,
}

impl Ocr {
    pub const ALL: &[Ocr] = &[Ocr::Windows, Ocr::Paddle];
}

impl std::fmt::Display for Ocr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Ocr::Windows => "OCR: Windows",
            Ocr::Paddle => "OCR: Paddle",
        })
    }
}

/// Pintu masuk tunggal: pilih converter berdasarkan ekstensi file.
pub fn to_markdown(path: &Path, engine: Ocr) -> Result<String, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "docx" => docx::convert(&mut open_zip(path)?),
        "pptx" => pptx::convert(&mut open_zip(path)?),
        "xlsx" => xlsx::convert(&mut open_zip(path)?),
        "html" | "htm" => html::convert(path),
        "pdf" => pdf::convert(path, engine),
        "png" | "jpg" | "jpeg" | "bmp" | "tif" | "tiff" => match engine {
            Ocr::Windows => ocr::image(path),
            Ocr::Paddle => paddle::image(path),
        },
        other => Err(format!("Format .{other} belum didukung")),
    }
}

fn open_zip(path: &Path) -> Result<Archive, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    ZipArchive::new(file).map_err(|e| e.to_string())
}

fn read_entry(archive: &mut Archive, name: &str) -> Result<String, String> {
    let mut entry = archive.by_name(name).map_err(|e| format!("{name}: {e}"))?;
    let mut text = String::new();
    entry.read_to_string(&mut text).map_err(|e| e.to_string())?;
    Ok(text)
}

/// Daftar entri "<prefix><angka>.xml" (slide1.xml, sheet2.xml, ...) terurut numerik.
fn numbered(archive: &Archive, prefix: &str) -> Vec<(u32, String)> {
    let mut found: Vec<(u32, String)> = archive
        .file_names()
        .filter_map(Result::ok)
        .filter_map(|name| {
            let num = name.strip_prefix(prefix)?.strip_suffix(".xml")?.parse().ok()?;
            Some((num, name.to_string()))
        })
        .collect();
    found.sort();
    found
}