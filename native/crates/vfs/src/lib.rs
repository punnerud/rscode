//! The filesystem the port's crates go through. On a native target `vfs::fs` is `std::fs` and the path queries
//! are `Path`'s own methods, so nothing changes there. In the browser (`target_family = "wasm"`), where every
//! `std::fs` call fails, `vfs::fs` is [`memory`]: the same names over a tree held in the process, which the page
//! fills with [`mount`].
//!
//! `Path::exists`, `Path::is_dir` and their siblings are inherent methods that always ask the operating system, so
//! code asks through the free functions here instead: `vfs::exists(&path)` for `path.exists()`.

use std::io;
use std::path::{Path, PathBuf};

pub mod memory;

#[cfg(not(target_family = "wasm"))]
pub use std::fs;

#[cfg(target_family = "wasm")]
pub use memory as fs;
#[cfg(target_family = "wasm")]
pub use memory::mount;

/// `Path::exists`.
#[inline]
pub fn exists(path: impl AsRef<Path>) -> bool {
    #[cfg(not(target_family = "wasm"))]
    return path.as_ref().exists();
    #[cfg(target_family = "wasm")]
    return memory::metadata(path).is_ok();
}

/// `Path::try_exists`.
#[inline]
pub fn try_exists(path: impl AsRef<Path>) -> io::Result<bool> {
    #[cfg(not(target_family = "wasm"))]
    return path.as_ref().try_exists();
    #[cfg(target_family = "wasm")]
    return memory::exists(path);
}

/// `Path::is_file`.
#[inline]
pub fn is_file(path: impl AsRef<Path>) -> bool {
    #[cfg(not(target_family = "wasm"))]
    return path.as_ref().is_file();
    #[cfg(target_family = "wasm")]
    return memory::metadata(path).is_ok_and(|metadata| metadata.is_file());
}

/// `Path::is_dir`.
#[inline]
pub fn is_dir(path: impl AsRef<Path>) -> bool {
    #[cfg(not(target_family = "wasm"))]
    return path.as_ref().is_dir();
    #[cfg(target_family = "wasm")]
    return memory::metadata(path).is_ok_and(|metadata| metadata.is_dir());
}

/// `Path::is_symlink`.
#[inline]
pub fn is_symlink(path: impl AsRef<Path>) -> bool {
    #[cfg(not(target_family = "wasm"))]
    return path.as_ref().is_symlink();
    #[cfg(target_family = "wasm")]
    return memory::symlink_metadata(path).is_ok_and(|metadata| metadata.is_symlink());
}

/// `Path::metadata`.
#[inline]
pub fn metadata(path: impl AsRef<Path>) -> io::Result<fs::Metadata> {
    fs::metadata(path)
}

/// `Path::symlink_metadata`.
#[inline]
pub fn symlink_metadata(path: impl AsRef<Path>) -> io::Result<fs::Metadata> {
    fs::symlink_metadata(path)
}

/// `Path::canonicalize`.
#[inline]
pub fn canonicalize(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    fs::canonicalize(path)
}

/// `Path::read_link`.
#[inline]
pub fn read_link(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    fs::read_link(path)
}

/// `Path::read_dir`.
#[inline]
pub fn read_dir(path: impl AsRef<Path>) -> io::Result<fs::ReadDir> {
    fs::read_dir(path)
}
