pub use imp::{image, pdf, png_pages};

#[cfg(windows)]
mod imp {
    use std::path::Path;

    use windows::core::{Interface, HSTRING};
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat};
    use windows::Media::Ocr::{OcrEngine, OcrResult};
    use windows::Storage::Streams::{DataReader, IRandomAccessStream, InMemoryRandomAccessStream};
    use windows::Storage::{FileAccessMode, StorageFile};
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    const PDF_WIDTH: u32 = 2000;
    const NO_LANGUAGE: &str = "Paket bahasa OCR Windows belum terpasang (Pengaturan > Waktu & bahasa > Bahasa & wilayah).";
    const NO_TEXT: &str = "Tidak ada teks yang terbaca.";

    pub fn image(path: &Path) -> Result<String, String> {
        init();
        let engine = engine()?;
        let run = || -> windows::core::Result<String> {
            let file = StorageFile::GetFileFromPathAsync(&hstring(path))?.get()?;
            let stream = file.OpenAsync(FileAccessMode::Read)?.get()?;
            recognize(&engine, &stream)
        };
        non_empty(run().map_err(|e| e.to_string())?)
    }

    pub fn pdf(path: &Path) -> Result<String, String> {
        init();
        let engine = engine()?;
        let run = || -> windows::core::Result<String> {
            let mut texts = Vec::new();
            for stream in pages(path)? {
                let text = recognize(&engine, &stream)?;
                if !text.trim().is_empty() {
                    texts.push(text);
                }
            }
            Ok(texts.join("\n\n"))
        };
        non_empty(run().map_err(|e| e.to_string())?)
    }

    /// Halaman PDF sebagai byte PNG, untuk mesin OCR di luar Windows.
    pub fn png_pages(path: &Path) -> Result<Vec<Vec<u8>>, String> {
        init();
        let run = || -> windows::core::Result<Vec<Vec<u8>>> {
            pages(path)?
                .iter()
                .map(|stream| {
                    let size = stream.Size()? as u32;
                    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
                    reader.LoadAsync(size)?.get()?;
                    let mut bytes = vec![0; size as usize];
                    reader.ReadBytes(&mut bytes)?;
                    Ok(bytes)
                })
                .collect()
        };
        run().map_err(|e| e.to_string())
    }

    fn pages(path: &Path) -> windows::core::Result<Vec<IRandomAccessStream>> {
        let file = StorageFile::GetFileFromPathAsync(&hstring(path))?.get()?;
        let document = PdfDocument::LoadFromFileAsync(&file)?.get()?;
        let options = PdfPageRenderOptions::new()?;
        options.SetDestinationWidth(PDF_WIDTH)?;

        (0..document.PageCount()?)
            .map(|index| {
                let page = document.GetPage(index)?;
                let stream: IRandomAccessStream = InMemoryRandomAccessStream::new()?.cast()?;
                page.RenderWithOptionsToStreamAsync(&stream, &options)?.get()?;
                stream.Seek(0)?;
                Ok(stream)
            })
            .collect()
    }

    /// Thread pool tokio tidak menginisialisasi WinRT sendiri.
    fn init() {
        let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
    }

    fn hstring(path: &Path) -> HSTRING {
        HSTRING::from(path.to_string_lossy().as_ref())
    }

    fn engine() -> Result<OcrEngine, String> {
        OcrEngine::TryCreateFromUserProfileLanguages()
            .or_else(|_| {
                let english = Language::CreateLanguage(&HSTRING::from("en-US"))?;
                OcrEngine::TryCreateFromLanguage(&english)
            })
            .map_err(|_| NO_LANGUAGE.to_string())
    }

    fn recognize(engine: &OcrEngine, stream: &IRandomAccessStream) -> windows::core::Result<String> {
        let decoder = BitmapDecoder::CreateAsync(stream)?.get()?;
        let bitmap = decoder
            .GetSoftwareBitmapConvertedAsync(BitmapPixelFormat::Bgra8, BitmapAlphaMode::Premultiplied)?
            .get()?;
        let result = engine.RecognizeAsync(&bitmap)?.get()?;
        layout(&result)
    }

    /// Susun baris OCR jadi paragraf: jarak vertikal besar = paragraf baru.
    fn layout(result: &OcrResult) -> windows::core::Result<String> {
        let lines = result.Lines()?;
        let mut out = String::new();
        let mut previous_bottom: Option<f32> = None;

        for i in 0..lines.Size()? {
            let line = lines.GetAt(i)?;
            let text = line.Text()?.to_string();
            let text = text.trim();
            if text.is_empty() {
                continue;
            }

            let rect = line.Words()?.GetAt(0)?.BoundingRect()?;
            if let Some(bottom) = previous_bottom {
                out.push_str(if rect.Y - bottom > rect.Height * 0.8 { "\n\n" } else { " " });
            }
            out.push_str(text);
            previous_bottom = Some(rect.Y + rect.Height);
        }
        Ok(out)
    }

    fn non_empty(text: String) -> Result<String, String> {
        if text.trim().is_empty() {
            Err(NO_TEXT.to_string())
        } else {
            Ok(text)
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::Path;

    const UNSUPPORTED: &str = "OCR saat ini hanya tersedia di Windows.";

    pub fn image(_: &Path) -> Result<String, String> {
        Err(UNSUPPORTED.to_string())
    }

    pub fn pdf(_: &Path) -> Result<String, String> {
        Err(UNSUPPORTED.to_string())
    }

    pub fn png_pages(_: &Path) -> Result<Vec<Vec<u8>>, String> {
        Err(UNSUPPORTED.to_string())
    }
}