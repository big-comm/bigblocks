//! The small files the game keeps in the user's data directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gtk::glib;

pub fn path(name: &str) -> PathBuf {
    glib::user_data_dir().join("bigblocks").join(name)
}

/// `None` for a file that does not exist.
pub fn read(file: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Reads and parses a file. One it cannot read is renamed to end in `.damaged`, so the
/// next save spares it.
pub fn load<T>(file: &Path, parse: impl Fn(&str) -> io::Result<T>) -> io::Result<Option<T>> {
    let loaded = read(file).and_then(|text| text.as_deref().map(parse).transpose());
    if loaded.is_err() {
        fs::rename(file, file.with_added_extension("damaged"))?;
    }
    loaded
}

pub fn save(file: &Path, text: &str) -> io::Result<()> {
    if let Some(directory) = file.parent() {
        fs::create_dir_all(directory)?;
    }
    let temporary = file.with_added_extension("tmp");
    fs::write(&temporary, text)?;
    fs::rename(temporary, file)
}

pub fn damaged(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}

/// A directory of its own for one test.
#[cfg(test)]
pub struct Scratch(pub PathBuf);

#[cfg(test)]
impl Scratch {
    pub fn new(name: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("bigblocks-{name}-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }
}

#[cfg(test)]
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
