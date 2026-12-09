//! Hosts the `tabstage-tui` sidecar in a PTY and bridges it to the terminal
//! page (xterm.js): output goes out as `pty_output` events, keys and resizes
//! come in as commands. When the child exits the app quits.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use tauri::{AppHandle, Emitter, Manager, State};

/// Event carrying a chunk of terminal output (a UTF-8 string).
const OUTPUT_EVENT: &str = "pty_output";
/// Event sent once the child has exited, just before the app quits.
const EXIT_EVENT: &str = "pty_exit";

/// Output is held back this long to merge bursts into one event.
const BATCH_WINDOW: Duration = Duration::from_millis(4);
/// A batch is flushed as soon as it reaches this size.
const BATCH_LIMIT: usize = 64 * 1024;

const SIDECAR: &str = "tabstage-tui";

struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
}

#[derive(Default)]
struct Inner {
    generation: u64,
    session: Option<Session>,
}

/// The running terminal session, if any.
#[derive(Default)]
pub(crate) struct PtyState(Mutex<Inner>);

impl PtyState {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        // The data is plain handles; a poisoned lock is still usable.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Kills the child, if running. Safe to call more than once.
    pub(crate) fn kill(&self) {
        if let Some(mut session) = self.lock().session.take()
            && let Err(error) = session.killer.kill()
        {
            tracing::debug!(%error, "the terminal child was already gone");
        }
    }
}

/// Turns raw bytes into valid UTF-8 strings even when a character is split
/// across two reads.
#[derive(Default)]
pub(crate) struct Utf8Chunker {
    pending: Vec<u8>,
}

impl Utf8Chunker {
    /// Appends `bytes` and returns everything that is complete so far. A
    /// truncated character at the end is held for the next call; bytes that
    /// can never be valid become U+FFFD.
    pub(crate) fn push(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let mut out = String::with_capacity(self.pending.len());
        let mut rest = self.pending.as_slice();
        loop {
            match std::str::from_utf8(rest) {
                Ok(valid) => {
                    out.push_str(valid);
                    rest = &[];
                    break;
                }
                Err(error) => {
                    let (valid, after) = rest.split_at(error.valid_up_to());
                    out.push_str(&String::from_utf8_lossy(valid));
                    match error.error_len() {
                        Some(len) => {
                            out.push('\u{FFFD}');
                            rest = &after[len..];
                        }
                        None => {
                            rest = after;
                            break;
                        }
                    }
                }
            }
        }
        self.pending = rest.to_vec();
        out
    }

    /// Flushes a character left truncated when the stream ended.
    pub(crate) fn finish(&mut self) -> String {
        if self.pending.is_empty() {
            String::new()
        } else {
            self.pending.clear();
            "\u{FFFD}".to_owned()
        }
    }
}

/// Finds the sidecar: Tauri places it next to the main executable; in dev the
/// plain cargo build of the TUI sits in the same target directory or in its
/// `debug` sibling. `usable` says whether a path is a real file.
pub(crate) fn resolve_sidecar(
    exe_dir: &Path,
    override_path: Option<PathBuf>,
    usable: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    override_path
        .into_iter()
        .chain([
            exe_dir.join(SIDECAR),
            exe_dir.join("..").join("debug").join(SIDECAR),
        ])
        .find(|path| usable(path))
}

fn locate_sidecar() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot locate the app: {e}"))?;
    let exe_dir = exe.parent().ok_or("the app has no directory")?;
    let override_path = std::env::var_os("TABSTAGE_TUI_BIN").map(PathBuf::from);
    resolve_sidecar(exe_dir, override_path, |path| {
        // An empty file is the build placeholder, not a binary.
        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
    })
    .ok_or_else(|| format!("{SIDECAR} was not found next to {}", exe_dir.display()))
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows: rows.max(1),
        cols: cols.max(1),
        pixel_width: 0,
        pixel_height: 0,
    }
}

