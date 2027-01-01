//! Real files on entities: documents, images and videos from disk.
//!
//! A file entity (Image, Video or Document) keeps its path in the `file` property, plus
//! `file_size`, `modified` and a `sha256` fingerprint for evidence integrity. A Person can
//! show a photo on the graph through the `photo` property. Thumbnails are decoded on a
//! background thread and cached as textures.

use eframe::egui;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

/// Property that holds a file entity's path.
pub const FILE: &str = "file";
/// Property that holds a person's photo path.
pub const PHOTO: &str = "photo";

/// Files bigger than this are not fingerprinted (hashing would stall the UI).
const HASH_LIMIT: u64 = 64 * 1024 * 1024;
/// Longest side of a cached thumbnail, in pixels.
const THUMB: u32 = 320;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Image,
    Video,
    Document,
}

impl Kind {
    /// Entity type id used for files of this kind.
    pub fn etype(self) -> &'static str {
        match self {
            Kind::Image => "Image",
            Kind::Video => "Video",
            Kind::Document => "Document",
        }
    }

    /// Link label from a person/entity to a file of this kind.
    pub fn link_label(self, from_person: bool) -> &'static str {
        match self {
            Kind::Image if from_person => "photo",
            Kind::Image => "image",
            Kind::Video => "video",
            Kind::Document => "document",
        }
    }
}

fn ext_of(p: &Path) -> String {
    p.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

const IMAGE_EXT: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "bmp", "gif", "webp", "tif", "tiff", "heic", "heif", "svg", "ico",
];
const VIDEO_EXT: &[&str] = &[
    "mp4", "m4v", "mkv", "avi", "mov", "webm", "wmv", "flv", "mpg", "mpeg", "3gp", "ts",
];
/// Images the thumbnail decoder can read.
const THUMB_EXT: &[&str] = &["png", "jpg", "jpeg", "jfif", "bmp", "gif", "webp"];

pub fn kind_of(p: &Path) -> Kind {
    let e = ext_of(p);
    if IMAGE_EXT.contains(&e.as_str()) {
        Kind::Image
    } else if VIDEO_EXT.contains(&e.as_str()) {
        Kind::Video
    } else {
        Kind::Document
    }
}

/// True when `p` is a picture mThreads can show as a thumbnail.
pub fn can_preview(p: &Path) -> bool {
    THUMB_EXT.contains(&ext_of(p).as_str())
}

/// Files that open as a graph or table import rather than becoming file entities.
pub fn is_graph_or_table(p: &Path) -> bool {
    matches!(
        ext_of(p).as_str(),
        "mthx"
            | "madhu"
            | "lattice"
            | "json"
            | "mtgx"
            | "mtgl"
            | "mtz"
            | "graphml"
            | "xml"
            | "zip"
            | "csv"
            | "tsv"
            | "txt"
            | "xlsx"
            | "xls"
            | "xlsm"
            | "ods"
    )
}

/// Upper-case extension for a small badge, e.g. "PDF".
pub fn badge(p: &str) -> String {
    let e = ext_of(Path::new(p)).to_uppercase();
    if e.len() > 4 {
        e[..4].to_string()
    } else {
        e
    }
}

/// Human-readable size, e.g. "2.4 MB".
pub fn human_size(n: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", units[i])
    }
}

/// Properties recorded for a file: path, size, modified time and SHA-256.
pub fn file_props(p: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    m.insert(FILE.to_string(), p.display().to_string());
    if let Ok(md) = std::fs::metadata(p) {
        m.insert("file_size".into(), human_size(md.len()));
        if let Ok(t) = md.modified() {
            let dt: chrono::DateTime<chrono::Local> = t.into();
            m.insert("modified".into(), dt.format("%Y-%m-%d %H:%M").to_string());
        }
        if md.len() <= HASH_LIMIT {
            if let Some(h) = sha256_file(p) {
                m.insert("sha256".into(), h);
            }
        }
    }
    m
}

