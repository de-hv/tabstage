//! The Settings panel: its state and its keys. The actions are in
//! `app/settings.rs` and the drawing in `ui/settings.rs`.

use std::cell::Cell;
use std::path::PathBuf;

use tabstage_app::Snapshot;
use tabstage_core::{BrowserId, ProfileColor, ProfileId, StatusId, TagId, Ticket, Workspace};

use crate::keymap::{Hint, show_key};
use crate::popup::Popup;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Theme,
    Statuses,
    Tags,
    Profiles,
    Data,
    Import,
}

impl Section {
    pub const ALL: [Self; 6] = [
        Self::Theme,
        Self::Statuses,
        Self::Tags,
        Self::Profiles,
        Self::Data,
        Self::Import,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Theme => "Theme",
            Self::Statuses => "Statuses",
            Self::Tags => "Tags",
            Self::Profiles => "Profiles",
            Self::Data => "Data file",
            Self::Import => "Import",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// Where a key works: the sections pane, or the content of one section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Sections,
    In(Section),
}

/// Something a statuses, tags or profiles row stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Id {
    Status(StatusId),
    Tag(TagId),
    Profile(ProfileId),
}

/// What the open dialog does with the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pending {
    Rename(Id),
    Add(Section),
    /// The list of colors of a row.
    Color(Id),
    CustomColor(Id),
    DeleteStatus(StatusId),
    DeleteTag(TagId),
    /// The profile to delete and the ones that can take its items, in list order.
    DeleteProfile(ProfileId, Vec<ProfileId>),
    /// The profile and the browser of each list item (none: the system one).
    Browser(ProfileId, Vec<Option<BrowserId>>),
    /// The folder to move the data file to.
    MoveFolder,
    /// The data file of a folder that has data already.
    Relocate(PathBuf),
    ImportPath,
    ImportConfirm(PathBuf),
    /// Merge a data file into mine, open it instead, or cancel.
    ImportChoice(Box<DataFileChoice>),
    /// Use this data file from now on.
    OpenConfirm(PathBuf),
}

/// A data file with tickets that was offered for import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataFileChoice {
    pub path: PathBuf,
    pub version: u32,
    pub source: Workspace,
}

/// A popup of the panel and what it is for.
#[derive(Debug)]
pub struct Dialog {
    pub popup: Popup,
    pub pending: Pending,
}

#[derive(Debug)]
pub struct Settings {
    pub section: Section,
    pub in_content: bool,
    /// Selected row of each section, kept when leaving it.
    pub cursor: [usize; 6],
    pub dialog: Option<Dialog>,
    pub help: bool,
    pub help_scroll: Cell<usize>,
    /// Only the dialog is shown, over the main screen: the profiles pane
    /// uses the dialogs of this panel without opening it.
    pub overlay: bool,
    /// First row of the content drawn, kept so the cursor stays in view.
    pub offset: Cell<usize>,
}

impl Settings {
    pub fn new(section: Section, in_content: bool) -> Self {
        Self {
            section,
            in_content,
            cursor: [0; 6],
            dialog: None,
            help: false,
            help_scroll: Cell::new(0),
            overlay: false,
            offset: Cell::new(0),
        }
    }

    pub fn scope(&self) -> Scope {
        if self.in_content {
            Scope::In(self.section)
        } else {
            Scope::Sections
        }
    }

    pub fn at(&self) -> usize {
        self.cursor[self.section.index()]
    }

    pub fn set_at(&mut self, section: Section, index: usize) {
        self.cursor[section.index()] = index;
    }
}

// ---- keys -----------------------------------------------------------------

/// How the footer words a key.
#[derive(Debug, Clone, Copy)]
struct FooterHint {
    keys: Option<&'static str>,
    label: Option<&'static str>,
    scopes: Option<&'static [Scope]>,
}

/// One action of the panel with its keys.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub id: &'static str,
    pub keys: &'static [&'static str],
    pub label: &'static str,
    pub group: &'static str,
    scopes: &'static [Scope],
    footer: bool,
    hint: FooterHint,
}

