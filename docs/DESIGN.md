# Design

The design system of the terminal UI (`crates/tui`), which is also what the desktop window shows. See `PRODUCT.md` for the why.

## Principles

- A terminal UI: one monospace font, a cell grid, single-line borders, no animation.
- Keyboard first: one key per action, shown where it applies; the mouse is an accelerator.
- Calm density: data over chrome. One border at most between the screen edge and content.
- Never color alone: every state also has text, a glyph or a position.
- Truecolor only: every cell is painted with RGB from the theme, so the look does not depend on the terminal's palette.

## Themes

Chosen in Settings, or with `--theme` for one run; the name is kept in `tui.json` beside `config.json`. Default: Phosphor night. The TUI paints every cell with RGB, so the terminal's own palette never changes it. Values live in `crates/tui/src/theme.rs`.

| Token | Role | Phosphor night | Tokyo ink | Paper terminal |
| --- | --- | --- | --- | --- |
| `bg` | Window and popups | `#0e1110` | `#16161e` | `#f4f1ea` |
| `fg` | Text | `#d7dcd8` | `#c0caf5` | `#2a2a2a` |
| `dim` | Secondary text, keys of rows, borders of titles | `#959f99` | `#939cc8` | `#6a6558` |
| `main` | Focus: pane border and title, keys, links | `#7fd69a` | `#7aa2f7` | `#2b4c7e` |
| `acc` | Epics, filter, messages, errors | `#f2b45a` | `#bb9af7` | `#a4471f` |
| `bd` | Unfocused borders | `#2c3530` | `#2a2e42` | `#cfc8b8` |
| `sel` | Selected row, pane not focused | `#19201c` | `#1e2030` | `#eae5d9` |
| `sel_focus` | Selected row, pane focused | `#22392b` | `#283457` | `#dce3ee` |

Named colors, each at least 4.5:1 on `bg`, `sel` and `sel_focus`:

| Token | Phosphor night | Tokyo ink | Paper terminal |
| --- | --- | --- | --- |
| `red` | `#f28b82` | `#f7768e` | `#a82019` |
| `orange` | `#f2a65a` | `#ff9e64` | `#97490a` |
| `yellow` | `#e5d36a` | `#e0af68` | `#6e5800` |
| `green` | `#7fd69a` | `#9ece6a` | `#25602b` |
| `cyan` | `#6fd3d0` | `#7dcfff` | `#0a6068` |
| `blue` | `#7db4f2` | `#7aa2f7` | `#2b4c7e` |
| `violet` | `#b79cf2` | `#bb9af7` | `#63399a` |
| `pink` | `#f29cc8` | `#ff8fd0` | `#9a2a66` |

## Status and tag colors

Statuses, tags and profiles store one of 20 palette colors (or a custom `#rrggbb`). `Theme::color` maps them by hue to the eight named colors:

| Palette index | Named color |
| --- | --- |
| 0, 18, 19 | pink |
| 1, 2 | red |
| 3, 4 | orange |
| 5, 6 | yellow |
| 7, 8, 9 | green |
| 10, 11 | cyan |
| 12, 13, 14 | blue |
| 15, 16, 17 | violet |

A status is shown as its name in its color, right-aligned in a column. A custom hex color is the user's responsibility; the theme does not adjust it.

## Font and glyphs

- The terminal chooses the font. Use one that has the glyphs below (JetBrains Mono, Fira Code, Nerd Font variants, Menlo, SF Mono). The desktop window bundles JetBrains Mono at 13 px.
- Sentence case everywhere, including titles.
- Glyphs: `▸ ▾` twisties, `ϟ ▮ ✓ ● ◎ ≡` kinds, `▰ ▱` progress, `●` current choice, `›` prompt caret, `─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼` borders, `…` truncation, `·` separator.

## Cell grid

- Everything is counted in cells. Padding is one cell on rows, header, footer and popups; gaps are one cell; indent is two cells per level.
- The status column is as wide as the longest status name actually shown in that list (at most 14 cells): sub-tickets take their own width, so titles keep the rest. Top-level tickets leave it empty (their lane says the status); a sub-ticket fills it only when its status differs from its parent's.
- Text that does not fit is cut with `…`; paths keep both ends (`/Users/me/…/workspace.json`).

## Layout

One header row, a body and one footer row.

- Header: app name on the left, the data file and its save state on the right.
- Body: three panes, lazygit style: profiles, tickets and detail. Neighbouring panes share one line (merged borders).
- Footer: key hints, or the filter field while filtering.