pub fn sha256_file(p: &Path) -> Option<String> {
    let mut f = std::fs::File::open(p).ok()?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Find a stored file on disk. If the saved path is gone (graph moved to another
/// computer), look for a file with the same name next to the graph file.
pub fn resolve(stored: &str, graph: Option<&Path>) -> Option<PathBuf> {
    let p = PathBuf::from(stored);
    if p.is_file() {
        return Some(p);
    }
    let dir = graph?.parent()?;
    if p.is_relative() {
        let q = dir.join(&p);
        if q.is_file() {
            return Some(q);
        }
    }
    let q = dir.join(p.file_name()?);
    q.is_file().then_some(q)
}

/// Open the system file manager with `p` highlighted (or its folder).
pub fn show_in_folder(p: &Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer")
            .arg(format!("/select,{}", p.display()))
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg("-R").arg(p).spawn();
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        if let Some(d) = p.parent() {
            let _ = open::that(d);
        }
    }
}

enum Thumb {
    Loading,
    Ready(egui::TextureHandle),
    Failed,
}

/// Background-decoded image thumbnails, cached by path.
pub struct Thumbs {
    map: HashMap<PathBuf, Thumb>,
    /// stored path -> where it was found on disk (cached so the graph does not hit the disk every frame)
    paths: HashMap<String, Option<PathBuf>>,
    tx: Sender<(PathBuf, Option<egui::ColorImage>)>,
    rx: Receiver<(PathBuf, Option<egui::ColorImage>)>,
}

impl Default for Thumbs {
    fn default() -> Self {
        let (tx, rx) = channel();
        Thumbs {
            map: HashMap::new(),
            paths: HashMap::new(),
            tx,
            rx,
        }
    }
}

impl Thumbs {
    /// Turn finished decodes into textures. Call once per frame.
    pub fn poll(&mut self, ctx: &egui::Context) {
        while let Ok((p, img)) = self.rx.try_recv() {
            let t = match img {
                Some(img) => Thumb::Ready(ctx.load_texture(
                    format!("thumb:{}", p.display()),
                    img,
                    egui::TextureOptions::LINEAR,
                )),
                None => Thumb::Failed,
            };
            self.map.insert(p, t);
        }
    }

    /// The thumbnail for `p`, starting a background decode on first use.
    pub fn get(&mut self, ctx: &egui::Context, p: &Path) -> Option<egui::TextureHandle> {
        if let Some(t) = self.map.get(p) {
            return match t {
                Thumb::Ready(h) => Some(h.clone()),
                _ => None,
            };
        }
        if !can_preview(p) {
            self.map.insert(p.to_path_buf(), Thumb::Failed);
            return None;
        }
        self.map.insert(p.to_path_buf(), Thumb::Loading);
        let tx = self.tx.clone();
        let path = p.to_path_buf();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let img = image::open(&path).ok().map(|i| {
                let t = i.thumbnail(THUMB, THUMB).to_rgba8();
                let size = [t.width() as usize, t.height() as usize];
                egui::ColorImage::from_rgba_unmultiplied(size, t.as_raw())
            });
            let _ = tx.send((path, img));
            ctx.request_repaint();
        });
        None
    }

    /// [`resolve`] with a cache.
    pub fn resolve(&mut self, stored: &str, graph: Option<&Path>) -> Option<PathBuf> {
        if let Some(r) = self.paths.get(stored) {
            return r.clone();
        }
        let r = resolve(stored, graph);
        self.paths.insert(stored.to_string(), r.clone());
        r
    }

    /// Forget a path so it is found and decoded again (e.g. after the file was replaced).
    pub fn forget(&mut self, p: &Path) {
        self.map.remove(p);
        self.paths.clear();
    }

    /// Look up every stored path again (e.g. after opening another graph).
    pub fn clear_paths(&mut self) {
        self.paths.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind_of(Path::new("a/b/photo.JPG")), Kind::Image);
        assert_eq!(kind_of(Path::new("clip.mp4")), Kind::Video);
        assert_eq!(kind_of(Path::new("report.pdf")), Kind::Document);
        assert_eq!(kind_of(Path::new("noext")), Kind::Document);
        assert!(is_graph_or_table(Path::new("case.mthx")));
        assert!(!is_graph_or_table(Path::new("scan.pdf")));
    }

    #[test]
    fn sizes_and_badges() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(2048), "2.0 KB");
        assert_eq!(badge("C:/x/report.pdf"), "PDF");
        assert_eq!(badge("deck.pptx"), "PPTX");
    }

    #[test]
    fn props_include_hash() {
        let dir = std::env::temp_dir().join(format!("mthreads_media_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("note.txt");
        std::fs::write(&f, b"abc").unwrap();
        let m = file_props(&f);
        assert_eq!(
            m.get("sha256").map(String::as_str),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert_eq!(m.get("file_size").map(String::as_str), Some("3 B"));
        // a graph moved elsewhere still finds the file next to it
        let moved = resolve("Z:/nowhere/note.txt", Some(&dir.join("case.mthx")));
        assert_eq!(moved, Some(f.clone()));
        std::fs::remove_dir_all(&dir).ok();
    }
}
