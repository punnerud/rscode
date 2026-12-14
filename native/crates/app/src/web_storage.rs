//! The browser's file storage: the in-memory tree is gone with the page, so the files under `FILES` are copied to
//! IndexedDB (web_storage.js) as they change and the page mounts them again before the app starts (`restored`).
//! `sync` compares the folder with what was last stored; the workbench runs it on a timer and the page as it hides.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/web_storage.js")]
extern "C" {
    fn put(path: &str, bytes: &[u8]);
    fn remove(path: &str);
    fn download(name: &str, bytes: &[u8]);
    fn share(name: &str, bytes: &[u8]);
    fn narrow() -> bool;
    fn apple() -> bool;
    fn keep_open(paths: &str);
    fn take_open() -> String;
}

/// The page runs on an Apple device, asked once.
pub fn is_apple() -> bool {
    static APPLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *APPLE.get_or_init(apple)
}

/// The page is as narrow as a phone's.
pub fn is_narrow() -> bool {
    narrow()
}

/// The folder the browser build keeps the user's files in, and opens as its workspace.
pub const FILES: &str = "/files";

/// What tells a stored file from a changed one: its length and its modification time, as text.
type Stamp = (u64, String);

thread_local! {
    /// The stored files: the modification time and length each had when it was stored.
    static STORED: RefCell<HashMap<PathBuf, Stamp>> = RefCell::new(HashMap::new());
    /// The path a save dialog gave: handed to the browser as a download once the file is written.
    static EXPORT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

fn stamp(path: &Path) -> Option<Stamp> {
    let metadata = vfs::metadata(path).ok()?;
    Some((metadata.len(), format!("{:?}", metadata.modified().ok())))
}

/// A file the page read back from the storage and mounted: it is not stored again until it changes.
pub fn restored(path: &Path) {
    if let Some(stamp) = stamp(path) {
        STORED.with_borrow_mut(|stored| stored.insert(path.to_path_buf(), stamp));
    }
}

/// The file a save dialog named is downloaded when it has been written (`sync`).
pub fn export_when_saved(path: PathBuf) {
    EXPORT.with_borrow_mut(|export| *export = Some(path));
}

/// Offers the file to the system's share sheet or as a download; inside the tap that asked for it.
pub fn share_file(path: &Path) -> std::io::Result<()> {
    let bytes = vfs::fs::read(path)?;
    share(&path.file_name().unwrap_or_default().to_string_lossy(), &bytes);
    Ok(())
}

fn files_under(folder: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = vfs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        match vfs::is_dir(&path) {
            true => files_under(&path, files),
            false => files.push(path),
        }
    }
}

/// Keeps the open files' paths over a reload of the page (the display language's restart).
pub fn keep_open_files(paths: &[PathBuf]) {
    keep_open(&paths.iter().map(|path| path.to_string_lossy()).collect::<Vec<_>>().join("\n"));
}

/// The files the last page kept open, those still stored; asked once.
pub fn take_open_files() -> Vec<String> {
    take_open().lines().filter(|path| Path::new(path).starts_with(FILES) && vfs::exists(path)).map(str::to_owned).collect()
}

/// Stores the files that changed since the last call and forgets those that are gone; true when any did.
pub fn sync() -> bool {
    let mut files = Vec::new();
    files_under(Path::new(FILES), &mut files);
    let export = EXPORT.with_borrow(Clone::clone);
    STORED.with_borrow_mut(|stored| {
        let mut changed = false;
        for path in &files {
            let Some(stamp) = stamp(path) else { continue };
            if stored.get(path) == Some(&stamp) {
                continue;
            }
            let Ok(bytes) = vfs::fs::read(path) else { continue };
            put(&path.to_string_lossy(), &bytes);
            if export.as_ref() == Some(path) {
                download(&path.file_name().unwrap_or_default().to_string_lossy(), &bytes);
                EXPORT.with_borrow_mut(|export| *export = None);
            }
            stored.insert(path.clone(), stamp);
            changed = true;
        }
        let gone: Vec<PathBuf> = stored.keys().filter(|path| !files.contains(path)).cloned().collect();
        for path in gone {
            remove(&path.to_string_lossy());
            stored.remove(&path);
            changed = true;
        }
        changed
    })
}
