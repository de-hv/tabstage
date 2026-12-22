/** The system whose keys the app shows and listens to. Windows counts as Linux: both use Ctrl. */
export type Os = 'mac' | 'linux';

export const SHORTCUT_GROUPS = ['Global', 'Navigate', 'Move & organize', 'Edit & open'] as const;
export type ShortcutGroup = (typeof SHORTCUT_GROUPS)[number];

/**
 * Where a shortcut applies:
 * - `global`: with a modifier, so it works while typing and with a dialog open.
 * - `item`: a plain key that acts on the selection; never while typing or with a menu or dialog open.
 * - `tree`: like `item`; its arrow and Enter keys only when the focus is in the sidebar tree or nowhere, since they also move other controls.
 * - `local`: handled by the field it belongs to; listed here to be shown.
 * - `system`: handled by the operating system; listed here to be shown.
 */
export type ShortcutScope = 'global' | 'item' | 'tree' | 'local' | 'system';

export type ShortcutId =
  | 'search'
  | 'quickSearch'
  | 'settings'
  | 'shortcuts'
  | 'sidebar'
  | 'newTicket'
  | 'newSubTicket'
  | 'newNote'
  | 'nextRow'
  | 'collapse'
  | 'focusDetail'
  | 'nextGroup'
  | 'nextProfile'
  | 'extendSelection'
  | 'clearSelection'
  | 'move'
  | 'nest'
  | 'unnest'
  | 'statusPicker'
  | 'setStatus'
  | 'stepStatus'
  | 'typePicker'
  | 'tagPicker'
  | 'profilePicker'
  | 'pin'
  | 'rename'
  | 'icon'
  | 'editNote'
  | 'saveNote'
  | 'cancel'
  | 'open'
  | 'openAll'
  | 'copyLink'
  | 'copyId'
  | 'delete'
  | 'textSize';

/**
 * Chords are `mod+shift+n`: modifiers (`mod` is ⌘ on macOS and Ctrl on Linux, `super`
 * the Linux logo key) then a key. A `~` in front accepts the chord without showing it.
 * `digit` is any of 1 to 9. Several chords of a variant are alternatives ("or"); the
 * variants are shown with "/" and tell the handler which direction was pressed.
 */
type Chords = readonly (readonly string[])[];

export interface ShortcutDef {
  id: ShortcutId;
  group: ShortcutGroup;
  label: string;
  scope: ShortcutScope;
  mac: Chords;
  linux: Chords;
}

const both = (chords: Chords): Pick<ShortcutDef, 'mac' | 'linux'> => ({ mac: chords, linux: chords });

