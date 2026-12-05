# MarkdownKit

[Bahasa Indonesia](README.md)

A light, clean, and fast Markdown editor for Windows, written in Rust with [iced](https://iced.rs). No embedded browser.

## Features

- Edit, Split, and Preview modes
- Live preview with syntax highlighting and clickable links
- Light and dark themes
- Autosave every 30 seconds for files that already have a location
- Confirmation before discarding unsaved changes, including on window close
- Import DOCX, PPTX, XLSX, HTML, and PDF as Markdown
- Two OCR engines for images and scanned PDFs: Windows OCR and PaddleOCR
- Copy Markdown with one click

## Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+O` | Open |
| `Ctrl+S` | Save |
| `Ctrl+Shift+S` | Save as |

## OCR

Switch engines with the **OCR** button in the toolbar.

- **Windows OCR** needs a Windows OCR language pack.
- **PaddleOCR** (PP-OCRv6 small) downloads its models on first use, so it needs an internet connection once.

## Limitations

- Images are not imported.
- Numbered lists in DOCX become bullet lists.
- Tables in PDF files may not be detected.
- OCR output is plain text without headings or tables.
- The editor scrollbar follows the cursor, not the mouse wheel.

## Build

Requires Rust 1.95 or newer and Visual Studio Build Tools with the C++ workload.

```powershell
git clone https://github.com/fathun12/MarkdownKit.git
cd MarkdownKit
cargo run --release
```

To build without PaddleOCR (smaller binary):

```powershell
cargo build --release --no-default-features
```

## License

[MIT](LICENSE)