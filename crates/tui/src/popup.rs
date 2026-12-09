//! What the popups hold: lists to choose from, one-line prompts and
//! questions. Drawing is in `ui/popup.rs`, the keys in `app/edit.rs`.

use std::cell::Cell;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tabstage_app::Command;
use tabstage_core::{
    Icon, ProfileColor, ProfileId, StatusId, TagId, Target, Ticket, TicketId, TicketKind,
    TicketPlace, Workspace,
};

use crate::editor::LineEditor;
use crate::form::TicketForm;
use crate::markdown::Link;
use crate::palette::Palette;
use crate::settings::sorted_tags;

/// What picking an item does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Status(Option<StatusId>),
    NewStatus,
    Tag(TagId),
    NewTag,
    Kind(TicketKind),
    Icon(Option<Icon>),
    IconText,
    Place(TicketPlace),
    /// A link of a note, to follow.
    Link(Link),
    /// The n-th option of a list the Settings panel keeps the meaning of.
    Index(usize),
    Profile(ProfileId),
    Copy(CopyField),
}

/// A detail of a ticket or note that `y` copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyField {
    Title,
    Key,
    Link,
    /// `KEY Title`.
    Reference,
    /// `[KEY Title](url)`.
    Markdown,
    /// The note of a ticket, or the body of a note.
    Note,
}

/// One thing that can be copied, with the text it puts on the clipboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyOption {
    pub field: CopyField,
    pub label: &'static str,
    /// Names it in the notices: "Copied link".
    pub noun: &'static str,
    pub value: String,
}

/// What can be copied from an item; details it has no value for are left out.
pub fn copy_options(workspace: &Workspace, target: Target) -> Vec<CopyOption> {
    let option = |field, label, noun, value: String| CopyOption {
        field,
        label,
        noun,
        value,
    };
    let mut out = Vec::new();
    match target {
        Target::Ticket(id) => {
            let Some(found) = workspace.ticket(id) else {
                return out;
            };
            let ticket = found.ticket;
            let key = ticket.key.as_deref().filter(|key| !key.is_empty());
            let url = ticket.url.as_ref().map(|url| url.as_str().to_owned());
            let reference = key.map_or_else(
                || ticket.title.clone(),
                |key| format!("{key} {}", ticket.title),
            );
            out.push(option(
                CopyField::Title,
                "title",
                "title",
                ticket.title.clone(),
            ));
            if let Some(key) = key {
                out.push(option(CopyField::Key, "key", "key", key.to_owned()));
            }
            if let Some(url) = &url {
                out.push(option(CopyField::Link, "link", "link", url.clone()));
            }
            if key.is_some() {
                out.push(option(
                    CopyField::Reference,
                    "KEY Title",
                    "key and title",
                    reference.clone(),
                ));
            }
            if let Some(url) = url {
                out.push(option(
                    CopyField::Markdown,
                    "Markdown link",
                    "Markdown link",
                    format!("[{reference}]({url})"),
                ));
            }
            if let Some(note) = ticket.note.as_ref().filter(|note| !note.trim().is_empty()) {
                out.push(option(CopyField::Note, "note", "note", note.clone()));
            }
        }
        Target::Note(id) => {
            let Some((_, note)) = workspace.note(id) else {
                return out;
            };
            out.push(option(
                CopyField::Title,
                "title",
                "title",
                note.title.clone(),
            ));
            if let Some(body) = note.body.as_ref().filter(|body| !body.trim().is_empty()) {
                out.push(option(CopyField::Note, "body", "body", body.clone()));
            }
        }
    }
    out
}

