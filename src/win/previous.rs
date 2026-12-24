//! Removal of version 1.0, which was a PowerShell script in `%ProgramData%\Jornada365\RestorePointManager` with its own
//! scheduled task.
//!
//! Standard users can create folders in ProgramData, so nothing here may trust that path: a link planted there would
//! otherwise make SYSTEM delete files somewhere else.

use super::{io_failure, registry, system_drive, task, windows_directory};
use crate::engine::Failure;
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

fn program_data() -> PathBuf {
    let path = registry::text(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList", "ProgramData")
        .unwrap_or_else(|| r"%SystemDrive%\ProgramData".to_owned());
    PathBuf::from(path.replace("%SystemDrive%", &system_drive()))
}

/// Quick check, done in every run: version 1 comes back if its Remediation is still assigned.
pub fn is_present() -> bool {
    let exists = |path: &Path| fs::symlink_metadata(path).is_ok();
    exists(&program_data().join(r"Jornada365\RestorePointManager"))
        || exists(&windows_directory().join(r"System32\Tasks\Jornada365").join(task::VERSION_1_NAME))
}

/// Removes the task first, so version 1 is not running when its files go. Says what was removed.
pub fn remove() -> Result<Option<String>, Failure> {
    let mut removed = Vec::new();
    if task::delete(task::VERSION_1_NAME)? {
        removed.push("scheduled task");
    }
    if remove_folder(&program_data().join("Jornada365"), "RestorePointManager")? {
        removed.push("files in ProgramData");
    }
    Ok(if removed.is_empty() { None } else { Some(removed.join(" and ")) })
}

/// Deletes `parent\name` without ever following a link, then `parent` if it is empty.
fn remove_folder(parent: &Path, name: &str) -> Result<bool, Failure> {
    // While this handle is open the parent cannot be renamed or replaced.
    let held = OpenOptions::new()
        .access_mode(FILE_LIST_DIRECTORY.0 | FILE_READ_ATTRIBUTES.0)
        .share_mode(FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0 | FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(parent);
    let held = match held {
        Ok(held) => held,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(io_failure("Opening the folder of version 1", &error)),
    };
    let attributes =
        held.metadata().map_err(|error| io_failure("Reading the folder of version 1", &error))?.file_attributes();
    if attributes & FILE_ATTRIBUTE_DIRECTORY.0 == 0 {
        return Ok(false);
    }
    // Version 1 never created links. Whatever they point to is not ours, and remove_dir only deletes the link.
    let is_link = |attributes: u32| attributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0;
    let folder = parent.join(name);
    let removed = if is_link(attributes) {
        false
    } else if fs::symlink_metadata(&folder).is_ok_and(|found| is_link(found.file_attributes())) {
        fs::remove_dir(&folder).map_err(|error| io_failure("Deleting a link in the folder of version 1", &error))?;
        false
    } else {
        // remove_dir_all opens every level without following links, including the first one.
        match fs::remove_dir_all(&folder) {
            Ok(()) => true,
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(error) => return Err(io_failure("Deleting the files of version 1", &error)),
        }
    };
    drop(held);
    // Fails when other Jornada 365 products use the folder.
    let _ = fs::remove_dir(parent);
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("rpm-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn link(from: &Path, to: &Path) {
        let done = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(from).arg(to).output().unwrap();
        assert!(done.status.success(), "{done:?}");
    }

    #[test]
    fn removes_the_files_and_the_empty_parent() {
        let root = scratch("plain");
        let parent = root.join("Jornada365");
        fs::create_dir_all(parent.join(r"RestorePointManager\Logs")).unwrap();
        fs::write(parent.join(r"RestorePointManager\Logs\RestorePointManager.log"), "x").unwrap();
        assert!(remove_folder(&parent, "RestorePointManager").unwrap());
        assert!(!parent.exists());
        assert!(!remove_folder(&parent, "RestorePointManager").unwrap());

        // Another product in the same folder stays.
        fs::create_dir_all(parent.join("RestorePointManager")).unwrap();
        fs::write(parent.join("other.txt"), "x").unwrap();
        assert!(remove_folder(&parent, "RestorePointManager").unwrap());
        assert!(parent.join("other.txt").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn never_follows_links() {
        let root = scratch("links");
        let target = root.join("target");
        let precious = target.join(r"RestorePointManager\precious.txt");
        fs::create_dir_all(target.join("RestorePointManager")).unwrap();
        fs::write(&precious, "x").unwrap();

        // The parent is a link.
        let parent = root.join("Jornada365");
        link(&parent, &target);
        assert!(!remove_folder(&parent, "RestorePointManager").unwrap());
        assert!(precious.exists() && fs::symlink_metadata(&parent).is_err());

        // The folder itself is a link.
        fs::create_dir_all(&parent).unwrap();
        link(&parent.join("RestorePointManager"), &target);
        assert!(!remove_folder(&parent, "RestorePointManager").unwrap());
        assert!(precious.exists() && !parent.exists());

        // There is a link inside the folder.
        fs::create_dir_all(parent.join("RestorePointManager")).unwrap();
        link(&parent.join(r"RestorePointManager\Logs"), &target);
        assert!(remove_folder(&parent, "RestorePointManager").unwrap());
        assert!(precious.exists() && !parent.exists());
        fs::remove_dir_all(root).unwrap();
    }
}