export const SHORTCUTS: readonly ShortcutDef[] = [
  { id: 'search', group: 'Global', label: 'Search', scope: 'global', ...both([['mod+k']]) },
  { id: 'quickSearch', group: 'Global', label: 'Quick search from any app', scope: 'system', ...both([['alt+shift+k']]) },
  {
    id: 'settings',
    group: 'Global',
    label: 'Settings',
    scope: 'global',
    mac: [['mod+,']],
    linux: [['super+,', 'ctrl+,']],
  },
  { id: 'shortcuts', group: 'Global', label: 'Shortcuts', scope: 'global', ...both([['mod+shift+s']]) },
  { id: 'sidebar', group: 'Global', label: 'Toggle sidebar', scope: 'global', ...both([['mod+b']]) },
  { id: 'newTicket', group: 'Global', label: 'New ticket', scope: 'global', ...both([['mod+n']]) },
  { id: 'newSubTicket', group: 'Global', label: 'New sub-ticket', scope: 'global', ...both([['mod+shift+n']]) },
  { id: 'newNote', group: 'Global', label: 'New note', scope: 'global', ...both([['mod+alt+n']]) },

  {
    id: 'nextRow',
    group: 'Navigate',
    label: 'Next / previous',
    scope: 'tree',
    ...both([
      ['j', 'down'],
      ['k', 'up'],
    ]),
  },
  {
    id: 'collapse',
    group: 'Navigate',
    label: 'Collapse / expand',
    scope: 'tree',
    mac: [['space']],
    linux: [['space']],
  },
  { id: 'focusDetail', group: 'Navigate', label: 'Open detail', scope: 'tree', mac: [['enter']], linux: [['enter']] },
  { id: 'nextGroup', group: 'Navigate', label: 'Next / previous status group', scope: 'item', ...both([['shift+j'], ['shift+k']]) },
  { id: 'nextProfile', group: 'Navigate', label: 'Next / previous profile', scope: 'global', ...both([['mod+shift+j'], ['mod+shift+k']]) },
  { id: 'extendSelection', group: 'Navigate', label: 'Select several', scope: 'tree', ...both([['shift+down'], ['shift+up']]) },
  { id: 'clearSelection', group: 'Navigate', label: 'Clear selection', scope: 'item', ...both([['esc']]) },

  { id: 'move', group: 'Move & organize', label: 'Move up / down', scope: 'item', ...both([['alt+up'], ['alt+down']]) },
  { id: 'nest', group: 'Move & organize', label: 'Nest under ticket above', scope: 'item', ...both([['alt+right', 'tab']]) },
  { id: 'unnest', group: 'Move & organize', label: 'Un-nest', scope: 'item', ...both([['alt+left', 'shift+tab']]) },
  { id: 'statusPicker', group: 'Move & organize', label: 'Status picker', scope: 'item', ...both([['s']]) },
  { id: 'setStatus', group: 'Move & organize', label: 'Set status directly', scope: 'item', ...both([['digit']]) },
  {
    id: 'stepStatus',
    group: 'Move & organize',
    label: 'Next / previous status',
    scope: 'item',
    ...both([['shift+right'], ['shift+left']]),
  },
  { id: 'typePicker', group: 'Move & organize', label: 'Type picker', scope: 'item', ...both([['t']]) },
  { id: 'tagPicker', group: 'Move & organize', label: 'Tags', scope: 'item', ...both([['l']]) },
  { id: 'profilePicker', group: 'Move & organize', label: 'Move to profile', scope: 'item', ...both([['m']]) },
  { id: 'pin', group: 'Move & organize', label: 'Pin', scope: 'item', ...both([['p']]) },

  { id: 'rename', group: 'Edit & open', label: 'Rename', scope: 'item', ...both([['r', 'f2']]) },
  { id: 'icon', group: 'Edit & open', label: 'Change icon', scope: 'item', ...both([['i']]) },
  { id: 'editNote', group: 'Edit & open', label: 'Edit note', scope: 'item', ...both([['e']]) },
  { id: 'saveNote', group: 'Edit & open', label: 'Save note', scope: 'local', ...both([['mod+enter']]) },
  { id: 'cancel', group: 'Edit & open', label: 'Cancel', scope: 'local', ...both([['esc']]) },
  { id: 'open', group: 'Edit & open', label: 'Open in browser', scope: 'item', ...both([['o']]) },
  { id: 'openAll', group: 'Edit & open', label: 'Open ticket + sub-tickets', scope: 'item', ...both([['shift+o']]) },
  { id: 'copyLink', group: 'Edit & open', label: 'Copy link', scope: 'item', ...both([['c']]) },
  { id: 'copyId', group: 'Edit & open', label: 'Copy ID', scope: 'item', ...both([['y']]) },
  {
    id: 'delete',
    group: 'Edit & open',
    label: 'Delete',
    scope: 'item',
    mac: [['backspace', '~delete']],
    linux: [['delete', '~backspace']],
  },
  { id: 'textSize', group: 'Edit & open', label: 'Note text size', scope: 'local', ...both([['mod+plus'], ['mod+minus'], ['mod+0']]) },
];

export function shortcutDef(id: ShortcutId): ShortcutDef {
  return SHORTCUTS.find((shortcut) => shortcut.id === id)!;
}

export function detectOs(agent: string, platform: string): Os {
  return /Mac|iPhone|iPad/i.test(`${platform} ${agent}`) ? 'mac' : 'linux';
}

export function currentOs(): Os {
  if (typeof navigator === 'undefined') return 'linux';
  return detectOs(navigator.userAgent, navigator.platform ?? '');
}

interface Chord {
  mod: boolean;
  ctrl: boolean;
  super: boolean;
  alt: boolean;
  shift: boolean;
  key: string;
  hidden: boolean;
}

function parseChord(text: string): Chord {
  const hidden = text.startsWith('~');
  const parts = (hidden ? text.slice(1) : text).split(/\+(?!$)/);
  const key = parts.pop()!;
  const has = (name: string) => parts.includes(name);
  return { mod: has('mod'), ctrl: has('ctrl'), super: has('super'), alt: has('alt'), shift: has('shift'), key, hidden };
}

/** A key as the chords name it. */
function keyName(event: KeyEventLike): string {
  // With ⌥ held, macOS types another character (⌥N is ˜), so the physical key says which one it is.
  const physical = event.altKey && event.code ? /^(?:Key|Digit)(.)$/.exec(event.code)?.[1] : undefined;
  if (physical) return physical.toLowerCase();
  switch (event.key) {
    case 'ArrowUp':
      return 'up';
    case 'ArrowDown':
      return 'down';
    case 'ArrowLeft':
      return 'left';
    case 'ArrowRight':
      return 'right';
    case 'Escape':
      return 'esc';
    case ' ':
      return 'space';
    case '=':
    case '+':
      return 'plus';
    case '-':
    case '_':
      return 'minus';
    default:
      return event.key.toLowerCase();
  }
}

/** Symbols are typed with Shift on some layouts (+, #, ?), so Shift does not tell chords apart. */
function ignoresShift(key: string): boolean {
  return key === 'plus' || key === 'minus' || (key.length === 1 && !/[a-z0-9]/.test(key));
}

export type KeyEventLike = Pick<KeyboardEvent, 'key' | 'code' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'>;

function matchesChord(event: KeyEventLike, chord: Chord, os: Os): boolean {
  const wantMeta = os === 'mac' ? chord.mod : chord.super;
  const wantCtrl = os === 'mac' ? chord.ctrl : chord.mod || chord.ctrl;
  if (event.metaKey !== wantMeta || event.ctrlKey !== wantCtrl || event.altKey !== chord.alt) return false;
  const key = keyName(event);
  if (chord.key === 'digit') return !event.shiftKey && /^[1-9]$/.test(key);
  if (key !== chord.key) return false;
  return ignoresShift(key) || event.shiftKey === chord.shift;
}