impl Entry {
    const fn new(
        id: &'static str,
        keys: &'static [&'static str],
        label: &'static str,
        group: &'static str,
        scopes: &'static [Scope],
    ) -> Self {
        Self {
            id,
            keys,
            label,
            group,
            scopes,
            footer: false,
            hint: FooterHint {
                keys: None,
                label: None,
                scopes: None,
            },
        }
    }

    const fn footer(mut self, keys: Option<&'static str>, label: Option<&'static str>) -> Self {
        self.footer = true;
        self.hint.keys = keys;
        self.hint.label = label;
        self
    }

    const fn only_in(mut self, scopes: &'static [Scope]) -> Self {
        self.hint.scopes = Some(scopes);
        self
    }
}

use Scope::{In, Sections};

const SECTIONS: &[Scope] = &[Sections];
const CONTENT: &[Scope] = &[
    In(Section::Theme),
    In(Section::Statuses),
    In(Section::Tags),
    In(Section::Profiles),
    In(Section::Data),
    In(Section::Import),
];
const EVERYWHERE: &[Scope] = &[
    Sections,
    In(Section::Theme),
    In(Section::Statuses),
    In(Section::Tags),
    In(Section::Profiles),
    In(Section::Data),
    In(Section::Import),
];
const EDITABLE: &[Scope] = &[
    In(Section::Statuses),
    In(Section::Tags),
    In(Section::Profiles),
];
const ORDERED: &[Scope] = &[In(Section::Statuses), In(Section::Profiles)];
const THEME: &[Scope] = &[In(Section::Theme)];
const PROFILES: &[Scope] = &[In(Section::Profiles)];
const DATA: &[Scope] = &[In(Section::Data)];
const IMPORT: &[Scope] = &[In(Section::Import)];

/// Keys of the panel; its footer and help come from this list.
pub const KEYMAP: &[Entry] = &[
    Entry::new("down", &["j", "ArrowDown"], "Move down", "Move", EVERYWHERE)
        .footer(Some("j/k"), Some("move")),
    Entry::new("up", &["k", "ArrowUp"], "Move up", "Move", EVERYWHERE),
    Entry::new("first", &["g"], "Go to first", "Move", EVERYWHERE),
    Entry::new("last", &["G"], "Go to last", "Move", EVERYWHERE),
    Entry::new(
        "jump",
        &["1", "2", "3", "4", "5", "6"],
        "Jump to a section",
        "Move",
        EVERYWHERE,
    )
    .footer(Some("1–6"), Some("section"))
    .only_in(SECTIONS),
    Entry::new(
        "open",
        &["Enter", "l", "ArrowRight"],
        "Go to the section",
        "Move",
        SECTIONS,
    )
    .footer(Some("⏎/l"), Some("open")),
    Entry::new(
        "back",
        &["h", "ArrowLeft", "Escape"],
        "Back to the sections",
        "Move",
        CONTENT,
    )
    .footer(Some("h/Esc"), Some("back")),
    Entry::new("close", &["Escape"], "Close settings", "Move", SECTIONS)
        .footer(Some("Esc"), Some("close")),
    Entry::new("apply", &["Enter", " "], "Apply the theme", "Theme", THEME)
        .footer(Some("⏎"), Some("apply")),
    Entry::new("rename", &["Enter", "r"], "Rename", "Rows", EDITABLE)
        .footer(Some("⏎/r"), Some("rename")),
    Entry::new(
        "add",
        &["a"],
        "Add after the selected row",
        "Rows",
        EDITABLE,
    )
    .footer(None, Some("add")),
    Entry::new("delete", &["d"], "Delete", "Rows", EDITABLE).footer(None, Some("delete")),
    Entry::new("moveDown", &["J"], "Move the row down", "Rows", ORDERED)
        .footer(Some("J/K"), Some("reorder")),
    Entry::new("moveUp", &["K"], "Move the row up", "Rows", ORDERED),
    Entry::new("color", &["c"], "Change color", "Rows", EDITABLE).footer(None, Some("color")),
    Entry::new("browser", &["b"], "Choose the browser", "Rows", PROFILES)
        .footer(None, Some("browser")),
    Entry::new(
        "reveal",
        &["o"],
        "Show the data file in its folder",
        "Data file",
        DATA,
    )
    .footer(None, Some("show")),
    Entry::new(
        "move",
        &["m"],
        "Move the data to another folder…",
        "Data file",
        DATA,
    )
    .footer(None, Some("move")),
    Entry::new(
        "run",
        &["Enter"],
        "Run the selected action",
        "Data file",
        DATA,
    )
    .footer(Some("⏎"), Some("run")),
    Entry::new(
        "choose",
        &["Enter"],
        "Choose a data file to import…",
        "Import",
        IMPORT,
    )
    .footer(Some("⏎"), Some("choose file")),
    Entry::new("help", &["?"], "Help", "App", EVERYWHERE).footer(None, Some("help")),
];

