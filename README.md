# Tabstage

A personal ticket stage for macOS and Linux: Jira-like tickets and Markdown notes, grouped into
profiles, each profile opening its links in the browser you choose.
It needs no browser extension, so it also works on machines where extensions are not allowed.

The interface is a terminal-style desktop app: three panes, monospace text, a footer that shows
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
- **Pinned:** pin any ticket or note, from any profile, to keep it one key away.
- **Open in the browser:** <kbd>o</kbd> opens a ticket's link in its profile's browser and
  focuses the tab when it is already open. This works on macOS for Safari and Chromium browsers
  (Chrome, Edge, Brave, Vivaldi, Arc) through AppleScript. Firefox and Linux browsers do not
  expose their tabs, so a new tab is opened.
- **Quick search:** <kbd>⌥ Option</kbd> <kbd>⇧ Shift</kbd> <kbd>K</kbd> from any app, or
  <kbd>⌘K</kbd> / <kbd>Ctrl K</kbd> in the window.
- **No menu bar icon:** on macOS, closing the window keeps Tabstage running; click its Dock
  icon or use the shortcut to bring it back. On Linux, closing the window quits.
- **One local JSON file:** on first run you choose where it goes (the default location is
  preselected). Cloud folders such as iCloud Drive, Dropbox, OneDrive or Google Drive are not
  allowed. Writes are atomic, and a change made to the file outside the app is never silently
  overwritten.

## Layout of the window

Three panes, lazygit style. The focused one has the colored border and its keys show in the
footer.

| Pane | Key | Holds |
| --- | --- | --- |
| Pinned | <kbd>1</kbd> | Pinned tickets and notes of every profile. |
| Tickets | <kbd>2</kbd> | The profile's tickets by nesting, then its notes. |
| Detail | <kbd>3</kbd> | The selected item: fields, note, sub-tickets, mentions. |

<kbd>Tab</kbd> moves to the next pane. Click a pane to focus it, a row to select it, a
double-click to open it, and a footer hint to run it. The window adapts to its width:

- 100 columns or more: three panes. <kbd>⌘\</kbd> hides the pinned pane.
- 80 to 99 columns: two panes. <kbd>⌘\</kbd> shows the pinned pane.
- Fewer than 80 columns: one pane. <kbd>Enter</kbd> opens the detail, <kbd>Esc</kbd> goes back.

## Keys

The footer shows the keys of the focused pane, <kbd>?</kbd> shows all of them, and the command
palette (<kbd>⌘K</kbd> or <kbd>:</kbd>) runs any action by name.

| Key | Action |
| --- | --- |
| <kbd>j</kbd> · <kbd>↓</kbd> / <kbd>k</kbd> · <kbd>↑</kbd> | Move down / up |
| <kbd>l</kbd> · <kbd>→</kbd> / <kbd>h</kbd> · <kbd>←</kbd> | Expand, or go to first child / collapse, or go to parent (tickets and lane headers) |
| <kbd>g</kbd> / <kbd>G</kbd> | Go to first / last |
| <kbd>Tab</kbd> | Next pane |
| <kbd>1</kbd> / <kbd>2</kbd> / <kbd>3</kbd> | Focus pinned / tickets / detail |
| <kbd>⌘\</kbd> | Show or hide pinned |
| <kbd>⏎</kbd> | Open detail, jump, or edit note; folds a lane header |
| <kbd>Esc</kbd> | Close, clear filter, or go back |
| <kbd>o</kbd> | Open link in browser |
| <kbd>s</kbd> | Set status; the popup ends with <kbd>n</kbd> to create a new status |
| <kbd><</kbd> / <kbd>></kbd> | Previous / next status |
| <kbd>t</kbd> | Edit tags |
| <kbd>T</kbd> | Change type |
| <kbd>i</kbd> | Change icon |
| <kbd>e</kbd> | Edit note |
| <kbd>r</kbd> | Rename |
| <kbd>L</kbd> | Edit link |
| <kbd>K</kbd> | Edit key |
| <kbd>y</kbd> | Copy link |
| <kbd>p</kbd> | Pin or unpin |
| <kbd>m</kbd> | Move to… |
| <kbd>d</kbd> | Delete |
| <kbd>a</kbd> | Add ticket or note beside |
| <kbd>A</kbd> | Add sub-ticket |
| <kbd>n</kbd> | New note |
| <kbd>S</kbd> | New status (assigned to the selected ticket) |
| <kbd>u</kbd> | Undo |
| <kbd>/</kbd> | Filter (tickets) |
| <kbd>⌘K</kbd> · <kbd>:</kbd> | Command palette |
| <kbd>[</kbd> / <kbd>]</kbd> | Previous / next profile |
| <kbd>,</kbd> | Settings |
| <kbd>?</kbd> | Help |

