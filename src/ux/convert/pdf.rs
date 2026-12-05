use std::path::Path;

use super::{ocr, paddle, Ocr};
use pdf_oxide::converters::ConversionOptions;
use pdf_oxide::PdfDocument;

pub fn convert(path: &Path, engine: Ocr) -> Result<String, String> {
    let doc = PdfDocument::open(path).map_err(|e| e.to_string())?;
    let pages = doc.page_count().map_err(|e| e.to_string())?;
    let options = ConversionOptions::default();

    let mut out = String::new();
    for page in 0..pages {
        let markdown = doc
            .to_markdown(page, &options)
            .map_err(|e| format!("Halaman {}: {e}", page + 1))?;
        let markdown = markdown.trim();
        if !markdown.is_empty() {
            out.push_str(markdown);
            out.push_str("\n\n");
        }
    }

    if out.is_empty() {
        return match engine {
            Ocr::Windows => ocr::pdf(path),
            Ocr::Paddle => paddle::pdf(path),
        };
    }
    Ok(out)
}