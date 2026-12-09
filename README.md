# Tabstage

A personal ticket stage for macOS and Linux: Jira-like tickets and Markdown notes, grouped into
profiles, each profile opening its links in the browser you choose.
It needs no browser extension, so it also works on machines where extensions are not allowed.

Tabstage is a terminal app, `tabstage-tui`, written in Rust with [ratatui](https://ratatui.rs).
Run it in any terminal, or use the desktop app, which is a window with the same program inside
it, an icon, a Dock entry and a global shortcut. Three panes, monospace text, a footer that shows
the keys for the pane you are in. Everything has a key. The mouse works too.

- **Profiles:** a profile such as *Work*, *Personal* or a client keeps its tickets and notes
  apart. Switch with <kbd>[</kbd> and <kbd>]</kbd> or click its tab.
- **Tickets:** each has a title, a key (such as `PAY-214`), a link, a status, a type, any number
  of tags, an icon and a Markdown note. Statuses and tags are shared by every profile.
- **Status lanes:** the tickets pane groups a profile's tickets by status, in workflow order,
  with *No status* last; empty lanes are hidden. Each lane header shows its count and folds
  with <kbd>h</kbd>, <kbd>l</kbd> or <kbd>⏎</kbd>; <kbd>a</kbd> on a header adds a ticket with
  that status. Sub-tickets stay under their parent and show their status only when it differs.
- **Types and nesting:** epic, story, task, bug and spike. An epic holds stories, tasks, bugs
  and spikes; a story holds tasks, bugs and spikes; the rest hold nothing. Three levels at most.
- **Notes:** standalone Markdown notes sit in a profile beside its tickets. A note that
  mentions a ticket key shows up in that ticket's detail.
- **Profiles column:** every profile is one row with its color and ticket count; moving
  through them switches the profile live. Create, rename, recolor, reorder, bind a browser to
  and delete profiles without opening Settings.
- **Open in the browser:** <kbd>o</kbd> opens a ticket's link in its profile's browser and
  focuses the tab when it is already open. This works on macOS for Safari and Chromium browsers
  (Chrome, Edge, Brave, Vivaldi, Arc) through AppleScript. Firefox and Linux browsers do not
  expose their tabs, so a new tab is opened.
- **Quick search:** <kbd>:</kbd> or <kbd>Ctrl K</kbd> in the terminal; in the desktop app also
  <kbd>⌘K</kbd>, and <kbd>⌥ Option</kbd> <kbd>⇧ Shift</kbd> <kbd>K</kbd> from any app.
- **Desktop app, no menu bar icon:** on macOS, closing the window keeps Tabstage running; click
  its Dock icon or use the shortcut to bring it back. On Linux, closing the window quits.
- **One local JSON file:** see [Data file](#data-file-and-upgrades). Writes are atomic, and a
  change made to the file outside the app is never silently overwritten.

## Layout

Three panes, lazygit style. The focused one has the colored border and its keys show in the
footer.

| Pane | Key | Holds |
| --- | --- | --- |
| Profiles | <kbd>1</kbd> | One row per profile: color dot, name, ticket count. The active one is selected. |
| Tickets | <kbd>2</kbd> | The profile's tickets by nesting, with their `#tags`, then its notes. |
| Detail | <kbd>3</kbd> | The selected item: fields, note, sub-tickets, mentions. Titled with its key. |

<kbd>Tab</kbd> moves to the next pane. Click a pane to focus it, a row to select it, a
double-click to open it, and a footer hint to run it. The layout follows the terminal's width
and changes live when you resize:

- 100 columns or more: profiles, tickets and detail.
- 80 to 99 columns: tickets and detail. <kbd>1</kbd> lists the profiles in a popup;
  <kbd>[</kbd> and <kbd>]</kbd> cycle them.
- Fewer than 80 columns: one pane; <kbd>1</kbd>, <kbd>2</kbd> and <kbd>3</kbd> switch panes.
  <kbd>Enter</kbd> opens the detail, <kbd>Esc</kbd> goes back.

## Keys

The footer shows the keys of the focused pane, <kbd>?</kbd> shows all of them, and the command
palette (<kbd>:</kbd> or <kbd>Ctrl K</kbd>) runs any action by name. This table follows
`crates/tui/src/keymap.rs`.

| Key | Action |
| --- | --- |
| <kbd>j</kbd> · <kbd>↓</kbd> / <kbd>k</kbd> · <kbd>↑</kbd> | Move down / up |
| <kbd>l</kbd> · <kbd>→</kbd> / <kbd>h</kbd> · <kbd>←</kbd> | Expand, or go to first child / collapse, or go to parent (tickets and lane headers) |
| <kbd>g</kbd> / <kbd>G</kbd> | Go to first / last |
| <kbd>Tab</kbd> | Next pane |
| <kbd>1</kbd> / <kbd>2</kbd> / <kbd>3</kbd> | Focus profiles / tickets / detail |
| <kbd>⏎</kbd> | Open detail, jump, or edit note; folds a lane header |
| <kbd>Esc</kbd> | Close, clear filter, or go back |
| <kbd>o</kbd> | Open link in browser |
| <kbd>s</kbd> | Set status; the popup ends with <kbd>n</kbd> to create a new status |
| <kbd><</kbd> / <kbd>></kbd> | Previous / next status |
| <kbd>t</kbd> | Edit tags |
| <kbd>T</kbd> | Change type |
| <kbd>i</kbd> | Change icon |
| <kbd>e</kbd> | Edit note |
| <kbd>f</kbd> | Follow a link in the note (detail pane) |
| <kbd>r</kbd> | Rename |
| <kbd>L</kbd> | Edit link |
| <kbd>#</kbd> | Edit key |
| <kbd>y</kbd> | Copy… a list of what to copy: title, key, link, `KEY Title`, Markdown link, note (rows without a value are hidden) |
| <kbd>Y</kbd> | Copy link straight away |
| <kbd>m</kbd> | Move to another parent or profile (long lists filter as you type) |
| <kbd>J</kbd> / <kbd>K</kbd> | Move the item down / up among its neighbours: its status lane, its siblings, or the notes (tickets pane) |
| <kbd>d</kbd> / <kbd>Del</kbd> / <kbd>⌫</kbd> | Delete (asks first) |
| <kbd>a</kbd> | Add ticket (a form) or note (a title prompt) beside |
| <kbd>A</kbd> | Add sub-ticket (a form) |
| <kbd>n</kbd> | New note |
| <kbd>S</kbd> | New status (assigned to the selected ticket) |
| <kbd>u</kbd> | Undo |
| <kbd>/</kbd> | Filter (tickets) |
| <kbd>:</kbd> · <kbd>Ctrl K</kbd> | Command palette |
| <kbd>[</kbd> / <kbd>]</kbd> | Previous / next profile |
| <kbd>,</kbd> | Settings |
| <kbd>?</kbd> | Help |
| <kbd>q</kbd> · <kbd>Ctrl C</kbd> | Quit |

In the profiles pane: <kbd>a</kbd> new profile, <kbd>r</kbd> rename, <kbd>d</kbd> delete (asks who
takes its tickets), <kbd>J</kbd> / <kbd>K</kbd> reorder, <kbd>c</kbd> color (<kbd>#</kbd> for a hex), <kbd>b</kbd>
browser, <kbd>⏎</kbd> / <kbd>l</kbd> go to the tickets.

The new-ticket form has title, type, status, tags and link. <kbd>↑</kbd>/<kbd>↓</kbd> move between fields,
<kbd>←</kbd>/<kbd>→</kbd> cycle the type and status, <kbd>Space</kbd> or <kbd>⏎</kbd> on tags opens the tag list
(<kbd>n</kbd> there makes a new tag), <kbd>⏎</kbd> or <kbd>Ctrl S</kbd> creates it as one change (one <kbd>u</kbd>),
<kbd>Esc</kbd> cancels. Everything can be changed later with `s t T r # L`.

Item keys work in the tickets and detail panes, on the selected item. Delete always opens a dialog that names the item and the sub-tickets that go with it; only <kbd>y</kbd> deletes
(<kbd>Enter</kbd>, <kbd>n</kbd>, <kbd>Esc</kbd> or a click outside keep it). <kbd>u</kbd> undoes the last change.

In the note editor <kbd>Esc</kbd>, <kbd>Ctrl S</kbd> or <kbd>Alt ⏎</kbd> save, and <kbd>Ctrl G</kbd>
discards. In the desktop app <kbd>⌘K</kbd>, <kbd>⌘,</kbd>, <kbd>⌘⏎</kbd> and <kbd>⌘S</kbd> are
sent as <kbd>Ctrl K</kbd>, <kbd>,</kbd>, <kbd>Alt ⏎</kbd> and <kbd>Ctrl S</kbd>, and Option works
as Alt.

## Themes

Phosphor night (the default), Tokyo ink and Paper terminal, a light one. Choose one in
Settings (<kbd>,</kbd>), or for one run with `--theme phosphor|tokyo|paper`; either way it is
remembered in `tui.json`. The TUI paints every cell with its own colors, so the terminal's
palette does not matter, but the terminal must support truecolor. See
[docs/DESIGN.md](docs/DESIGN.md).

## Profiles and browsers

A profile is only a way to keep things apart. **Which browser it opens in is chosen in
Settings** and kept in this computer's `config.json`; a profile without one opens in the system
browser. Tabstage does not read or use the browsers' own profiles.

## Data file and upgrades

Everything lives in one JSON file, `workspace.json`:

| | macOS | Linux |
| --- | --- | --- |
| Data | `~/Library/Application Support/io.github.de-hv.tabstage/` | `~/.local/share/io.github.de-hv.tabstage/` |
| Config (`config.json`, `tui.json`) | `~/Library/Application Support/io.github.de-hv.tabstage/` | `~/.config/io.github.de-hv.tabstage/` |

Move the data file to another folder in Settings (<kbd>,</kbd>, Data file) or start with
`--data <dir>` to use a folder that holds its own `workspace.json` and `config.json`, or
`--data <file.json>` to use that data file directly (the app's other files go in its folder).
Cloud folders such as iCloud Drive, Dropbox, OneDrive or Google Drive are not allowed.

**Data format 8.** The file records its format version. Files from older versions of Tabstage
(including the profiles, groups, folders and tabs model) are upgraded automatically when they
are opened. Older versions cannot read the upgraded file.

**Upgrades keep a backup.** The first save after an upgrade leaves the original beside the data
file as `workspace.v{n}-backup.json` (never overwriting an existing different backup).

**Import a data file.** Settings → Import (<kbd>,</kbd> <kbd>6</kbd>) or the palette command
"Import data file…" asks for a path (`~` works) and reads the file in memory; the file you pick
is never modified, whatever its version (5 to 8, or the groups/folders/tabs model before 0.5).
A file with tickets offers:

- **Merge into my data** adds what you do not have: statuses and tags are matched by name
  (ignoring case, yours are reused, missing ones come with their colors), profiles are matched by
  name (tickets and notes go after the ones already there, new profiles are added), and
  tickets, notes, keys, links, icons, notes, sub-tickets, tags, statuses and pinned items come
  along. An id is the item: a ticket or note whose id is already there is skipped and your
  version stays, so importing the same file twice, or an older copy of your own data, changes
  nothing; sub-tickets of a skipped ticket that you do not have yet are added under it. It is
  one change: <kbd>u</kbd> takes it back.
- **Open this file instead** makes Tabstage use that file from now on, after a confirmation. An
  older file is upgraded to format 8 on the first save, leaving `<name>.v{n}-backup.json` beside it.
  The file can have any name ending in `.json`.

**Try real data safely.** Copy the file to a temporary folder and point the TUI at the copy, so
the original is never touched:

```sh
mkdir /tmp/try && cp /path/to/workspace.json /tmp/try/
tabstage-tui --data /tmp/try/workspace.json
```

**One program at a time.** `tabstage-tui` keeps a `tabstage-tui.lock` file beside
`workspace.json` while it runs, so the terminal and the desktop app never write at once. The
lock is removed on exit, also when the terminal closes or the process gets SIGTERM; a lock left
by a process that no longer exists is taken over. If the file changes on disk behind the app's
back, the next change asks whether to load it or keep yours.

## Install

### Desktop app

```sh
curl -fsSL https://de-hv.github.io/tabstage/install.sh | sh
```

On Linux this installs the AppImage for your user; add `-s -- --system` to install the `.deb`
or `.rpm` with apt or dnf instead. On macOS you can also use Homebrew:

```sh
brew install --cask de-hv/tap/tabstage
```

Or download a file from the [latest release](https://github.com/de-hv/tabstage/releases/latest).
Every release has a `SHA256SUMS` file, and the install script checks it.

> The macOS app is not notarized yet. The install script and the Homebrew cask install it
> without the quarantine flag; if you download the `.dmg` yourself, right-click the app and
> choose Open the first time.

### In the terminal

`tabstage-tui` is the same program the desktop app runs. Build it from source (Rust 1.88 or
later) and put it on your `PATH`:

```sh
cargo install --path crates/tui --locked
tabstage-tui
```

```
tabstage-tui [options]
  --data <path>    Folder to keep workspace.json and config.json in, or a
                   .json data file to use directly (config.json goes in its folder)
  --theme <name>   phosphor (default), tokyo or paper
  -h, --help       Show this help
  -V, --version    Show the version
```

Use a terminal with truecolor and a font that has the glyphs `▸ ▾ ◆ ■ □ ✗ ◇ ≡ ▰ ▱` (JetBrains
Mono, Fira Code, any Nerd Font, Menlo or SF Mono do). Terminal.app, iTerm2, Ghostty and WezTerm
are the targets. Mouse support and bracketed paste are used when the terminal has them. Copying
with <kbd>y</kbd> or <kbd>Y</kbd> needs a clipboard (on Linux, X11 or Wayland).

## Develop

Requirements: Rust 1.88 or later, Node 22, and on Linux
`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev`.

```sh
cargo run -p tabstage-tui -- --data /tmp/tabstage   # the TUI on its own, with throwaway data
npm install
npm run tauri dev  # builds the TUI sidecar, starts Vite and the window
npm test           # key mapping tests of the terminal page (Vitest)
node scripts/build-tui-sidecar.mjs --debug   # once, before cargo check/test on a fresh clone
cargo test --workspace
sh tests/install_test.sh
```

The window hosts the TUI: Tauri runs `tabstage-tui` as a sidecar in a PTY and xterm.js draws
it. The shell never opens the data file. `scripts/build-tui-sidecar.mjs` builds the TUI and
copies it to `src-tauri/binaries/tabstage-tui-<target triple>` (for `universal-apple-darwin` it
builds both architectures and joins them with `lipo`).

The project is built test first: every crate has its tests next to it (the TUI also has
`insta` snapshots of each screen), and CI runs formatting, Clippy with warnings as errors, and
all tests on macOS and Ubuntu.

### Layout

```
crates/core      domain model, no IO: profiles, tickets, notes, statuses, tags, icons
crates/store     JSON data file: atomic writes, versioned format and upgrades, conflict detection
crates/browsers  find installed browsers, open URLs, focus open tabs
crates/app       application service the TUI talks to; tested with a fake system
crates/tui       tabstage-tui: the ratatui app
src-tauri        thin Tauri shell: window, PTY, global shortcut, single instance
ui               the terminal page: xterm.js, bundled font, key mapping
docs             design system, product notes
site             GitHub Pages site and install.sh
```

## Releases

Commits follow [Conventional Commits](https://www.conventionalcommits.org). release-please
keeps a release PR open on `main`; merging it tags the version, builds the macOS universal
`.dmg` and the Linux `.AppImage`, `.deb` and `.rpm` (x86_64 and arm64), publishes
`SHA256SUMS`, and updates the Homebrew cask in `de-hv/homebrew-tap` when the
`HOMEBREW_TAP_TOKEN` secret is set.

## License

[MIT](LICENSE)
