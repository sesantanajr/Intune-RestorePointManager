//! The log file: `%SystemRoot%\Logs\RestorePointManager\RestorePointManager.log`, one line per entry, UTF-8.

use super::device::{WindowsZone, now};
use super::log_directory;
use crate::clock::Zone;
use crate::engine::Level;
use std::cell::Cell;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

/// The file is renamed to `.log.1` when it reaches this size, so both together use 2 MB at most.
const LARGEST_SIZE: u64 = 1 << 20;

const BYTE_ORDER_MARK: &str = "\u{feff}";

pub struct Log {
    pub verbose: Cell<bool>,
    /// Also show the entries on the screen.
    pub echo: bool,
}

impl Log {
    pub fn new(echo: bool) -> Self {
        Self { verbose: Cell::new(false), echo }
    }

    /// Writes one entry. A problem with the log never stops the engine.
    pub fn write(&self, level: Level, text: &str) {
        let label = match level {
            Level::Debug if !self.verbose.get() => return,
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warning => "WARN",
            Level::Error => "ERROR",
        };
        let text = text.replace(['\r', '\n'], " ");
        if self.echo {
            super::report::print(&format!("[{label}] {text}"));
        }
        let line = format!("{} [{label}] {text}\r\n", WindowsZone.to_local(now()));
        if let Ok(mut file) = open() {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

pub fn path() -> PathBuf {
    log_directory().join("RestorePointManager.log")
}

fn open() -> std::io::Result<File> {
    let path = path();
    let append = || OpenOptions::new().append(true).create(true).open(&path);
    let mut file = match append() {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(log_directory())?;
            append()?
        }
        other => other?,
    };
    let size = file.metadata()?.len();
    if size > LARGEST_SIZE {
        drop(file);
        let _ = fs::rename(&path, path.with_extension("log.1"));
        file = append()?;
        if file.metadata()?.len() > 0 {
            return Ok(file);
        }
    } else if size > 0 {
        return Ok(file);
    }
    // Without the mark, Windows PowerShell and CMTrace would not read accents correctly.
    file.write_all(BYTE_ORDER_MARK.as_bytes())?;
    Ok(file)
}