/// The list `y` opens: one row per detail the item has.
pub fn copy_list(workspace: &Workspace, target: Target) -> List {
    let items = copy_options(workspace, target)
        .into_iter()
        .map(|option| {
            let key = match option.field {
                CopyField::Title => '1',
                CopyField::Key => '2',
                CopyField::Link => '3',
                CopyField::Reference => '4',
                CopyField::Markdown => '5',
                // A note has no key or link, so its body is the second row.
                CopyField::Note => match target {
                    Target::Ticket(_) => '6',
                    Target::Note(_) => '2',
                },
            };
            let preview = option
                .value
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let mut item = Item::new(Some(key), option.label, Choice::Copy(option.field));
            item.preview = Some(preview);
            item
        })
        .collect();
    List::new(
        "copy",
        "Enter or 1–6 copies · Esc cancel",
        Some(target),
        items,
        0,
    )
}

/// A row of a list popup.
#[derive(Debug, Clone)]
pub struct Item {
    /// The key that picks it, shown before the label.
    pub key: Option<char>,
    /// `[x]` or `[ ]` before the label.
    pub checked: Option<bool>,
    /// The glyph of a kind, before the label.
    pub kind: Option<TicketKind>,
    pub label: String,
    pub color: Option<ProfileColor>,
    pub dim: bool,
    /// Shows `●` after the label.
    pub current: bool,
    /// Dim text after the label: a sample of what picking it does.
    pub preview: Option<String>,
    pub choice: Choice,
}

impl Item {
    pub fn new(key: Option<char>, label: impl Into<String>, choice: Choice) -> Self {
        Self {
            key,
            checked: None,
            kind: None,
            label: label.into(),
            color: None,
            dim: false,
            current: false,
            preview: None,
            choice,
        }
    }

    pub fn dim(mut self) -> Self {
        self.dim = true;
        self
    }

    pub fn colored(mut self, color: ProfileColor) -> Self {
        self.color = Some(color);
        self
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }
}

/// A list of items: j/k move, Enter or the item's key picks.
#[derive(Debug)]
pub struct List {
    pub title: String,
    pub hint: &'static str,
    /// The ticket or note the choice is for; none in Settings.
    pub subject: Option<Target>,
    pub items: Vec<Item>,
    pub index: usize,
    /// Picking keeps the list open and Enter closes it (tags).
    pub toggles: bool,
    /// First row drawn, kept so the cursor stays in view.
    pub offset: Cell<usize>,
    /// Typing narrows a long list instead of picking by digit.
    pub filter: Option<Filter>,
}

/// What a list that is filtered as you type remembers of the full list.
#[derive(Debug)]
pub struct Filter {
    text: String,
    all: Vec<Item>,
    title: String,
}

impl List {
    pub fn new(
        title: impl Into<String>,
        hint: &'static str,
        subject: Option<Target>,
        items: Vec<Item>,
        index: usize,
    ) -> Self {
        let index = index.min(items.len().saturating_sub(1));
        Self {
            title: title.into(),
            hint,
            subject,
            items,
            index,
            toggles: false,
            offset: Cell::new(0),
            filter: None,
        }
    }

    /// Makes the list narrow by what is typed, over the items it has now.
    pub fn filterable(mut self) -> Self {
        self.filter = Some(Filter {
            text: String::new(),
            all: std::mem::take(&mut self.items),
            title: self.title.clone(),
        });
        self.apply_filter();
        self
    }

    pub fn filter_text(&self) -> &str {
        self.filter
            .as_ref()
            .map_or("", |filter| filter.text.as_str())
    }

    /// Applies a key to the filter; arrows move, Esc clears, text narrows.
    pub fn filter_key(&mut self, key: KeyEvent) {
        let Some(filter) = &mut self.filter else {
            return;
        };
        match key.code {
            KeyCode::Down => self.step(1),
            KeyCode::Up => self.step(-1),
            KeyCode::Esc => {
                filter.text.clear();
                self.apply_filter();
            }
            KeyCode::Backspace => {
                filter.text.pop();
                self.apply_filter();
            }
            KeyCode::Char(c) => {
                filter.text.push(c);
                self.apply_filter();
            }
            _ => {}
        }
    }