| Columns | Layout |
| --- | --- |
| 100 or more | Profiles (22 cells, fixed), tickets (flexible) and detail (35 %). |
| 80 to 99 | Tickets and detail. The profiles column is hidden: `1` opens a popup list of profiles, `[` and `]` cycle them, and the tree title keeps the active name. |
| Under 80 | One pane; `1`, `2` and `3` switch panes, Enter opens the detail, Esc goes back. |

The layout is recomputed on every resize.

## Panes

- A pane is a bordered block with its title on the top line: `[n] title`. Numbers 1 to 3 are the focus keys. Titles: `[1] profiles`, `[2] <profile> · <ticket count>`, `[3] <ticket key, or detail>`.
- The focused pane draws its border and title in `main`; the others in `bd` and `dim`. It is drawn last so its border wins on shared lines.
- Panes keep their positions. Narrow terminals drop panes instead of squeezing them.
- Empty states say what is missing and name the next key: `No tickets yet · a adds one`.

## Selection

- The selected row is a full-width background band: `sel` when its pane is not focused, `sel_focus` when it is.
- No outline and no reverse video on rows.

## Profiles pane

One row per profile: a `●` in the profile's color, the name, and the total ticket count (sub-tickets included) dim and right-aligned. The active profile is the selected row, so `j`/`k` switch the profile live and the tree and detail follow. Names that do not fit are cut with `…`. Enter, `l` or `→` focus the tree. The actions are the Settings profile dialogs, shown over the main screen: `a` new (next unused color), `r` rename, `d` delete (asks which profile takes the tickets; the last profile cannot go), `J`/`K` reorder, `c` color (`#` for a hex), `b` browser. A click selects a profile.

## Tags in rows

After the title, each tag is `#name` in its color, one space apart. When the row is too narrow, tags are dropped from the end and replaced by a dim `+N`; then the title is cut with `…`, down to 8 characters, before `+N` is dropped too. The done/total count and the status stay at the right. Sub-tickets follow the same rule.

## Reordering and moving

`J`/`K` in the tree move the selected item one place: a top-level ticket among the tickets of its own status lane (tickets of other statuses between them do not count), a sub-ticket among its siblings, a note among the notes. At an edge the footer says `Already first in <status>`; on a lane header nothing moves. Each press is one undo step.

`m` opens the move list: the top level of each profile, then every ticket in it that may hold the item (by kind, never itself or its descendants). A list of more than nine places is filtered by typing instead of by digits; `↑`/`↓` move and Enter picks.

## Kind glyphs

| Kind | Glyph | Color |
| --- | --- | --- |
| Epic | ϟ | violet |
| Story | ▮ | green |
| Task | ✓ | blue |
| Bug | ● | red |
| Spike | ◎ | cyan |
| Note | ≡ | `dim` |

A custom emoji icon replaces the glyph. Twisties are ▸ (folded) and ▾ (open). The tickets pane is grouped in status lanes, in workflow order with `No status` last, hidden when empty. A lane header is a selectable row: twisty, the status name in its color and a dim count of top-level tickets (`▾ In Dev · 3`); `h`, `l`, `⏎` or a click fold it, and the state is remembered per profile and status in `tui.json`. Tickets sit one level inside their lane. The notes start after a `── notes` rule.

While a header is selected the footer shows `⏎/h/l fold`, `a add here` and `? help` (the `lane` hint of the keymap); keys that need a ticket say so in a message.

The status popup (`s`) ends with `+ new status…`, which asks for a name, adds the status at the end of the workflow with the next unused color, and sets it on the ticket. `S` and the palette do the same.

## Popups

