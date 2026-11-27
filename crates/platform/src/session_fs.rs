// Mosh: the mobile shell
// Copyright 2012 Keith Winstein
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.
//
// In addition, as a special exception, the copyright holders give
// permission to link the code of portions of this program with the
// OpenSSL library under certain conditions as described in each
// individual source file, and distribute linked combinations including
// the two.
//
// You must obey the GNU General Public License in all respects for all
// of the code used other than OpenSSL. If you modify file(s) with this
// exception, you may extend this exception to your version of the
// file(s), but you are not obligated to do so. If you do not wish to do
// so, delete this exception statement from your version. If you delete
// this exception statement from all source files in the program, then
// also delete it here.
//
// Ported from: (new; no upstream equivalent)

//! Platform helpers for persisted client session files: locating the user's
//! state directory and writing private (`0600` on Unix) files atomically.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Directory where persisted mosh client sessions are stored.
///
/// Honors `MOSH_SESSION_DIR` when set and non-empty; otherwise uses
/// `$XDG_STATE_HOME/mosh-rs/sessions` (or `$HOME/.local/state/mosh-rs/sessions`)
/// on Unix and `%LOCALAPPDATA%\mosh-rs\sessions` on Windows.
pub fn session_dir() -> io::Result<PathBuf> {
    if let Some(dir) = std::env::var_os("MOSH_SESSION_DIR") {
        if !dir.is_empty() {
            return Ok(PathBuf::from(dir));
        }
    }
    #[cfg(unix)]
    {
        if let Some(state_home) = std::env::var_os("XDG_STATE_HOME") {
            if !state_home.is_empty() {
                return Ok(PathBuf::from(state_home).join("mosh-rs").join("sessions"));
            }
        }
        if let Some(home) = std::env::var_os("HOME") {
            if !home.is_empty() {
                return Ok(PathBuf::from(home)
                    .join(".local")
                    .join("state")
                    .join("mosh-rs")
                    .join("sessions"));
            }
        }
        // SAFETY: getuid(2) is always safe and cannot fail.
        let uid = unsafe { libc::getuid() };
        Ok(std::env::temp_dir().join(format!("mosh-rs-sessions-{uid}")))
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            if !local.is_empty() {
                return Ok(PathBuf::from(local).join("mosh-rs").join("sessions"));
            }
        }
        if let Some(roaming) = std::env::var_os("APPDATA") {
            if !roaming.is_empty() {
                return Ok(PathBuf::from(roaming).join("mosh-rs").join("sessions"));
            }
        }
        Ok(std::env::temp_dir().join("mosh-rs-sessions"))
    }
}

/// Ensures `dir` exists, using mode `0700` on Unix because session files
/// contain the 128-bit `MOSH_KEY` secret.
pub fn ensure_private_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        if !dir.exists() {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)?;
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(dir)
    }
}

/// Atomically writes `data` to `path` with owner-only (`0600`) permissions on
/// Unix, creating parent directories if needed.
pub fn write_private_file(path: &Path, data: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "session path has no parent"))?;
    ensure_private_dir(parent)?;

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("session");
    let tmp_path = parent.join(format!(".{file_name}.tmp.{}", std::process::id()));

    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }

    let write_res = (|| -> io::Result<()> {
        let mut f = opts.open(&tmp_path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            f.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        f.write_all(data)?;
        f.flush()?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }

    #[cfg(windows)]
    {
        if fs::rename(&tmp_path, path).is_err() {
            let _ = fs::remove_file(path);
            if let Err(e) = fs::rename(&tmp_path, path) {
                let _ = fs::remove_file(&tmp_path);
                return Err(e);
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        if let Err(e) = fs::rename(&tmp_path, path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(e);
        }
        Ok(())
    }
}

/// Exclusive OS-level lock held by a live `mosh-client` while its runtime
/// checkpoint file is on disk. Released automatically by the OS kernel on
/// normal exit, crash, or `SIGKILL`.
pub struct SessionLock {
    _file: File,
}

/// Tries to acquire an exclusive, non-blocking lock on `lock_path`.
/// Returns `Ok(Some(lock))` on success, or `Ok(None)` if another live process
/// currently holds the lock.
pub fn try_acquire_lock(lock_path: &Path) -> io::Result<Option<SessionLock>> {
    let parent = lock_path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "lock path has no parent"))?;
    ensure_private_dir(parent)?;

    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(lock_path)?;
        let _ = file.set_permissions(fs::Permissions::from_mode(0o600));

        // SAFETY: flock(2) on a valid open file descriptor.
        let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if rc == 0 {
            return Ok(Some(SessionLock { _file: file }));
        }
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::WouldBlock {
            return Ok(None);
        }
        Err(err)
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const ERROR_SHARING_VIOLATION: i32 = 32;
        const ERROR_LOCK_VIOLATION: i32 = 33;

        match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(lock_path)
        {
            Ok(file) => Ok(Some(SessionLock { _file: file })),
            Err(e)
                if matches!(
                    e.raw_os_error(),
                    Some(ERROR_SHARING_VIOLATION) | Some(ERROR_LOCK_VIOLATION)
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
}

/// Reports whether `lock_path` is currently locked by a live process.
pub fn is_locked(lock_path: &Path) -> bool {
    if !lock_path.exists() {
        return false;
    }

    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;

        let Ok(file) = OpenOptions::new().read(true).open(lock_path) else {
            return false;
        };
        // SAFETY: non-blocking flock(2) on a valid fd; closing `file` releases it if acquired.
        let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if rc == 0 {
            return false;
        }
        io::Error::last_os_error().kind() == io::ErrorKind::WouldBlock
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const ERROR_SHARING_VIOLATION: i32 = 32;
        const ERROR_LOCK_VIOLATION: i32 = 33;

        match OpenOptions::new().read(true).share_mode(0).open(lock_path) {
            Ok(_) => false,
            Err(e) => matches!(
                e.raw_os_error(),
                Some(ERROR_SHARING_VIOLATION) | Some(ERROR_LOCK_VIOLATION)
            ),
        }
    }
}
