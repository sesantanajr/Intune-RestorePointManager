//! Only one instance creates restore points at a time.
//!
//! The lock is a file that no one else can open while it is held, in a folder where only administrators can write.
//! Version 1 used a named mutex, which any program of any user could create first to stop the engine.

use super::{io_failure, log_directory};
use crate::engine::Failure;
use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, GENERIC_WRITE};
use windows::Win32::Storage::FileSystem::{DELETE, FILE_FLAG_DELETE_ON_CLOSE};

/// Released (and the file deleted) when dropped, or by Windows if the process dies.
pub struct Lock(#[expect(dead_code, reason = "held, not used")] File);

/// Waits up to `patience` for the lock. `None` means that another instance has it.
pub fn acquire(patience: Duration) -> Result<Option<Lock>, Failure> {
    let limit = Instant::now() + patience;
    let path = log_directory().join("engine.lock");
    fs::create_dir_all(log_directory()).map_err(|error| io_failure("Creating the log folder", &error))?;
    loop {
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .access_mode(GENERIC_WRITE.0 | DELETE.0)
            .share_mode(0)
            .custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0)
            .open(&path);
        let error = match file {
            Ok(file) => return Ok(Some(Lock(file))),
            Err(error) => error,
        };
        // Access denied is what Windows answers while the file of the previous owner is being deleted.
        let code = error.raw_os_error().unwrap_or(0) as u32;
        if code != ERROR_SHARING_VIOLATION.0 && code != ERROR_ACCESS_DENIED.0 {
            return Err(io_failure("Creating the lock file", &error));
        }
        if Instant::now() >= limit {
            return if code == ERROR_SHARING_VIOLATION.0 {
                Ok(None)
            } else {
                Err(io_failure("Creating the lock file", &error))
            };
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}