    fn apply_filter(&mut self) {
        let Some(filter) = &self.filter else {
            return;
        };
        let needle = filter.text.to_lowercase();
        self.items = filter
            .all
            .iter()
            .filter(|item| item.label.to_lowercase().contains(&needle))
            .cloned()
            .collect();
        self.title = if needle.is_empty() {
            filter.title.clone()
        } else {
            format!("{} · {}", filter.title, filter.text)
        };
        self.index = 0;
        self.offset.set(0);
    }

    pub fn step(&mut self, delta: isize) {
        let last = self.items.len().saturating_sub(1);
        self.index = self.index.saturating_add_signed(delta).min(last);
    }

    /// Applies a key of a list that closes when something is picked.
    pub fn pick_key(&mut self, key: KeyEvent) -> Pick {
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return Pick::Stay;
        }
        match key.code {
            KeyCode::Esc => return Pick::Close,
            KeyCode::Char('j') | KeyCode::Down => self.step(1),
            KeyCode::Char('k') | KeyCode::Up => self.step(-1),
            KeyCode::Enter => return Pick::Chosen(self.index),
            KeyCode::Char(c) => {
                if let Some(index) = self.items.iter().position(|item| item.key == Some(c)) {
                    return Pick::Chosen(index);
                }
            }
            _ => {}
        }
        Pick::Stay
    }

    pub fn at_current(items: &[Item]) -> usize {
        items.iter().position(|item| item.current).unwrap_or(0)
    }
}

/// What a key did to a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Stay,
    Close,
    Chosen(usize),
}

/// What a prompt does with its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Purpose {
    Rename(Target),
    Key(TicketId),
    Link(TicketId),
    AddNote(ProfileId),
    NewStatus(Option<TicketId>),
    NewTag(TicketId),
    IconText(Target),
    /// A prompt of the Settings panel, which keeps what it is for.
    Settings,
}

/// One line of text: Enter saves, Esc cancels.
#[derive(Debug)]
pub struct Prompt {
    pub title: String,
    pub editor: LineEditor,
    pub placeholder: Option<String>,
    /// Whether an empty value may be saved, e.g. to clear a link.
    pub allow_empty: bool,
    /// Why the last save failed; the prompt stays open until the text changes.
    pub error: String,
    pub purpose: Purpose,
}

impl Prompt {
    pub fn new(title: impl Into<String>, initial: &str, purpose: Purpose) -> Self {
        Self {
            title: title.into(),
            editor: LineEditor::new(initial),
            placeholder: None,
            allow_empty: false,
            error: String::new(),
            purpose,
        }
    }

    pub fn placeholder(mut self, placeholder: &str) -> Self {
        self.placeholder = Some(placeholder.to_owned());
        self
    }

    pub const fn allow_empty(mut self) -> Self {
        self.allow_empty = true;
        self
    }
}

/// One line of a question: text after an indent, with the glyph of a kind
/// before the text when it names a ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmLine {
    pub lead: String,
    pub kind: Option<TicketKind>,
    pub text: String,
    pub dim: bool,
}

impl ConfirmLine {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            lead: String::new(),
            kind: None,
            text: text.into(),
            dim: false,
        }
    }

    pub fn dim(text: impl Into<String>) -> Self {
        Self {
            dim: true,
            ..Self::plain(text)
        }
    }
}

/// A question only `y` answers yes; the default is no.
#[derive(Debug)]
pub struct Confirm {
    /// The question as plain text.
    pub message: String,
    /// The question drawn with the glyph of the ticket it names, instead of
    /// `message`.
    pub head: Option<ConfirmLine>,
    /// What the answer affects, one line each.
    pub lines: Vec<ConfirmLine>,
    /// Said beside the answers: "u undoes it."
    pub hint: &'static str,
    /// What `y` does, in the `[y] delete` label.
    pub yes: &'static str,
    /// Draws the `y` answer in the danger color.
    pub danger: bool,
    /// What gets deleted; none in Settings.
    pub target: Option<Target>,
}

