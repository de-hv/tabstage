//! Tabstage as a terminal UI. It opens the same `workspace.json` as the
//! desktop app.

mod app;
mod clipboard;
mod editor;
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

use anyhow::{Context, Result, bail};
use crossterm::event::{self, Event};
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
  --data <dir>     Folder to keep workspace.json and config.json in
  --theme <name>   phosphor (default), tokyo or paper
  -h, --help       Show this help
  -V, --version    Show the version
";

struct Options {
    data_dir: Option<PathBuf>,
    /// Theme asked for on the command line; it is remembered for next time.
    theme: Option<String>,
}

/// `None` when the arguments asked for help or the version and it was printed.
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Option<Options>> {
    let mut options = Options {
        data_dir: None,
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
                let dir = args.next().context("--data needs a folder")?;
                options.data_dir = Some(PathBuf::from(dir));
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

fn resolve_paths(data_dir: Option<PathBuf>) -> Result<Paths> {
    let (data_folder, config_path) = match data_dir {
        Some(dir) => {
            let config = dir.join("config.json");
            (dir, config)
        }
        None => (
            dirs::data_dir()
                .context("no data folder on this system")?
                .join(APP_IDENTIFIER),
            dirs::config_dir()
                .context("no config folder on this system")?
                .join(APP_IDENTIFIER)
                .join("config.json"),
        ),
    };
    let config = load_config(&config_path);
    Ok(Paths {
        data_path: resolve_data_path(&config, &data_folder),
        config_path,
    })
}

fn run(terminal: &mut Tui, app: &mut App, service: &mut AppService<RealSystem>) -> Result<()> {
    loop {
        let size = terminal.size()?;
        app.set_size(size.width, size.height);
        terminal.draw(|frame| ui::render(frame, app))?;
        match event::read()? {
            Event::Key(key) if app.handle_key(key, service) == Flow::Quit => return Ok(()),
            Event::Paste(text) => app.handle_paste(&text),
            Event::Mouse(mouse) => app.handle_mouse(mouse, service),
            // The next iteration redraws for the new size.
            _ => {}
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
    } = resolve_paths(options.data_dir)?;
    let _lock = Lock::acquire(data_path.parent().unwrap_or(Path::new(".")))?;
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
    let mut terminal = terminal::enter()?;
    let result = run(&mut terminal, &mut app, &mut service);
    terminal::leave()?;
    result
}

#[cfg(test)]
mod tests;
