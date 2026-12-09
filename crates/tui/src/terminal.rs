//! Terminal setup and teardown, also on panic.

use std::fs;
use std::io::{self, Stdout, stdout};
use std::panic;
use std::path::PathBuf;
use std::process;
use std::thread;

use crossterm::event::{
    DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

pub type Tui = Terminal<CrosstermBackend<Stdout>>;

/// Enters raw mode and the alternate screen, and restores both if the
/// program panics so the panic message stays readable.
pub fn enter() -> io::Result<Tui> {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = leave();
        previous(info);
    }));
    enable_raw_mode()?;
    execute!(
        stdout(),
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableBracketedPaste
    )?;
    Terminal::new(CrosstermBackend::new(stdout()))
}

/// Gives the terminal back as it was.
pub fn leave() -> io::Result<()> {
    execute!(
        stdout(),
        DisableBracketedPaste,
        DisableMouseCapture,
        LeaveAlternateScreen
    )?;
    disable_raw_mode()
}

/// On SIGHUP, SIGTERM or SIGINT (the terminal or the desktop window went away,
/// or the process was stopped) gives the terminal back, removes `lock` and
/// exits, so no stale lockfile is left behind.
pub fn exit_cleanly_on_signals(lock: PathBuf) -> io::Result<()> {
    let mut signals = Signals::new([SIGHUP, SIGTERM, SIGINT])?;
    thread::spawn(move || {
        if let Some(signal) = signals.forever().next() {
            let _ = leave();
            let _ = fs::remove_file(&lock);
            process::exit(128 + signal);
        }
    });
    Ok(())
}
