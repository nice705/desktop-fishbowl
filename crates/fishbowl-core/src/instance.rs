//! One process holds the lock. A second launch finds it taken and exits
//! before it can open another overlay.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

pub fn instance_lock_path(app_data: &Path) -> PathBuf {
    app_data.join("instance.lock")
}

pub struct InstanceLock {
    // Held open so the OS keeps the exclusive lock until this value is dropped.
    _file: File,
}

pub fn try_lock(path: &Path) -> io::Result<Option<InstanceLock>> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    if lock_exclusive(&file)? {
        Ok(Some(InstanceLock { _file: file }))
    } else {
        Ok(None)
    }
}

#[cfg(unix)]
fn lock_exclusive(file: &File) -> io::Result<bool> {
    use std::os::unix::io::AsRawFd;

    const LOCK_EX: i32 = 2;
    const LOCK_NB: i32 = 4;

    extern "C" {
        fn flock(fd: i32, operation: i32) -> i32;
    }

    let rc = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) };
    if rc == 0 {
        return Ok(true);
    }
    let err = io::Error::last_os_error();
    if err.kind() == io::ErrorKind::WouldBlock || err.raw_os_error() == Some(11) {
        Ok(false)
    } else {
        Err(err)
    }
}

#[cfg(windows)]
fn lock_exclusive(file: &File) -> io::Result<bool> {
    use std::os::windows::io::AsRawHandle;

    const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
    const ERROR_LOCK_VIOLATION: i32 = 33;

    #[repr(C)]
    struct Overlapped {
        internal: usize,
        internal_high: usize,
        offset: u32,
        offset_high: u32,
        event: isize,
    }

    extern "system" {
        fn LockFileEx(
            file: isize,
            flags: u32,
            reserved: u32,
            bytes_low: u32,
            bytes_high: u32,
            overlapped: *mut Overlapped,
        ) -> i32;
    }

    let mut overlapped = Overlapped {
        internal: 0,
        internal_high: 0,
        offset: 0,
        offset_high: 0,
        event: 0,
    };
    let ok = unsafe {
        LockFileEx(
            file.as_raw_handle() as isize,
            LOCKFILE_FAIL_IMMEDIATELY | LOCKFILE_EXCLUSIVE_LOCK,
            0,
            1,
            0,
            &mut overlapped,
        )
    };
    if ok != 0 {
        return Ok(true);
    }
    let err = io::Error::last_os_error();
    if err.raw_os_error() == Some(ERROR_LOCK_VIOLATION) {
        Ok(false)
    } else {
        Err(err)
    }
}

#[cfg(not(any(unix, windows)))]
fn lock_exclusive(_file: &File) -> io::Result<bool> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "single instance is implemented for Windows and Unix",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::sprite_path;
    use std::process::Command;

    #[test]
    fn lock_path_is_beside_the_sprite_inside_app_data() {
        let app = Path::new("app-data");
        let lock = instance_lock_path(app);
        assert!(lock.starts_with(app));
        assert_eq!(lock.strip_prefix(app).unwrap(), Path::new("instance.lock"));
        assert!(sprite_path(app).starts_with(app));
        assert_ne!(lock, sprite_path(app));
    }

    #[test]
    fn probe_lock_taken() {
        let Ok(path) = std::env::var("DESKTOP_FISHBOWL_LOCK_PROBE") else {
            return;
        };
        match try_lock(Path::new(&path)) {
            Ok(Some(_held)) => std::process::exit(0),
            Ok(None) => std::process::exit(2),
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(3);
            }
        }
    }

    #[test]
    fn second_process_does_not_acquire_instance_lock() {
        let dir = crate::test_support::scratch("lock");
        let path = dir.join("instance.lock");
        let _held = try_lock(&path).unwrap().expect("first lock");

        let status = Command::new(std::env::current_exe().unwrap())
            .arg("probe_lock_taken")
            .env("DESKTOP_FISHBOWL_LOCK_PROBE", &path)
            .status()
            .expect("spawn lock probe");
        assert_eq!(
            status.code(),
            Some(2),
            "second process should find the lock taken"
        );
    }
}
