//! Tabstage as a terminal UI. It opens the same `workspace.json` as the
//! desktop app.

mod app;
mod terminal;
mod theme;
mod ui;

use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use crossterm::event::{self, Event};
use tabstage_app::AppService;
use tabstage_app::config::{load_config, resolve_data_path};
use tabstage_browsers::Platform;
use tabstage_browsers::system::System as RealSystem;
use tabstage_store::FileStore;

use crate::app::{App, Flow};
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
    theme: Theme,
}

/// `None` when the arguments asked for help or the version and it was printed.
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Option<Options>> {
    let mut options = Options {
        data_dir: None,
        theme: Theme::default(),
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
                options.theme = Theme::by_name(&name).with_context(|| {
                    format!("unknown theme {name:?}, use phosphor, tokyo or paper")
                })?;
            }
            other => bail!("unknown option {other:?}, try --help"),
        }
    }
    Ok(Some(options))
}

fn start_service(data_dir: Option<PathBuf>) -> Result<AppService<RealSystem>> {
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
    let data_path = resolve_data_path(&config, &data_folder);
    AppService::start(
        RealSystem,
        FileStore::new(data_path),
        config_path,
        Platform::current(),
    )
    .context("could not open the workspace")
}

fn run(terminal: &mut Tui, app: &mut App) -> Result<()> {
    loop {
        terminal.draw(|frame| ui::render(frame, app))?;
        match event::read()? {
            Event::Key(key) if app.handle_key(key) == Flow::Quit => return Ok(()),
            // The next iteration redraws for the new size.
            _ => {}
        }
    }
}

fn main() -> Result<()> {
    let Some(options) = parse_args(env::args().skip(1))? else {
        return Ok(());
    };
    let service = start_service(options.data_dir)?;
    let mut app = App::new(service.snapshot(), options.theme);
    let mut terminal = terminal::enter()?;
    let result = run(&mut terminal, &mut app);
    terminal::leave()?;
    result
}

#[cfg(test)]
mod tests;