impl Confirm {
    pub fn new(message: impl Into<String>, yes: &'static str) -> Self {
        Self {
            message: message.into(),
            head: None,
            lines: Vec::new(),
            hint: "",
            yes,
            danger: false,
            target: None,
        }
    }

    /// A question about deleting: `y` is drawn in the danger color.
    pub fn delete(message: impl Into<String>) -> Self {
        Self {
            danger: true,
            hint: "u undoes it.",
            ..Self::new(message, "delete")
        }
    }
}

#[derive(Debug)]
pub enum Popup {
    List(List),
    Prompt(Prompt),
    Confirm(Confirm),
    Form(Box<TicketForm>),
    Palette(Palette),
    /// The file changed on disk before a change could be saved.
    Conflict {
        command: Command,
        /// Whether the change goes in the undo history.
        record: bool,
    },
}

// ---- builders -----------------------------------------------------------

/// Digits 1 to 9 for the first nine items; the rest are reached with j/k.
fn digit(index: usize) -> Option<char> {
    u32::try_from(index + 1)
        .ok()
        .filter(|number| *number <= 9)
        .and_then(|number| char::from_digit(number, 10))
}

pub fn status_list(workspace: &Workspace, ticket: &Ticket) -> List {
    let current = ticket
        .status
        .filter(|status| workspace.status(*status).is_some());
    let mut items: Vec<Item> = workspace
        .statuses()
        .iter()
        .enumerate()
        .map(|(at, status)| {
            Item::new(
                digit(at),
                status.name.clone(),
                Choice::Status(Some(status.id)),
            )
            .colored(status.color)
            .current(Some(status.id) == current)
        })
        .collect();
    items.push(
        Item::new(Some('0'), "none", Choice::Status(None))
            .dim()
            .current(current.is_none()),
    );
    items.push(Item::new(Some('n'), "+ new status…", Choice::NewStatus).dim());
    let index = List::at_current(&items);
    List::new(
        "status",
        "j/k · 1–9 set · 0 clear · n new · Esc",
        Some(Target::Ticket(ticket.id)),
        items,
        index,
    )
}

pub fn tags_list(workspace: &Workspace, ticket: &Ticket, index: usize) -> List {
    tags_list_for(
        workspace,
        &ticket.tags,
        Some(Target::Ticket(ticket.id)),
        index,
    )
}

/// The tags to toggle, `chosen` ones checked.
pub fn tags_list_for(
    workspace: &Workspace,
    chosen: &[TagId],
    subject: Option<Target>,
    index: usize,
) -> List {
    let mut items: Vec<Item> = sorted_tags(workspace)
        .into_iter()
        .enumerate()
        .map(|(at, tag)| {
            let mut item = Item::new(digit(at), format!("#{}", tag.name), Choice::Tag(tag.id))
                .colored(tag.color);
            item.checked = Some(chosen.contains(&tag.id));
            item
        })
        .collect();
    items.push(Item::new(Some('n'), "new tag…", Choice::NewTag).dim());
    let mut list = List::new(
        "tags",
        "1–9 toggle · n new · Enter close",
        subject,
        items,
        index,
    );
    list.toggles = true;
    list
}

/// Whether `parent` may hold a ticket of `kind` and everything under it.
fn can_hold(parent: TicketKind, kind: TicketKind, children: &[Ticket]) -> bool {
    kind.fits_under(parent)
        && children
            .iter()
            .all(|child| can_hold(kind, child.kind, &child.children))
}

