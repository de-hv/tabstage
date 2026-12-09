//! One `tabstage-tui` at a time per data folder, so two of them never write
//! the same `workspace.json`.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Result, bail};

/// File name, next to `workspace.json`.
const FILE_NAME: &str = "tabstage-tui.lock";

/// Holds the lockfile; dropping it removes the file.
#[derive(Debug)]
pub struct Lock {
    path: PathBuf,
}

/// Whether a process with this id is running. `ps -p` also sees processes
/// of other users, which `kill -0` would report as gone.
fn process_alive(pid: u32) -> bool {
    Command::new("ps")
        .args(["-p", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

impl Lock {
    /// Takes the lock in `folder`. A lock whose process is gone is taken
    /// over; one held by a live process is an error.
    pub fn acquire(folder: &Path) -> Result<Self> {
        Self::acquire_with(folder, std::process::id(), process_alive)
    }

    fn acquire_with(folder: &Path, own: u32, alive: impl Fn(u32) -> bool) -> Result<Self> {
        fs::create_dir_all(folder)?;
        let path = folder.join(FILE_NAME);
        for _ in 0..2 {
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    write!(file, "{own}")?;
                    return Ok(Self { path });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    let holder = fs::read_to_string(&path)
                        .ok()
                        .and_then(|text| text.trim().parse::<u32>().ok());
                    if let Some(pid) = holder.filter(|pid| *pid != own && alive(*pid)) {
                        bail!(
                            "another tabstage-tui (process {pid}) is already using {}. \
                             Close it first; if it is not running, delete {}",
                            folder.display(),
                            path.display()
                        );
                    }
                    match fs::remove_file(&path) {
                        Ok(()) => {}
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                        Err(error) => return Err(error.into()),
                    }
                }
                Err(error) => return Err(error.into()),
            }
        }
        bail!("could not take {}", path.display())
    }

    #[cfg(test)]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_names_the_process_and_goes_away_with_it() {
        let dir = tempfile::tempdir().expect("dir");
        let lock = Lock::acquire_with(dir.path(), 4242, |_| false).expect("lock");
        let path = lock.path().to_path_buf();
        assert_eq!(fs::read_to_string(&path).expect("read"), "4242");
        drop(lock);
        assert!(!path.exists());
    }

    #[test]
    fn a_live_holder_refuses_a_second_instance_and_keeps_its_lock() {
        let dir = tempfile::tempdir().expect("dir");
        let first = Lock::acquire_with(dir.path(), 1, |_| true).expect("first");
        let error = Lock::acquire_with(dir.path(), 2, |pid| pid == 1).expect_err("second");
        assert!(error.to_string().contains("process 1"), "{error}");
        assert!(first.path().exists());
    }

    #[test]
    fn a_lock_of_a_dead_process_is_taken_over() {
        let dir = tempfile::tempdir().expect("dir");
        let stale = Lock::acquire_with(dir.path(), 1, |_| false).expect("stale");
        std::mem::forget(stale);
        let lock = Lock::acquire_with(dir.path(), 2, |_| false).expect("takeover");
        assert_eq!(fs::read_to_string(lock.path()).expect("read"), "2");
    }

    #[test]
    fn a_garbled_lock_is_stale() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(dir.path().join(FILE_NAME), "not a pid").expect("write");
        assert!(Lock::acquire_with(dir.path(), 2, |_| true).is_ok());
    }

    #[test]
    fn this_process_is_alive_and_an_absurd_pid_is_not() {
        assert!(process_alive(std::process::id()));
        assert!(!process_alive(u32::MAX - 1));
    }
}