/** Where a key press happens, which decides which shortcuts may fire. */
export interface KeyContext {
  /** In a field, where letters are text. */
  typing: boolean;
  /** A menu, dialog or picker is open. */
  modal: boolean;
  /** The focus is in the sidebar tree or nowhere in particular. */
  inTree: boolean;
}

export interface ShortcutMatch {
  id: ShortcutId;
  /** Which of the "/" variants was pressed: 0 for the first, such as "next". */
  variant: number;
  /** The chord that matched, such as `tab`. */
  chord: string;
  /** For `setStatus`, the number pressed. */
  digit?: number;
}

/** The shortcut a key press is, for this system and place, if any. */
export function matchShortcut(event: KeyEventLike, os: Os, context: KeyContext): ShortcutMatch | null {
  for (const shortcut of SHORTCUTS) {
    if (shortcut.scope === 'local' || shortcut.scope === 'system') continue;
    if (shortcut.scope !== 'global' && (context.typing || context.modal)) continue;
    const variants = shortcut[os];
    for (let variant = 0; variant < variants.length; variant += 1) {
      for (const text of variants[variant]!) {
        const chord = parseChord(text);
        if (!matchesChord(event, chord, os)) continue;
        // Letters mean nothing else when not typing; arrows and Enter also move other controls.
        if (shortcut.scope === 'tree' && !context.inTree && !/^[a-z]$/.test(chord.key)) continue;
        return { id: shortcut.id, variant, chord: text, ...(chord.key === 'digit' ? { digit: Number(keyName(event)) } : {}) };
      }
    }
  }
  return null;
}

const GLYPHS: Record<Os, Record<string, string>> = {
  mac: { mod: '⌘', ctrl: '⌃', alt: '⌥', shift: '⇧', enter: '↵', backspace: '⌫', delete: '⌦', esc: 'Esc', tab: 'Tab', f2: 'F2', space: 'Space' },
  linux: {
    mod: 'Ctrl',
    ctrl: 'Ctrl',
    super: 'Super',
    alt: 'Alt',
    shift: 'Shift',
    enter: 'Enter',
    backspace: 'Backspace',
    delete: 'Delete',
    esc: 'Esc',
    tab: 'Tab',
    f2: 'F2',
    space: 'Space',
  },
};
const ARROWS: Record<string, string> = { up: '↑', down: '↓', left: '←', right: '→', plus: '+', minus: '−' };

/** The keys of a chord, one string per key cap: `['⌘', 'K']`. */
export function chordKeys(text: string, os: Os): string[] {
  const chord = parseChord(text);
  const glyphs = GLYPHS[os];
  const modifiers = (['mod', 'ctrl', 'super', 'alt', 'shift'] as const)
    .filter((name) => chord[name] && !(name === 'ctrl' && chord.mod))
    .map((name) => glyphs[name]!);
  if (chord.key === 'digit') return [...modifiers, '1–9'];
  const named = ARROWS[chord.key] ?? glyphs[chord.key];
  const shown =
    named ??
    (modifiers.length > 0
      ? chord.key.toUpperCase()
      : chord.key.length === 1 && /[a-z]/.test(chord.key)
        ? chord.key
        : chord.key.toUpperCase());
  return [...modifiers, shown];
}

/** What the Settings list shows of a shortcut: "/" variants of "or" alternatives of key caps. */
export function shortcutDisplay(id: ShortcutId, os: Os): string[][][] {
  return shortcutDef(id)[os].map((variant) => variant.filter((text) => !text.startsWith('~')).map((text) => chordKeys(text, os)));
}

/** The shortcut as one short text for a tooltip or hint: `⌘K`, `Ctrl+K`; the first alternative of each variant. */
export function shortcutText(id: ShortcutId, os: Os = currentOs()): string {
  const [first] = shortcutDisplay(id, os);
  const keys = first?.[0] ?? [];
  return os === 'mac' ? keys.join('') : keys.join('+');
}

/** Like `shortcutText`, for every variant: `⌘] ⌘[`. */
export function shortcutTextAll(id: ShortcutId, os: Os = currentOs()): string {
  return shortcutDisplay(id, os)
    .map((variant) => (os === 'mac' ? (variant[0] ?? []).join('') : (variant[0] ?? []).join('+')))
    .join(' ');
}

/** The key caps of the first alternative of the first variant: `['⌘', 'K']`. */
export function shortcutCaps(id: ShortcutId, os: Os = currentOs()): string[] {
  return shortcutDisplay(id, os)[0]?.[0] ?? [];
}

/** Like `shortcutText`, for one of the "/" variants. */
export function shortcutTextAt(id: ShortcutId, variant: number, os: Os = currentOs()): string {
  const keys = shortcutDisplay(id, os)[variant]?.[0] ?? [];
  return os === 'mac' ? keys.join('') : keys.join('+');
}