Item keys work in any pane, on the selected item. Delete asks first (<kbd>y</kbd> confirms) and
<kbd>u</kbd> undoes the last change.

## Themes

Phosphor night (the default), Tokyo ink and Paper terminal, a light one. Choose one in
Settings (<kbd>,</kbd>). The choice is kept on this computer.

## Profiles and browsers

A profile is only a way to keep things apart. **Which browser it opens in is chosen in
Settings** and kept in this computer's `config.json`; a profile without one opens in the system
browser. Tabstage does not read or use the browsers' own profiles.

**Data format 8.** The file records its format version. Files from older versions of Tabstage
(including the profiles, groups, folders and tabs model) are upgraded automatically when they
are opened. Older versions cannot read the upgraded file.

**Upgrades keep a backup.** The first save after an upgrade leaves the original beside the data
file as `workspace.v{n}-backup.json` (never overwriting an existing different backup).

## Install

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

## Develop

Requirements: Rust 1.88 or later, Node 22, and on Linux
`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev`.

```sh
npm install
npm run tauri dev  # builds the TUI sidecar, starts Vite and the window
npm test           # UI tests (Vitest)
node scripts/build-tui-sidecar.mjs --debug   # once, before cargo check/test on a fresh clone
cargo test --workspace
sh tests/install_test.sh
```

The window hosts the terminal UI: Tauri runs `tabstage-tui` in a PTY and xterm.js draws it.
The TUI also runs on its own in any terminal:

```sh
cargo run -p tabstage-tui
```

Only one of the two can own the data file at a time (the TUI keeps a lockfile). While the
terminal UI reaches parity, the old React UI is still available with
`TABSTAGE_WEB_UI=1 npm run tauri dev`.

The project is built test first: every crate and component has its tests next to it, and CI
runs formatting, Clippy with warnings as errors, and all tests on macOS and Ubuntu.

### Layout

```
crates/core      domain model, no IO: profiles, tickets, notes, statuses, tags, icons
crates/store     JSON data file: atomic writes, versioned format and upgrades, conflict detection
crates/browsers  find installed browsers, open URLs, focus open tabs
crates/app       application service the UI talks to; tested with a fake system
src-tauri        thin Tauri shell: IPC commands, global shortcut
ui               React + TypeScript interface
site             GitHub Pages site and install.sh
```

`ui/src/test/fixtures/snapshot.json` is generated by Rust and used as mock data by the UI
tests, so the TypeScript types cannot drift from the Rust JSON. Regenerate it with
`UPDATE_UI_FIXTURE=1 cargo test -p tabstage-app ui_fixture`.

## Releases

Commits follow [Conventional Commits](https://www.conventionalcommits.org). release-please
keeps a release PR open on `main`; merging it tags the version, builds the macOS universal
`.dmg` and the Linux `.AppImage`, `.deb` and `.rpm` (x86_64 and arm64), publishes
`SHA256SUMS`, and updates the Homebrew cask in `de-hv/homebrew-tap` when the
`HOMEBREW_TAP_TOKEN` secret is set.

## License

[MIT](LICENSE)
