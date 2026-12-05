# MarkdownKit

Editor Markdown yang ringan, bersih, dan cepat. Ditulis dengan Rust dan [iced](https://iced.rs), tanpa browser tertanam.

![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)
![Rust](https://img.shields.io/badge/Rust-2024_edition-orange.svg)

## Fitur

- **Tiga mode tampilan**: Edit, Split (editor dan preview berdampingan), dan Preview.
- **Preview langsung**, lengkap dengan syntax highlighting pada blok kode dan tautan yang bisa diklik.
- **Tema terang dan gelap**.
- **Simpan otomatis** tiap 30 detik untuk file yang sudah punya lokasi, plus konfirmasi sebelum membuang perubahan yang belum tersimpan.
- **Impor ke Markdown** dari DOCX, PPTX, XLSX, HTML, dan PDF.
- **Salin Markdown** dengan satu klik dari panel preview.
- Antarmuka minimalis dengan umpan balik yang jelas pada setiap aksi.

## Pintasan keyboard

| Pintasan | Aksi |
| --- | --- |
| `Ctrl+O` | Buka file |
| `Ctrl+S` | Simpan |
| `Ctrl+Shift+S` | Simpan sebagai |

## Impor dokumen

Tombol **Impor** mengubah dokumen menjadi Markdown dan membukanya sebagai dokumen baru.

| Format | Yang diambil |
| --- | --- |
| DOCX | Heading, paragraf, tebal/miring, daftar, tabel |
| PPTX | Judul slide, isi sebagai daftar, tabel |
| XLSX | Nilai sel per lembar, sebagai tabel |
| HTML | Struktur dokumen umum |
| PDF | Teks dengan perkiraan heading dari ukuran font; PDF hasil scan lewat OCR |
| Gambar (PNG, JPG, BMP, TIFF) | Teks hasil OCR |

Batasan yang perlu diketahui:

- Gambar tidak ikut diimpor.
- Daftar bernomor di DOCX menjadi daftar berpoin.
- Struktur PDF ditebak dari tata letak, jadi hasilnya terbaik pada dokumen yang rapi. Tabel di PDF tidak dijamin terbaca.
- OCR memakai mesin bawaan Windows dan butuh paket bahasa OCR terpasang. Windows tidak menyediakan OCR bahasa Indonesia, tetapi mesin Inggris tetap membaca huruf Latin. Hasilnya paragraf polos tanpa heading atau tabel.

## Memulai

### Prasyarat

- [Rust](https://rustup.rs) 1.85 atau lebih baru (edition 2024)
- Windows: [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) dengan workload C++

### Menjalankan

```powershell
git clone https://github.com/<username>/MarkdownKit.git
cd MarkdownKit
cargo run --release
```

### Membuat build rilis

```powershell
cargo build --release
```

Hasilnya ada di `target\release\markdownkit.exe`.

### Platform

Dikembangkan dan diuji di Windows. macOS dan Linux belum diuji. Di Linux, fitur windowing iced (`x11` atau `wayland`) perlu diaktifkan kembali di `Cargo.toml`.

## Arsitektur

Kode dipisah tegas antara logika dan tampilan, supaya mudah dirawat:

```
src/
├── main.rs            titik masuk aplikasi
├── ux/                logika (tanpa widget)
│   ├── message.rs     semua aksi/event
│   ├── state.rs       data aplikasi
│   ├── update.rs      reaksi state terhadap message
│   ├── files.rs       buka/simpan/impor (asinkron)
│   ├── subscription.rs  pintasan keyboard, autosave, timer
│   └── convert/       konverter per format dokumen
└── ui/                tampilan (tanpa logika)
    ├── theme.rs       satu-satunya tempat warna, font, ukuran, dan gaya
    ├── view.rs        susunan layout utama
    └── ...            toolbar, editor, preview, statusbar, controls
```

Aturannya:

- `ux/` tidak boleh mengimpor widget. Ia hanya mengurus state dan message.
- `ui/` hanya membaca state dan mengirim message. Ia tidak mengubah state sendiri.
- Seluruh gaya visual berada di `ui/theme.rs`. Merombak tampilan berarti menyentuh satu file itu saja.

## Teknologi

[iced](https://iced.rs) (GUI), [rfd](https://github.com/PolyMeilex/rfd) (dialog file), [zip](https://github.com/zip-rs/zip2) dan [roxmltree](https://github.com/RazrFalcon/roxmltree) (dokumen Office), [htmd](https://github.com/letmutex/htmd) (HTML), [pdf_oxide](https://github.com/yfedoseev/pdf_oxide) (PDF).

## Rencana

- [ ] Konfirmasi saat menutup jendela dengan perubahan yang belum tersimpan
- [ ] Preview yang hanya merender bagian yang terlihat, untuk dokumen sangat panjang
- [x] OCR untuk gambar dan PDF hasil scan (Windows OCR)
- [ ] Binary yang lebih kecil

## Berkontribusi

Kontribusi sangat diterima: laporan bug, saran, maupun pull request.

1. Fork repositori ini dan buat branch baru.
2. Ikuti aturan arsitektur di atas (pisahkan `ux/` dan `ui/`, gaya hanya di `theme.rs`).
3. Pastikan `cargo build` dan `cargo clippy` bersih dari error.
4. Buka pull request dengan penjelasan singkat tentang perubahannya.

Untuk perubahan besar, buka issue dulu agar bisa didiskusikan.

## Lisensi

Dirilis di bawah [Lisensi MIT](LICENSE). Bebas dipakai, diubah, dan dikembangkan bersama.