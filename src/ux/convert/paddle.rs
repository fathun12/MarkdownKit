pub use imp::{image, pdf};

#[cfg(feature = "paddle")]
mod imp {
    use std::path::Path;

    use oar_ocr::prelude::*;

    use crate::ux::convert::ocr;

    pub fn image(path: &Path) -> Result<String, String> {
        recognize(vec![load_image(path).map_err(|e| e.to_string())?])
    }

    pub fn pdf(path: &Path) -> Result<String, String> {
        let pages = ocr::png_pages(path)?
            .iter()
            .map(|png| ::image::load_from_memory(png).map(|page| page.to_rgb8()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        recognize(pages)
    }

    /// Model diunduh otomatis saat pertama dipakai, lalu disimpan di ~/.oar.
    fn recognize(pages: Vec<::image::RgbImage>) -> Result<String, String> {
        let engine = OAROCRBuilder::pp_ocrv6(PpOcrV6Size::Small)
            .build()
            .map_err(|e| e.to_string())?;

        let mut texts = Vec::new();
        for page in pages {
            for result in engine.predict(vec![page]).map_err(|e| e.to_string())? {
                texts.push(result.concatenated_text("\n"));
            }
        }

        let text = texts.join("\n\n");
        if text.trim().is_empty() {
            return Err("Tidak ada teks yang terbaca.".to_string());
        }
        Ok(text)
    }
}

#[cfg(not(feature = "paddle"))]
mod imp {
    use std::path::Path;

    const DISABLED: &str = "Build ini tidak menyertakan PaddleOCR.";

    pub fn image(_: &Path) -> Result<String, String> {
        Err(DISABLED.to_string())
    }

    pub fn pdf(_: &Path) -> Result<String, String> {
        Err(DISABLED.to_string())
    }
}