/// The action a key triggers in `scope`.
pub fn entry_for(key: &str, scope: Scope) -> Option<&'static Entry> {
    KEYMAP
        .iter()
        .find(|entry| entry.keys.contains(&key) && entry.scopes.contains(&scope))
}

/// What the footer shows in `scope`.
pub fn footer_for(scope: Scope) -> Vec<Hint> {
    KEYMAP
        .iter()
        .filter(|entry| entry.footer && entry.hint.scopes.unwrap_or(entry.scopes).contains(&scope))
        .map(|entry| Hint {
            id: entry.id,
            keys: entry
                .hint
                .keys
                .map_or_else(|| show_key(entry.keys[0]), str::to_owned),
            label: entry
                .hint
                .label
                .map_or_else(|| entry.label.to_lowercase(), str::to_owned),
        })
        .collect()
}

// ---- what the sections list ----------------------------------------------------

/// Names of the 20 palette colors, by index.
pub const COLOR_NAMES: [&str; 20] = [
    "Rose", "Red", "Coral", "Orange", "Amber", "Yellow", "Lime", "Green", "Emerald", "Jade",
    "Teal", "Cyan", "Sky", "Azure", "Blue", "Indigo", "Violet", "Purple", "Magenta", "Pink",
];

fn walk<'a>(tickets: &'a [Ticket], out: &mut Vec<&'a Ticket>) {
    for ticket in tickets {
        out.push(ticket);
        walk(&ticket.children, out);
    }
}

/// Every ticket and sub-ticket of every profile.
pub fn all_tickets(workspace: &Workspace) -> Vec<&Ticket> {
    let mut out = Vec::new();
    for profile in workspace.profiles() {
        walk(&profile.tickets, &mut out);
    }
    out
}

/// `1 ticket`, `2 tickets`.
pub fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The tags in the order Settings lists them: alphabetical.
pub fn sorted_tags(workspace: &Workspace) -> Vec<&tabstage_core::Tag> {
    let mut tags: Vec<_> = workspace.tags().iter().collect();
    tags.sort_by_key(|tag| tag.name.to_lowercase());
    tags
}

/// How many rows a section has.
pub fn row_count(workspace: &Workspace, section: Section) -> usize {
    match section {
        Section::Theme => crate::theme::THEMES.len(),
        Section::Statuses => workspace.statuses().len(),
        Section::Tags => workspace.tags().len(),
        Section::Profiles => workspace.profiles().len(),
        Section::Data => 2,
        Section::Import => 1,
    }
}

/// The browser a profile is set to open in on this machine, if any.
pub fn bound_browser(snapshot: &Snapshot, profile: ProfileId) -> Option<BrowserId> {
    snapshot
        .profiles
        .iter()
        .find(|view| view.profile == profile)
        .and_then(|view| view.binding.as_ref())
        .map(|binding| binding.browser.clone())
}

/// The name of a browser, or its id when it is not installed here.
pub fn browser_name(snapshot: &Snapshot, id: &BrowserId) -> String {
    snapshot
        .browsers
        .iter()
        .find(|browser| &browser.id == id)
        .map_or_else(|| id.to_string(), |browser| browser.name.clone())
}

/// `~` and `~/…` as the home folder.
pub fn expand_home(text: &str) -> PathBuf {
    let text = text.trim();
    let home = dirs::home_dir();
    match (text, home) {
        ("~", Some(home)) => home,
        (text, Some(home)) if text.starts_with("~/") => home.join(&text[2..]),
        (text, _) => PathBuf::from(text),
    }
}

/// A `#rrggbb` color from what someone typed (`ff6a3d`, `#FF6A3D`, `#f63`).
pub fn parse_hex(text: &str) -> Option<ProfileColor> {
    let digits = text.trim().trim_start_matches('#').to_lowercase();
    let full = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 => digits,
        _ => return None,
    };
    ProfileColor::from_hex(&full).ok()
}

/// A color as `#rrggbb` when it is a custom one.
pub fn hex_of(color: ProfileColor) -> Option<String> {
    match color {
        ProfileColor::Custom([r, g, b]) => Some(format!("#{r:02x}{g:02x}{b:02x}")),
        ProfileColor::Palette(_) => None,
    }
}
