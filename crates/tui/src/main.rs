//! Tabstage as a terminal UI. It opens the same `workspace.json` as the
//! desktop app.

mod app;
mod clipboard;
mod editor;
mod form;
mod keymap;
mod layout;
mod lock;
mod markdown;
mod palette;
mod popup;
mod prefs;
mod reveal;
mod settings;
mod terminal;
mod theme;
mod tree;
mod ui;

use std::env;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use crossterm::event::{self, Event, KeyEventKind, MouseEventKind};
use tabstage_app::AppService;
use tabstage_app::config::{load_config, resolve_data_path};
use tabstage_browsers::Platform;
use tabstage_browsers::system::System as RealSystem;
use tabstage_store::FileStore;

use crate::app::{App, Flow};
use crate::lock::Lock;
use crate::prefs::Store;
use crate::terminal::Tui;
use crate::theme::Theme;

/// Same bundle identifier as the Tauri shell, so both find the same folders.
const APP_IDENTIFIER: &str = "io.github.de-hv.tabstage";

const HELP: &str = "\
tabstage-tui: Tabstage in the terminal

Usage: tabstage-tui [options]

Options:
  --data <path>    Folder to keep workspace.json and config.json in, or a
                   .json data file to use directly (config.json goes in its folder)
  --theme <name>   phosphor (default), tokyo or paper
  -h, --help       Show this help
  -V, --version    Show the version
";

struct Options {
    /// A folder, or a `.json` file.
    data: Option<PathBuf>,
    /// Theme asked for on the command line; it is remembered for next time.
    theme: Option<String>,
}

/// `None` when the arguments asked for help or the version and it was printed.
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Option<Options>> {
    let mut options = Options {
        data: None,
        theme: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("tabstage-tui {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--data" => {
                let path = args.next().context("--data needs a folder or a file")?;
                options.data = Some(PathBuf::from(path));
            }
            "--theme" => {
                let name = args.next().context("--theme needs a name")?;
                Theme::by_name(&name).with_context(|| {
                    format!("unknown theme {name:?}, use phosphor, tokyo or paper")
                })?;
                options.theme = Some(name);
            }
            other => bail!("unknown option {other:?}, try --help"),
        }
    }
    Ok(Some(options))
}

/// Where the data file and the config file are.
struct Paths {
    data_path: PathBuf,
    config_path: PathBuf,
}

/// Whether `--data` names a data file rather than a folder.
fn is_data_file(path: &Path) -> bool {
    path.is_file()
        || (!path.is_dir()
            && path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("json")))
}

/// The folder a path is in; the current one for a bare file name.
fn folder_of(file: &Path) -> PathBuf {
    match file.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

fn resolve_paths(data: Option<PathBuf>) -> Result<Paths> {
    match data {
        // A file is used as it is, whatever the config remembers, and the
        // other files of the app live beside it.
        Some(file) if is_data_file(&file) => {
            let config_path = folder_of(&file).join("config.json");
            Ok(Paths {
                data_path: file,
                config_path,
            })
        }
        Some(dir) => {
            let config_path = dir.join("config.json");
            let config = load_config(&config_path);
            Ok(Paths {
                data_path: resolve_data_path(&config, &dir),
                config_path,
            })
        }
        None => {
            let data_folder = dirs::data_dir()
                .context("no data folder on this system")?
                .join(APP_IDENTIFIER);
            let config_path = dirs::config_dir()
                .context("no config folder on this system")?
                .join(APP_IDENTIFIER)
                .join("config.json");
            let config = load_config(&config_path);
            Ok(Paths {
                data_path: resolve_data_path(&config, &data_folder),
                config_path,
            })
        }
    }
}

/// How long a notice stays in the footer when no key clears it first.
const NOTICE_TTL: Duration = Duration::from_secs(4);

/// Draws only after something that can change the screen, and wakes up on
/// its own just to drop an old notice.
fn run(terminal: &mut Tui, app: &mut App, service: &mut AppService<RealSystem>) -> Result<()> {
    let mut dirty = true;
    let mut notice: Option<(String, Instant)> = None;
    loop {
        if dirty {
            let size = terminal.size()?;
            app.set_size(size.width, size.height);
            terminal.draw(|frame| ui::render(frame, app))?;
            dirty = false;
        }
        if let Some((_, since)) = &notice
            && !event::poll(NOTICE_TTL.saturating_sub(since.elapsed()))?
        {
            app.notice = None;
            notice = None;
            dirty = true;
            continue;
        }
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Release => {}
            Event::Key(key) => {
                if app.handle_key(key, service) == Flow::Quit {
                    return Ok(());
                }
                dirty = true;
            }
            Event::Paste(text) => {
                app.handle_paste(&text);
                dirty = true;
            }
            Event::Mouse(mouse) if matches!(mouse.kind, MouseEventKind::Moved) => {}
            Event::Mouse(mouse) => {
                app.handle_mouse(mouse, service);
                dirty = true;
            }
            Event::Resize(..) => dirty = true,
            Event::FocusGained | Event::FocusLost => {}
        }
        match (&app.notice, &notice) {
            (Some(text), Some((shown, _))) if text == shown => {}
            (Some(text), _) => notice = Some((text.clone(), Instant::now())),
            (None, _) => notice = None,
        }
    }
}

fn main() -> Result<()> {
    let Some(options) = parse_args(env::args().skip(1))? else {
        return Ok(());
    };
    let Paths {
        data_path,
        config_path,
    } = resolve_paths(options.data)?;
    let lock = Lock::acquire(&folder_of(&data_path))?;
    terminal::exit_cleanly_on_signals(lock.path().to_path_buf())
        .context("could not watch for signals")?;
    let mut service = AppService::start(
        RealSystem,
        FileStore::new(data_path),
        config_path.clone(),
        Platform::current(),
    )
    .context("could not open the workspace")?;
    let mut prefs = Store::load(prefs::path_beside(&config_path));
    if options.theme.is_some() {
        prefs.prefs.theme = options.theme;
        prefs.save();
    }
    let theme = prefs
        .prefs
        .theme
        .as_deref()
        .and_then(Theme::by_name)
        .unwrap_or_default();
    let mut app = App::new(service.snapshot(), theme, prefs);
    if app.snapshot.legacy_backup.is_some() {
        app.notice = Some(
            "Groups from the previous version are saved aside · , → Import to bring them"
                .to_owned(),
        );
    }
    let mut terminal = terminal::enter()?;
    let result = run(&mut terminal, &mut app, &mut service);
    terminal::leave()?;
    result
}

#[cfg(test)]
mod tests;
