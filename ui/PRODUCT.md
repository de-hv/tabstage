# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

One developer (the owner) tracking their own work across a few profiles (Work, Personal, a client). They keep the app open all day beside the browser and the terminal, jump in for a few seconds at a time, and are fluent with keyboard-driven tools (terminal apps, ⌘K pickers).

## Product Purpose

A local, personal ticket stage: Jira-like tickets (epics, stories, tasks, bugs, spikes) with status, tags, a Markdown note and a link, grouped into profiles. Each profile opens its links in its own browser, focusing the tab when it is already open. Success is getting to the right ticket, updating it, or opening its page in a second or two, without reaching for the mouse.

## Positioning

Not a tracker replacement: a fast personal layer over the trackers the user already lives in, kept in one local JSON file, with no browser extension and no account.

## Operating Context

- Desktop app (Tauri) on macOS and Linux, always running; summoned with a global shortcut (⌥⇧K) from any app.
- Used beside a browser per profile (Arc, Safari, Chrome…) and a terminal.
- Data: one local `workspace.json`, atomic writes, external changes never silently overwritten.

## Capabilities and Constraints

- Profiles hold tickets and notes. Statuses and tags are shared by every profile.
- Ticket hierarchy follows its kind: an epic holds stories, tasks, bugs or spikes; a story holds tasks, bugs or spikes; the rest hold nothing (three levels at most).
- Tickets have a key (such as `PAY-214`), a link, a status, any number of tags, an icon, a Markdown note.
- Pinned items, a search palette, open-in-browser with tab focus.
- Every action must be reachable from the keyboard with a single predefined key; the mouse is an accelerator, never required.
- No board view.

## Brand Commitments

- The interface looks and behaves like a professional terminal UI (lazygit-style panes) even though it is a desktop app: monospace text, cell grid, single 1px borders with titles, reverse-video selection, contextual key hints in a footer.
- Default theme Phosphor night; Tokyo ink and Paper terminal as alternatives.

## Product Principles

1. Keyboard first, mouse welcome: one key per action, shown where it applies.
2. Calm density: data over chrome; one border at most between the window edge and content.
3. Fast and honest: no spinners for local work, nothing destroyed without confirm or undo.
4. Stable space: panes keep their positions; narrow windows fold to one pane rather than squeeze.
