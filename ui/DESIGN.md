# Design

The shipped design system of the UI, read from `ui/src/styles/` and `ui/src/lib/`. See `PRODUCT.md` for the why.

## Principles

- A terminal UI in a desktop window: one monospace font, a cell grid, 1px borders, no radius, no shadows, no animation.
- Keyboard first: one key per action, shown where it applies; the mouse is an accelerator.
- Calm density: data over chrome. One border at most between the window edge and content.
- Never color alone: every state also has text, a glyph or a position.

## Themes

Set with `data-theme` on `<html>` (Settings, stored per computer). Default: Phosphor night.

| Token | Role | Phosphor night | Tokyo ink | Paper terminal |
| --- | --- | --- | --- | --- |
| `--bg` | Window and popups | `#0e1110` | `#16161e` | `#f4f1ea` |
| `--fg` | Text | `#d7dcd8` | `#c0caf5` | `#2a2a2a` |
| `--dim` | Secondary text, keys of rows, borders of titles | `#959f99` | `#939cc8` | `#6a6558` |
| `--main` | Focus: pane border and title, keys, active tab, links | `#7fd69a` | `#7aa2f7` | `#2b4c7e` |
| `--acc` | Epics, filter, messages, errors | `#f2b45a` | `#bb9af7` | `#a4471f` |
| `--bd` | Unfocused borders | `#2c3530` | `#2a2e42` | `#cfc8b8` |
| `--sel` | Selected row, pane not focused | `#19201c` | `#1e2030` | `#eae5d9` |
| `--selF` | Selected row, pane focused | `#22392b` | `#283457` | `#dce3ee` |

Named colors, each at least 4.5:1 on `--bg`, `--sel` and `--selF`:

| Token | Phosphor night | Tokyo ink | Paper terminal |
| --- | --- | --- | --- |
| `--c-red` | `#f28b82` | `#f7768e` | `#a82019` |
| `--c-orange` | `#f2a65a` | `#ff9e64` | `#97490a` |
| `--c-yellow` | `#e5d36a` | `#e0af68` | `#6e5800` |
| `--c-green` | `#7fd69a` | `#9ece6a` | `#25602b` |
| `--c-cyan` | `#6fd3d0` | `#7dcfff` | `#0a6068` |
| `--c-blue` | `#7db4f2` | `#7aa2f7` | `#2b4c7e` |
| `--c-violet` | `#b79cf2` | `#bb9af7` | `#63399a` |
| `--c-pink` | `#f29cc8` | `#ff8fd0` | `#9a2a66` |

## Status and tag colors

Statuses, tags and profiles store one of 20 palette colors (or a custom `#rrggbb`). `--profile-0` to `--profile-19` map them by hue to the eight named colors:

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

## Typography

- JetBrains Mono, then `ui-monospace`, `SF Mono`, `Menlo`, `monospace`. Ligatures off.
- 13px, line-height 1.5 (one row), weights 400 and 500 only. Titles and the app name use 500.
- Headings and legends do not change size: `font-size: inherit`.
- Sentence case everywhere, including titles and legends.

## Cell grid

- One column is one `ch`; one row is `1.5em`. Horizontal space is counted in `ch`, vertical in rows.
- Padding is `1ch` on rows, headers, footer and popups; gaps are `1ch`; indent is `2ch` per level.
- Columns the window has: `useColumns` (window width divided by the width of a `0`).
- The status column is as wide as the longest status name in the workspace, at most 14ch, the same for every row. Top-level tickets leave it empty (their lane says the status); a sub-ticket fills it only when its status differs from its parent's.

## Panes

- A pane is a `fieldset` with a 1px `--bd` border and its title in the `legend`: `[n] title`. Numbers 1 to 3 are the focus keys.
- At most one border between the window edge and content. Neighbouring panes share one line.
- The focused pane draws its border and title in `--main`; the others in `--bd` and `--dim`.
- Panes keep their positions. Narrow windows drop panes instead of squeezing them.
- Empty states say what is missing and name the next key: `No tickets yet · a adds one`, `No pinned items · p pins one`.

## Selection

- The selected row is a full-width background band: `--sel` when its pane is not focused, `--selF` when it is.
- No outline, no reverse video on rows. The header tab that is active is reverse video (`--main` on `--bg`).
- Keyboard focus ring: `1px solid --main`, inset.

## Kind glyphs

| Kind | Glyph | Color |
| --- | --- | --- |
| Epic | ◆ | `--acc` |
| Story | ■ | `--main` |
| Task | □ | `--dim` |
| Bug | ✗ | `--st-test` (orange) |
| Spike | ◇ | `--st-review` (violet) |
| Note | ≡ | `--dim` |

