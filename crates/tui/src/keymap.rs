//! The only list of actions and keys: the footer, the help and the palette
//! read it.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Where a key works: the focused pane, or everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ctx {
    Profiles,
    Tickets,
    Detail,
    Global,
}

/// How the footer words a hint while a lane header is selected.
#[derive(Debug, Clone, Copy)]
pub struct LaneHint {
    pub keys: Option<&'static str>,
    pub label: Option<&'static str>,
}

/// Footer-only wording, and the panes where the footer shows it (all of the
/// entry's contexts by default).
#[derive(Debug, Clone, Copy)]
pub struct HintSpec {
    pub keys: Option<&'static str>,
    pub label: Option<&'static str>,
    pub panes: Option<&'static [Ctx]>,
    /// Only entries with one show while a lane header is selected.
    pub lane: Option<LaneHint>,
}

impl HintSpec {
    const NONE: Self = Self {
        keys: None,
        label: None,
        panes: None,
        lane: None,
    };
}

/// One action with its keys.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub id: &'static str,
    /// Normalized keys (see [`event_key`]); the first one is shown first.
    pub keys: &'static [&'static str],
    pub label: &'static str,
    pub group: &'static str,
    pub contexts: &'static [Ctx],
    /// Shown in the footer while one of its contexts has focus.
    pub footer: bool,
    /// False for navigation keys, which are noise in the palette.
    pub palette: bool,
    pub hint: HintSpec,
    /// Whether this phase of the TUI does something when the key is pressed.
    pub implemented: bool,
}

impl Entry {
    const fn new(
        id: &'static str,
        keys: &'static [&'static str],
        label: &'static str,
        group: &'static str,
        contexts: &'static [Ctx],
    ) -> Self {
        Self {
            id,
            keys,
            label,
            group,
            contexts,
            footer: false,
            palette: true,
            hint: HintSpec::NONE,
            implemented: false,
        }
    }

    const fn footer(mut self) -> Self {
        self.footer = true;
        self
    }

    const fn quiet(mut self) -> Self {
        self.palette = false;
        self
    }

    const fn hint(mut self, hint: HintSpec) -> Self {
        self.hint = hint;
        self
    }

    const fn done(mut self) -> Self {
        self.implemented = true;
        self
    }
}

const NAV: &[Ctx] = &[Ctx::Profiles, Ctx::Tickets, Ctx::Detail];
const ITEM: &[Ctx] = &[Ctx::Tickets, Ctx::Detail];
const TREE: &[Ctx] = &[Ctx::Tickets];
const PROFILES: &[Ctx] = &[Ctx::Profiles];
const TREE_DETAIL: &[Ctx] = &[Ctx::Tickets, Ctx::Detail];
const DETAIL: &[Ctx] = &[Ctx::Detail];
const GLOBAL: &[Ctx] = &[Ctx::Global];

/// The id of the action that quits; it has no key in the desktop UI this replaced.
pub const QUIT: &str = "quit";