fn spawn(app: &AppHandle, state: &PtyState, cols: u16, rows: u16) -> Result<(), String> {
    let path = locate_sidecar()?;
    let pair = native_pty_system()
        .openpty(size(cols, rows))
        .map_err(|e| format!("cannot open a terminal: {e}"))?;

    let mut command = CommandBuilder::new(path);
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    let has_utf8 = std::env::var("LANG").is_ok_and(|l| l.to_ascii_uppercase().contains("UTF-8"));
    if !has_utf8 {
        command.env("LANG", "en_US.UTF-8");
    }

    let mut child = pair
        .slave
        .spawn_command(command)
        .map_err(|e| format!("cannot start {SIDECAR}: {e}"))?;
    drop(pair.slave);
    let mut reader = pair
        .master
        .try_clone_reader()
        .map_err(|e| format!("cannot read the terminal: {e}"))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|e| format!("cannot write to the terminal: {e}"))?;

    let generation = {
        let mut inner = state.lock();
        if let Some(mut old) = inner.session.take() {
            // Starting again (a reloaded page) replaces the old session.
            let _ = old.killer.kill();
        }
        inner.generation += 1;
        inner.session = Some(Session {
            master: pair.master,
            writer,
            killer: child.clone_killer(),
        });
        inner.generation
    };

    let (sender, receiver) = mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut buffer = [0u8; 16 * 1024];
        while let Ok(read) = reader.read(&mut buffer) {
            if read == 0 || sender.send(buffer[..read].to_vec()).is_err() {
                break;
            }
        }
    });

    let app = app.clone();
    std::thread::spawn(move || {
        let mut chunker = Utf8Chunker::default();
        let emit = |text: String| {
            if !text.is_empty()
                && let Err(error) = app.emit(OUTPUT_EVENT, text)
            {
                tracing::warn!(%error, "could not send terminal output");
            }
        };
        'outer: while let Ok(first) = receiver.recv() {
            let mut batch = first;
            while batch.len() < BATCH_LIMIT {
                match receiver.recv_timeout(BATCH_WINDOW) {
                    Ok(more) => batch.extend(more),
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => {
                        emit(chunker.push(&batch));
                        break 'outer;
                    }
                }
            }
            emit(chunker.push(&batch));
        }
        emit(chunker.finish());
        match child.wait() {
            Ok(status) => tracing::info!(?status, "{SIDECAR} exited"),
            Err(error) => tracing::warn!(%error, "could not wait for {SIDECAR}"),
        }
        let current = app.state::<PtyState>().lock().generation == generation;
        if current {
            let _ = app.emit(EXIT_EVENT, ());
            app.exit(0);
        }
    });
    Ok(())
}

/// Starts (or restarts) the TUI with the given terminal size.
#[tauri::command]
pub(crate) fn pty_start(
    app: AppHandle,
    state: State<'_, PtyState>,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    spawn(&app, &state, cols, rows)
}

/// Sends keyboard input to the TUI.
#[tauri::command]
pub(crate) fn pty_write(state: State<'_, PtyState>, data: String) -> Result<(), String> {
    write(&state, data.as_bytes())
}

/// Tells the TUI the terminal changed size.
#[tauri::command]
pub(crate) fn pty_resize(state: State<'_, PtyState>, cols: u16, rows: u16) -> Result<(), String> {
    let inner = state.lock();
    let session = inner
        .session
        .as_ref()
        .ok_or("the terminal is not running")?;
    session
        .master
        .resize(size(cols, rows))
        .map_err(|e| format!("cannot resize the terminal: {e}"))
}

/// Writes raw bytes to the TUI, for menu items that map to a key.
pub(crate) fn write(state: &PtyState, bytes: &[u8]) -> Result<(), String> {
    let mut inner = state.lock();
    let session = inner
        .session
        .as_mut()
        .ok_or("the terminal is not running")?;
    session
        .writer
        .write_all(bytes)
        .and_then(|()| session.writer.flush())
        .map_err(|e| format!("cannot write to the terminal: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunker_passes_plain_text() {
        let mut chunker = Utf8Chunker::default();
        assert_eq!(chunker.push(b"hello"), "hello");
        assert_eq!(chunker.finish(), "");
    }

    #[test]
    fn chunker_joins_a_character_split_across_reads() {
        let bytes = "a—b🙂".as_bytes();
        for split in 0..=bytes.len() {
            let mut chunker = Utf8Chunker::default();
            let joined = chunker.push(&bytes[..split]) + &chunker.push(&bytes[split..]);
            assert_eq!(joined, "a—b🙂", "split at {split}");
        }
    }

    #[test]
    fn chunker_holds_a_truncated_tail() {
        let mut chunker = Utf8Chunker::default();
        assert_eq!(chunker.push(&"🙂".as_bytes()[..2]), "");
        assert_eq!(chunker.push(&"🙂".as_bytes()[2..]), "🙂");
    }

    #[test]
    fn chunker_replaces_invalid_bytes() {
        let mut chunker = Utf8Chunker::default();
        assert_eq!(chunker.push(b"a\xFFb"), "a\u{FFFD}b");
    }

    #[test]
    fn chunker_flushes_a_dangling_character_on_finish() {
        let mut chunker = Utf8Chunker::default();
        assert_eq!(chunker.push(&"—".as_bytes()[..1]), "");
        assert_eq!(chunker.finish(), "\u{FFFD}");
    }

    #[test]
    fn sidecar_is_found_next_to_the_executable() {
        let dir = Path::new("/app/bin");
        let found = resolve_sidecar(dir, None, |p| p == dir.join(SIDECAR));
        assert_eq!(found, Some(dir.join(SIDECAR)));
    }

    #[test]
    fn sidecar_falls_back_to_the_debug_build() {
        let dir = Path::new("/repo/target/release");
        let debug = dir.join("..").join("debug").join(SIDECAR);
        let found = resolve_sidecar(dir, None, |p| p == debug);
        assert_eq!(found, Some(debug));
    }

    #[test]
    fn sidecar_override_wins_and_missing_is_none() {
        let dir = Path::new("/app");
        let custom = PathBuf::from("/custom/tui");
        assert_eq!(
            resolve_sidecar(dir, Some(custom.clone()), |_| true),
            Some(custom)
        );
        assert_eq!(resolve_sidecar(dir, None, |_| false), None);
    }
}