A custom icon replaces the glyph. Twisties are ▸ (folded) and ▾ (open). The tickets pane is grouped in status lanes, in workflow order with `No status` last, hidden when empty. A lane header is a selectable row: twisty, the status name in its color and a dim count of top-level tickets (`▾ In Dev · 3`); `h`, `l`, `⏎` or a click fold it, and the state is remembered per profile and status. Tickets sit one level inside their lane. The notes start after a `── notes` rule.

While a header is selected the footer shows `⏎/h/l fold`, `a add here` and `? help` (the `lane` hint of the keymap); keys that need a ticket say so in a message.

The status popup (`s`) ends with `+ new status…` (`n`), which asks for a name, adds the status at the end of the workflow with the next unused color, and sets it on the ticket. `S` and the palette do the same.

## Popups

- A centered `fieldset` with a title in its legend, over a transparent backdrop. A click outside, or Esc, closes it.
- Width: 48ch for lists, 76ch for prompts and the palette, 112ch for help. All at most 94vw.
- Lists: `j`/`k` or arrows move, Enter chooses, the item's own key (`1` to `9`, `0` for none) chooses directly, `●` marks the current one.
- Prompts: `›` caret and one line; Enter saves, Esc cancels; errors appear below in `--acc`.
- Confirmations: only `y` says yes; `[y/N]` is clickable.
- Every popup ends with one hint line that never wraps (`white-space: nowrap`). A list popup's hint must fit 44 characters: `j/k move · 1–9 set · 0 clear · Esc close`.

## Settings

- Two panes in one centered panel: `sections` (numbered 1 to 6) on the left, the selected section's rows on the right. Same `fieldset` and `legend` as the main panes; the focused one is drawn in `--main`, the selected row uses `--sel` or `--selF`.
- `j`/`k` move, `l` or Enter goes into a section, `h` or Esc goes back, Esc in the sections closes, `1` to `6` jump, `g`/`G` first and last. Tab does nothing while Settings is open.
- Row actions use the popups (prompt, confirm, list); there are no inline forms. The footer line inside the panel is derived from `SETTINGS_KEYMAP` and `?` lists its keys.

## Footer

- Left: key hints of the focused pane, from the keymap, as `key label` with the key in `--main` and the label in `--dim`. Clicking a hint runs it.
- Right: the active filter and short messages (`--acc`). While filtering, the footer is the filter field.
- Hints are priority-ordered. When they do not fit the columns (minus the filter text and message), the lowest priority ones are dropped first and `? help` is always kept, last. Priority, highest first: `⏎ open`, add, status, back, filter, sub-ticket, tags, edit note, link, pin, open link, fold, move.

## Responsive breakpoints

| Columns | Layout |
| --- | --- |
| 100 or more | Pinned, tickets and detail. |
| 80 to 99 | Tickets and detail; `⌘\` swaps in the pinned pane. |
| Under 80 | One pane; Enter opens the detail, Esc goes back. |

`⌘\` toggles the pinned pane in wide windows too, and the choice is remembered.

## Keymap

- `ui/src/lib/keymap.ts` is the single source of actions, keys, labels, groups, contexts and footer hints.
- The footer, the help popup and the command palette are derived from it. Never hard-code a key elsewhere.
- A key is used once per pane, global keys included (a test checks it). Alt combinations are left to the global shortcut.
- Navigation entries (move, fold, first and last, panes) set `palette: false`: they are noise in the palette. Every other action appears there with its keys.
- Palette order with an empty query: pinned, tickets and notes of the current profile, those of other profiles, then actions. With a query, items match first unless a command label starts with it.

## Copy

- Sentence case. Short, plain sentences. Labels are verbs for actions (`Set status`) and nouns for fields (`status`).
- Separator is ` · `. Keys are shown as typed: `j/k`, `⏎`, `Esc`, `⌘K`.
- Empty states name the next key. Errors say what happened and what to do.

## Accessibility

- Text and status colors are at least 4.5:1 against `--bg`, `--sel` and `--selF` in every theme (checked when the tokens were chosen).
- Color is never the only signal: statuses show their name, kinds show a glyph, selection also sets `aria-selected`, the current choice in a list has `●`.
- Panes are `fieldset` with a `legend`; rows have `treeitem` or `option` roles; popups are `dialog` with a label; messages use `role="status"` or `role="alert"`.
- Everything is reachable by keyboard; the mouse is optional.