/// Every action, in the order the help lists them.
pub const KEYMAP: &[Entry] = &[
    Entry::new("down", &["j", "ArrowDown"], "Move down", "Move", NAV)
        .footer()
        .hint(HintSpec {
            keys: Some("j/k"),
            label: Some("move"),
            ..HintSpec::NONE
        })
        .quiet()
        .done(),
    Entry::new("up", &["k", "ArrowUp"], "Move up", "Move", NAV)
        .quiet()
        .done(),
    Entry::new(
        "expand",
        &["l", "ArrowRight"],
        "Expand, or go to first child",
        "Move",
        &[Ctx::Profiles, Ctx::Tickets],
    )
    .footer()
    .hint(HintSpec {
        keys: Some("h/l"),
        label: Some("fold"),
        panes: Some(TREE),
        ..HintSpec::NONE
    })
    .quiet()
    .done(),
    Entry::new(
        "collapse",
        &["h", "ArrowLeft"],
        "Collapse, or go to parent",
        "Move",
        TREE,
    )
    .quiet()
    .done(),
    Entry::new("first", &["g"], "Go to first", "Move", NAV)
        .quiet()
        .done(),
    Entry::new("last", &["G"], "Go to last", "Move", NAV)
        .quiet()
        .done(),
    Entry::new("nextPane", &["Tab"], "Next pane", "Panes", GLOBAL)
        .quiet()
        .done(),
    Entry::new("pane1", &["1"], "Focus profiles", "Panes", GLOBAL)
        .quiet()
        .done(),
    Entry::new("pane2", &["2"], "Focus tickets", "Panes", GLOBAL)
        .quiet()
        .done(),
    Entry::new("pane3", &["3"], "Focus detail", "Panes", GLOBAL)
        .quiet()
        .done(),
    Entry::new(
        "enter",
        &["Enter"],
        "Open detail, or edit note",
        "Panes",
        NAV,
    )
    .footer()
    .hint(HintSpec {
        keys: Some("⏎"),
        label: Some("open"),
        lane: Some(LaneHint {
            keys: Some("⏎/h/l"),
            label: Some("fold"),
        }),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new(
        "escape",
        &["Escape"],
        "Close, clear filter, or go back",
        "Panes",
        NAV,
    )
    .footer()
    .hint(HintSpec {
        label: Some("back"),
        panes: Some(&[Ctx::Detail]),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new("open", &["o"], "Open link in browser", "Item", ITEM)
        .footer()
        .hint(HintSpec {
            label: Some("open link"),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new("status", &["s"], "Set status", "Item", ITEM)
        .footer()
        .hint(HintSpec {
            label: Some("status"),
            panes: Some(&[Ctx::Tickets, Ctx::Detail]),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new("statusPrev", &["<"], "Previous status", "Item", ITEM).done(),
    Entry::new("statusNext", &[">"], "Next status", "Item", ITEM).done(),
    Entry::new("tags", &["t"], "Edit tags", "Item", ITEM)
        .footer()
        .hint(HintSpec {
            label: Some("tags"),
            panes: Some(&[Ctx::Detail]),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new("kind", &["T"], "Change type", "Item", ITEM).done(),
    Entry::new("icon", &["i"], "Change icon", "Item", ITEM).done(),
    Entry::new("editNote", &["e"], "Edit note", "Item", ITEM)
        .footer()
        .hint(HintSpec {
            label: Some("edit note"),
            panes: Some(&[Ctx::Detail]),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new(
        "followLink",
        &["f"],
        "Follow a link in the note",
        "Item",
        DETAIL,
    )
    .done(),
    Entry::new("rename", &["r"], "Rename", "Item", ITEM).done(),
    Entry::new("link", &["L"], "Edit link", "Item", ITEM)
        .footer()
        .hint(HintSpec {
            label: Some("link"),
            panes: Some(&[Ctx::Detail]),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new("key", &["#"], "Edit key", "Item", ITEM).done(),
    Entry::new("copy", &["y"], "Copy…", "Item", ITEM)
        .footer()
        .hint(HintSpec {
            label: Some("copy"),
            panes: Some(&[Ctx::Detail]),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new("copyLink", &["Y"], "Copy link", "Item", ITEM).done(),
    Entry::new("copyTitle", &[], "Copy title", "Item", ITEM).done(),
    Entry::new("copyKey", &[], "Copy key", "Item", ITEM).done(),
    Entry::new("copyReference", &[], "Copy KEY Title", "Item", ITEM).done(),
    Entry::new("copyMarkdown", &[], "Copy Markdown link", "Item", ITEM).done(),
    Entry::new("copyNote", &[], "Copy note", "Item", ITEM).done(),
    Entry::new(
        "move",
        &["m"],
        "Move to another parent or profile",
        "Item",
        ITEM,
    )
    .footer()
    .hint(HintSpec {
        label: Some("move to"),
        panes: Some(TREE),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new(
        "delete",
        &["d", "Delete", "Backspace"],
        "Delete",
        "Item",
        ITEM,
    )
    .done(),
    Entry::new(
        "add",
        &["a"],
        "New ticket or note beside",
        "Create",
        TREE_DETAIL,
    )
    .footer()
    .hint(HintSpec {
        label: Some("add"),
        panes: Some(&[Ctx::Tickets]),
        lane: Some(LaneHint {
            keys: None,
            label: Some("add here"),
        }),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new("addChild", &["A"], "New sub-ticket", "Create", TREE_DETAIL)
        .footer()
        .hint(HintSpec {
            label: Some("sub-ticket"),
            panes: Some(&[Ctx::Tickets]),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new("newStatus", &["S"], "New status", "Create", TREE_DETAIL).done(),
    Entry::new("newNote", &["n"], "New note", "Create", TREE_DETAIL).done(),
    Entry::new("reorderDown", &["J"], "Move down in its list", "Item", TREE).done(),
    Entry::new("reorderUp", &["K"], "Move up in its list", "Item", TREE).done(),
    Entry::new("profileNew", &["a"], "New profile", "Profiles", PROFILES)
        .footer()
        .hint(HintSpec {
            label: Some("new"),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new(
        "profileRename",
        &["r"],
        "Rename profile",
        "Profiles",
        PROFILES,
    )
    .footer()
    .hint(HintSpec {
        label: Some("rename"),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new(
        "profileDelete",
        &["d"],
        "Delete profile",
        "Profiles",
        PROFILES,
    )
    .footer()
    .hint(HintSpec {
        label: Some("delete"),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new(
        "profileColor",
        &["c"],
        "Profile color",
        "Profiles",
        PROFILES,
    )
    .footer()
    .hint(HintSpec {
        label: Some("color"),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new(
        "profileBrowser",
        &["b"],
        "Profile browser",
        "Profiles",
        PROFILES,
    )
    .footer()
    .hint(HintSpec {
        label: Some("browser"),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new(
        "profileDown",
        &["J"],
        "Move profile down",
        "Profiles",
        PROFILES,
    )
    .footer()
    .hint(HintSpec {
        keys: Some("J/K"),
        label: Some("reorder"),
        ..HintSpec::NONE
    })
    .done(),
    Entry::new("profileUp", &["K"], "Move profile up", "Profiles", PROFILES).done(),
    Entry::new("undo", &["u"], "Undo", "Create", GLOBAL).done(),
    Entry::new("filter", &["/"], "Filter", "Find", TREE)
        .footer()
        .done(),
    Entry::new(
        "palette",
        &["mod+k", ":"],
        "Command palette",
        "Find",
        GLOBAL,
    )
    .done(),
    Entry::new("prevProfile", &["["], "Previous profile", "Find", GLOBAL).done(),
    Entry::new("nextProfile", &["]"], "Next profile", "Find", GLOBAL).done(),
    Entry::new("settings", &[","], "Settings", "App", GLOBAL).done(),
    Entry::new("importData", &[], "Import data file…", "App", GLOBAL).done(),
    Entry::new("help", &["?"], "Help", "App", GLOBAL)
        .footer()
        .hint(HintSpec {
            lane: Some(LaneHint {
                keys: None,
                label: None,
            }),
            ..HintSpec::NONE
        })
        .done(),
    Entry::new(QUIT, &["q"], "Quit", "App", GLOBAL)
        .quiet()
        .done(),
];

/// A key as shown to people: `mod+k` is `^K`, since a terminal has no ⌘.
pub fn show_key(key: &str) -> String {
    if let Some(rest) = key.strip_prefix("mod+") {
        return format!("^{}", rest.to_uppercase());
    }
    match key {
        "ArrowDown" => "↓",
        "ArrowUp" => "↑",
        "ArrowLeft" => "←",
        "ArrowRight" => "→",
        "Enter" => "⏎",
        "Escape" => "Esc",
        "Delete" => "Del",
        "Backspace" => "⌫",
        " " => "Space",
        other => other,
    }
    .to_owned()
}

/// All the keys of an action, as shown: `j · ↓`.
pub fn show_keys(entry: &Entry) -> String {
    entry
        .keys
        .iter()
        .map(|key| show_key(key))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The normalized name of a key press, or `None` when the map cannot name it
/// (Alt combinations, Ctrl with non-characters, keys it has no use for).
pub fn event_key(event: KeyEvent) -> Option<String> {
    let mods = event.modifiers;
    if mods.contains(KeyModifiers::ALT) {
        return None;
    }
    match event.code {
        KeyCode::Char(c) if mods.contains(KeyModifiers::CONTROL) => {
            Some(format!("mod+{}", c.to_ascii_lowercase()))
        }
        KeyCode::Char(c) => Some(c.to_string()),
        _ if mods.contains(KeyModifiers::CONTROL) => None,
        KeyCode::Down => Some("ArrowDown".to_owned()),
        KeyCode::Up => Some("ArrowUp".to_owned()),
        KeyCode::Left => Some("ArrowLeft".to_owned()),
        KeyCode::Right => Some("ArrowRight".to_owned()),
        KeyCode::Enter => Some("Enter".to_owned()),
        KeyCode::Esc => Some("Escape".to_owned()),
        KeyCode::Tab => Some("Tab".to_owned()),
        KeyCode::Delete => Some("Delete".to_owned()),
        KeyCode::Backspace => Some("Backspace".to_owned()),
        _ => None,
    }
}

fn applies(contexts: &[Ctx], pane: Ctx) -> bool {
    contexts
        .iter()
        .any(|ctx| *ctx == pane || *ctx == Ctx::Global)
}

pub fn find_entry(id: &str) -> Option<&'static Entry> {
    KEYMAP.iter().find(|entry| entry.id == id)
}

/// The action a key triggers while `pane` has focus.
pub fn entry_for(key: &str, pane: Ctx) -> Option<&'static Entry> {
    KEYMAP
        .iter()
        .find(|entry| entry.keys.contains(&key) && applies(entry.contexts, pane))
}

/// A footer hint: its action, the keys shown and the wording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    pub id: &'static str,
    pub keys: String,
    pub label: String,
}

impl Hint {
    /// Cells it takes: `keys label`.
    pub fn width(&self) -> usize {
        self.keys.chars().count() + 1 + self.label.chars().count()
    }
}

/// What the footer shows while `pane` has focus.
pub fn footer_for(pane: Ctx, on_lane: bool) -> Vec<Hint> {
    let plain_label = |entry: &Entry| entry.label.to_lowercase();
    if on_lane && pane == Ctx::Tickets {
        return KEYMAP
            .iter()
            .filter(|entry| entry.footer && entry.hint.lane.is_some())
            .map(|entry| {
                let lane = entry.hint.lane;
                Hint {
                    id: entry.id,
                    keys: lane
                        .and_then(|lane| lane.keys)
                        .or(entry.hint.keys)
                        .map_or_else(|| show_key(entry.keys[0]), str::to_owned),
                    label: lane
                        .and_then(|lane| lane.label)
                        .or(entry.hint.label)
                        .map_or_else(|| plain_label(entry), str::to_owned),
                }
            })
            .collect();
    }
    KEYMAP
        .iter()
        .filter(|entry| {
            entry.footer
                && applies(entry.hint.panes.unwrap_or(entry.contexts), pane)
                && applies(entry.contexts, pane)
        })
        .map(|entry| Hint {
            id: entry.id,
            keys: entry
                .hint
                .keys
                .map_or_else(|| show_key(entry.keys[0]), str::to_owned),
            label: entry
                .hint
                .label
                .map_or_else(|| plain_label(entry), str::to_owned),
        })
        .collect()
}

/// Footer hints from the most to the least worth keeping when the window is
/// narrow; `help` is always kept.
const HINT_PRIORITY: &[&str] = &[
    "enter",
    "add",
    "profileNew",
    "status",
    "escape",
    "filter",
    "addChild",
    "tags",
    "editNote",
    "link",
    "move",
    "profileRename",
    "profileDelete",
    "profileColor",
    "profileDown",
    "profileBrowser",
    "open",
    "expand",
    "down",
];

/// Space between hints.
pub const HINT_GAP: usize = 2;

/// The hints that fit in `width` cells, in their usual order, dropping the
/// lowest priority first and keeping `help` last.
pub fn fit_hints(hints: Vec<Hint>, width: usize) -> Vec<Hint> {
    let rank = |hint: &Hint| {
        HINT_PRIORITY
            .iter()
            .position(|id| *id == hint.id)
            .unwrap_or(HINT_PRIORITY.len())
    };
    let help = hints.iter().find(|hint| hint.id == "help").cloned();
    let mut used = help.as_ref().map_or(0, Hint::width);
    let mut by_priority: Vec<&Hint> = hints.iter().filter(|hint| hint.id != "help").collect();
    by_priority.sort_by_key(|hint| rank(hint));
    let mut kept = Vec::new();
    for hint in by_priority {
        let next = used + hint.width() + if used > 0 { HINT_GAP } else { 0 };
        if next > width {
            break;
        }
        used = next;
        kept.push(hint.id);
    }
    hints
        .into_iter()
        .filter(|hint| hint.id == "help" || kept.contains(&hint.id))
        .collect::<Vec<_>>()
        .into_iter()
        .filter(|hint| hint.id != "help")
        .chain(help)
        .collect()
}