- A centered bordered block with its title on the top line, drawn over the screen. A click outside, or Esc, closes it.
- Large overlays (help, Settings, the palette and confirmations) first dim the whole screen: every cell's colors are pulled 18 % toward the background, like a backdrop. Small list and prompt popups leave the screen as it is.
- Width: fits the longest item for lists (at most the screen), 64 cells for prompts and confirmations, 72 for the palette, 112 for help and 100 for Settings. All shrink on small terminals.
- Lists: `j`/`k` or arrows move, Enter chooses, the item's own key (`1` to `9`, `0` for none) chooses directly, `●` marks the current one.
- Prompts: `›` caret and one line, pasted text works; Enter saves, Esc cancels; errors appear below in `acc`.
- New-ticket form (`a`, `A`, a lane header's `a`): title `new ticket in <profile>` or `new sub-ticket in <key or title>`, 64 cells wide, five rows (`title`, `type`, `status`, `tags`, `link`), a live line and a keys line. The focused row has the selection background and a bold `main` label. `type` lists only the kinds the place can hold (all five at the top level), the chosen one in `‹ ›` and in its color; `status` shows the chosen status in `‹ ›`, `none` last. The live line says `key PAY-300 · title Checkout v3` when the title has a key, an error in `error` (an invalid link keeps the form open on the link), or `everything can be changed later`. `↑↓` move (wrapping), `←→` cycle or move the cursor, Space/Enter on tags opens the tag list over the form, Enter or `Ctrl S` creates in one undo step, Esc cancels, Tab does nothing; a click focuses a row, picks a type, cycles the status or opens the tags.
- Confirmations: a dialog with the question (the ticket's kind glyph before its name), what it affects below (for a delete: its sub-tickets, direct children with their own counts, at most 4 lines then `… and N more`), a hint (`u undoes it.`) and `[y] delete  [N] keep` on the last row. The default is no: only `y`/`Y` or a click on `[y] delete` says yes (in `error` for deletions). Enter, `n`, Esc and a click outside keep.
- Copy list (`y`): one row per detail that has a value (`1` title, `2` key, `3` link, `4` KEY Title, `5` Markdown link, `6` note), each with a dim sample of the text; labels are aligned.
- Every popup ends with one hint line that never wraps: `j/k move · 1–9 set · 0 clear · Esc close`.

## Settings

- Two panes in one centered panel: `sections` (numbered 1 to 6) on the left, the selected section's rows on the right. The focused one is drawn in `main`, the selected row uses `sel` or `sel_focus`.
- `j`/`k` move, `l` or Enter goes into a section, `h` or Esc goes back, Esc in the sections closes, `1` to `6` jump, `g`/`G` first and last. Tab does nothing while Settings is open.
- Row actions use the popups (prompt, confirm, list); the one form is the new-ticket form. The footer line inside the panel is derived from the Settings keymap (`crates/tui/src/settings.rs`) and `?` lists its keys.

## Footer

- Left: key hints of the focused pane, from the keymap, as `key label` with the key in `main` and the label in `dim`. Clicking a hint runs it.
- Right: the active filter and short messages (`acc`). A message goes away on the next key or after four seconds. While filtering, the footer is the filter field. While a note is edited it shows the editor keys.
- Hints are priority-ordered. When they do not fit the columns (minus the filter text and message), the lowest priority ones are dropped first and `? help` is always kept, last. Priority, highest first: `⏎ open`, add, new profile, status, back, filter, sub-ticket, tags, edit note, link, move to, the profile actions, open link, fold, move.

## Keymap

- `crates/tui/src/keymap.rs` is the single source of actions, keys, labels, groups, contexts and footer hints. Settings has its own table in `crates/tui/src/settings.rs`.
- The footer, the help popup and the command palette are derived from it. Never hard-code a key elsewhere.
- A key is used once per pane, global keys included (a test checks it). Alt combinations are left to the global shortcut, except in the note editor.
- Navigation entries (move, fold, first and last, panes) are quiet: they are noise in the palette. Every other action appears there with its keys.
- A terminal has no ⌘: `Ctrl+K` and `Ctrl+\` are written `^K` and `^\`. The desktop window maps ⌘K to `Ctrl+K`, ⌘, to `,`, ⌘Enter to `Alt+Enter` and ⌘S to `Ctrl+S`.
- Palette order with an empty query: tickets and notes of the current profile, those of other profiles, then actions. With a query, items match first unless a command label starts with it.

## Copy

- Sentence case. Short, plain sentences. Labels are verbs for actions (`Set status`) and nouns for fields (`status`).
- Separator is ` · `. Keys are shown as typed: `j/k`, `⏎`, `Esc`, `^K`.
- Empty states name the next key. Errors say what happened and what to do.

## Accessibility

- Text and status colors are at least 4.5:1 against `bg`, `sel` and `sel_focus` in every theme (checked when the tokens were chosen).
- Color is never the only signal: statuses show their name, kinds show a glyph, the current choice in a list has `●`.
- A TUI is harder for screen readers than a native UI. That is accepted for a personal tool.
- Everything is reachable by keyboard; the mouse is optional.