/// Only the kinds the parent can hold and that can still hold the
/// sub-tickets the ticket has.
pub fn kind_list(parent: Option<&Ticket>, ticket: &Ticket) -> List {
    const ALL: [TicketKind; 5] = [
        TicketKind::Epic,
        TicketKind::Story,
        TicketKind::Task,
        TicketKind::Bug,
        TicketKind::Spike,
    ];
    let items: Vec<Item> = ALL
        .into_iter()
        .filter(|kind| {
            parent.is_none_or(|parent| kind.fits_under(parent.kind))
                && ticket
                    .children
                    .iter()
                    .all(|child| can_hold(*kind, child.kind, &child.children))
        })
        .enumerate()
        .map(|(at, kind)| {
            let mut item = Item::new(digit(at), kind.to_string(), Choice::Kind(kind))
                .current(kind == ticket.kind);
            item.kind = Some(kind);
            item
        })
        .collect();
    let index = List::at_current(&items);
    List::new(
        "type",
        "j/k move · 1–9 set · Esc close",
        Some(Target::Ticket(ticket.id)),
        items,
        index,
    )
}

/// Emoji offered by the icon list; the rest are typed with `t`.
const EMOJI: [&str; 9] = ["🚀", "🐛", "🔥", "⭐", "✅", "🧪", "📌", "💡", "🎯"];

pub fn icon_list(current: Option<&Icon>, subject: Target) -> List {
    let mut items =
        vec![Item::new(Some('0'), "default", Choice::Icon(None)).current(current.is_none())];
    for (at, emoji) in EMOJI.into_iter().enumerate() {
        if let Ok(icon) = Icon::emoji(emoji) {
            let is_current = current == Some(&icon);
            items.push(Item::new(digit(at), emoji, Choice::Icon(Some(icon))).current(is_current));
        }
    }
    let text = matches!(current, Some(Icon::Text(_)));
    items.push(
        Item::new(Some('t'), "text…", Choice::IconText)
            .dim()
            .current(text),
    );
    let index = List::at_current(&items);
    List::new(
        "icon",
        "1–9 set · 0 default · t text · Esc",
        Some(subject),
        items,
        index,
    )
}

/// Profiles and, for a ticket, the tickets that can hold it.
pub fn move_list(workspace: &Workspace, subject: Target) -> List {
    let mut places: Vec<(TicketPlace, String, Option<String>)> = Vec::new();
    let moving = match subject {
        Target::Ticket(id) => workspace.ticket(id).map(|found| found.ticket),
        Target::Note(_) => None,
    };
    for profile in workspace.profiles() {
        places.push((TicketPlace::Profile(profile.id), profile.name.clone(), None));
        let Some(moving) = moving else { continue };
        let mut stack: Vec<&Ticket> = profile.tickets.iter().rev().collect();
        while let Some(ticket) = stack.pop() {
            stack.extend(ticket.children.iter().rev());
            if ticket.id == moving.id || is_inside(moving, ticket.id) {
                continue;
            }
            if can_hold(ticket.kind, moving.kind, &moving.children) {
                let key = ticket
                    .key
                    .as_ref()
                    .map_or(String::new(), |key| format!("{key} "));
                places.push((
                    TicketPlace::Ticket(ticket.id),
                    format!("↳ {key}{}", ticket.title),
                    Some(profile.name.clone()),
                ));
            }
        }
    }
    // Digits reach nine items; a longer list is narrowed by typing instead.
    let long = places.len() > 9;
    let items = places
        .into_iter()
        .enumerate()
        .map(|(at, (place, label, owner))| {
            // A filtered row has lost the profile row that headed its group.
            let label = match owner.filter(|_| long) {
                Some(owner) => format!("{label} · {owner}"),
                None => label,
            };
            Item::new(
                if long { None } else { digit(at) },
                label,
                Choice::Place(place),
            )
        })
        .collect();
    if long {
        List::new(
            "move to",
            "type to filter · ↑/↓ move · ⏎ pick · Esc close",
            Some(subject),
            items,
            0,
        )
        .filterable()
    } else {
        List::new("move to", "1–9 move · Esc close", Some(subject), items, 0)
    }
}

