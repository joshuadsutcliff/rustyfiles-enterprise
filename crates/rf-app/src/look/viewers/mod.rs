//! Görüntüleyiciler. Öncelikler QuickLook'unkiler: Resim 0, Video −3, Arşiv −5, Metin −5,
//! Bilgi kartı en son. Eşit öncelikte kayıt sırası geçerli (arşiv metinden önce).

#[cfg(feature = "archive")]
pub mod archive;
/// (not in `all`: made for two files, see `LookManager::compare`)
pub mod compare;
pub mod csv;
pub mod document;
#[cfg(feature = "email")]
pub mod email;
pub mod font;
pub mod hex;
pub mod image;
pub mod info;
pub mod markdown;
pub mod pdf;
pub mod rd_video;
pub(crate) mod rtl_markdown;
pub mod text;
mod text_select;
pub mod video;
pub mod zoom;

use super::viewer::Viewer;

pub fn all() -> Vec<Box<dyn Viewer>> {
    let mut v: Vec<Box<dyn Viewer>> = vec![
        Box::new(image::ImageViewer::default()),
        Box::new(video::VideoViewer::default()),
        Box::new(pdf::PdfViewer::default()),
        // (before the archive viewer: a docx is a zip, and equal priorities go in this order)
        Box::new(document::DocumentViewer::default()),
    ];
    #[cfg(feature = "archive")]
    v.push(Box::new(archive::ArchiveViewer::default()));
    v.push(Box::new(markdown::MarkdownViewer::default()));
    v.push(Box::new(csv::CsvViewer::default()));
    #[cfg(feature = "email")]
    v.push(Box::new(email::EmailViewer::default()));
    v.push(Box::new(font::FontViewer::default()));
    v.push(Box::new(hex::HexViewer::default()));
    v.push(Box::new(text::TextViewer::default()));
    v
}

pub(crate) fn file_name(p: &std::path::Path) -> String {
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string_lossy().into_owned());
    crate::rtl::display_text(&name)
}