/// The links of the note on screen, to pick one to follow.
pub fn links_list(workspace: &Workspace, subject: Target, links: &[Link]) -> List {
    let items = links
        .iter()
        .enumerate()
        .map(|(at, link)| {
            let label = match link {
                Link::Url(url) => url.clone(),
                Link::Ticket(id) => workspace.ticket(*id).map_or_else(String::new, |found| {
                    let key = found.ticket.key.as_deref().unwrap_or_default();
                    format!("{key} {}", found.ticket.title).trim().to_owned()
                }),
            };
            Item::new(digit(at), label, Choice::Link(link.clone()))
        })
        .collect();
    List::new(
        "links",
        "j/k move · 1–9 follow · Esc close",
        Some(subject),
        items,
        0,
    )
}

fn is_inside(ticket: &Ticket, id: TicketId) -> bool {
    ticket
        .children
        .iter()
        .any(|child| child.id == id || is_inside(child, id))
}

// ---- colors for new statuses and tags ----------------------------------

fn next_color(
    used: impl Iterator<Item = ProfileColor>,
    order: &[u8],
    count: usize,
) -> ProfileColor {
    let used: Vec<u8> = used.filter_map(ProfileColor::index).collect();
    let index = order
        .iter()
        .copied()
        .find(|color| !used.contains(color))
        .unwrap_or_else(|| u8::try_from(count % 20).unwrap_or(0));
    ProfileColor::Palette(index)
}

/// A palette color no status uses yet.
pub fn next_status_color(workspace: &Workspace) -> ProfileColor {
    next_color(
        workspace.statuses().iter().map(|status| status.color),
        &[14, 0, 5, 7, 16, 11, 3, 9, 18, 1],
        workspace.statuses().len(),
    )
}

/// A palette color no tag uses yet.
pub fn next_tag_color(workspace: &Workspace) -> ProfileColor {
    next_color(
        workspace.tags().iter().map(|tag| tag.color),
        &[12, 3, 16, 8, 18, 1, 6, 10, 14, 19],
        workspace.tags().len(),
    )
}

// ---- ticket lines ---------------------------------------------------------

/// A ticket from a line of text: a leading key such as `PAY-214` (with an
/// optional `:` or `-` after it) becomes its key, the rest its title.
pub fn parse_ticket_line(text: &str) -> (Option<String>, String) {
    let line = text.trim().trim_start_matches(['☐', '☑', '•']).trim_start();
    let Some((key, rest)) = split_key(line) else {
        return (None, line.chars().take(200).collect());
    };
    let rest = rest.trim_start();
    let rest = rest.strip_prefix([':', '-', '–', '—']).unwrap_or(rest);
    let title = rest.trim();
    let key = key.to_uppercase();
    let title = if title.is_empty() {
        key.clone()
    } else {
        title.to_owned()
    };
    (Some(key), title)
}

/// A leading `LETTERS-DIGITS` and what follows it.
fn split_key(line: &str) -> Option<(&str, &str)> {
    let dash = line.find('-')?;
    let (head, tail) = (&line[..dash], &line[dash + 1..]);
    let mut head_chars = head.chars();
    let valid_head = head_chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && head.len() >= 2
        && head_chars.all(|c| c.is_ascii_alphanumeric());
    let digits = tail.chars().take_while(char::is_ascii_digit).count();
    (valid_head && digits > 0).then(|| line.split_at(dash + 1 + digits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leading_key_is_split_from_the_title() {
        let parse = |text| parse_ticket_line(text);
        assert_eq!(
            parse("PAY-214 Title"),
            (Some("PAY-214".into()), "Title".into())
        );
        assert_eq!(
            parse("pay-214: Fix it"),
            (Some("PAY-214".into()), "Fix it".into())
        );
        assert_eq!(
            parse("PAY-214 - Fix it"),
            (Some("PAY-214".into()), "Fix it".into())
        );
        assert_eq!(parse("PAY-214"), (Some("PAY-214".into()), "PAY-214".into()));
        assert_eq!(parse("Just a title"), (None, "Just a title".into()));
        assert_eq!(parse("x-1 too short"), (None, "x-1 too short".into()));
        assert_eq!(parse("☐ Buy milk"), (None, "Buy milk".into()));
    }
}
