/** Where a key works: the focused pane, or everywhere. */
export type Context = 'tree' | 'pins' | 'detail' | 'global';

export type Pane = Exclude<Context, 'global'>;

export interface KeyEntry {
  id: string;
  /** Normalized keys (see `eventKey`); the first one is shown first. */
  keys: string[];
  label: string;
  group: string;
  contexts: Context[];
  /** Shown in the footer while one of its contexts has focus. */
  footer?: boolean;
  /** Set to false for navigation keys, which are noise in the palette. */
  palette?: boolean;
  /** Footer-only wording, and the panes where the footer shows it (all of its contexts by default). */
  hint?: {
    keys?: string;
    label?: string;
    panes?: Pane[];
    /** How the footer words it while a lane header is selected; only entries with one show then. */
    lane?: { keys?: string; label?: string };
  };
}

const ITEM: Context[] = ['tree', 'pins', 'detail'];

/** The only list of actions and keys: the footer, the help and the palette read it. */
export const KEYMAP: readonly KeyEntry[] = [
  {
    id: 'down',
    keys: ['j', 'ArrowDown'],
    label: 'Move down',
    group: 'Move',
    contexts: ITEM,
    footer: true,
    hint: { keys: 'j/k', label: 'move' },
    palette: false,
  },
  {
    id: 'up',
    keys: ['k', 'ArrowUp'],
    label: 'Move up',
    group: 'Move',
    contexts: ITEM,
    palette: false,
  },
  {
    id: 'expand',
    keys: ['l', 'ArrowRight'],
    label: 'Expand, or go to first child',
    group: 'Move',
    contexts: ['tree'],
    footer: true,
    hint: { keys: 'h/l', label: 'fold' },
    palette: false,
  },
  {
    id: 'collapse',
    keys: ['h', 'ArrowLeft'],
    label: 'Collapse, or go to parent',
    group: 'Move',
    contexts: ['tree'],
    palette: false,
  },
  { id: 'first', keys: ['g'], label: 'Go to first', group: 'Move', contexts: ITEM, palette: false },
  { id: 'last', keys: ['G'], label: 'Go to last', group: 'Move', contexts: ITEM, palette: false },
  {
    id: 'nextPane',
    keys: ['Tab'],
    label: 'Next pane',
    group: 'Panes',
    contexts: ['global'],
    palette: false,
  },
  {
    id: 'pane1',
    keys: ['1'],
    label: 'Focus pinned',
    group: 'Panes',
    contexts: ['global'],
    palette: false,
  },
  {
    id: 'pane2',
    keys: ['2'],
    label: 'Focus tickets',
    group: 'Panes',
    contexts: ['global'],
    palette: false,
  },
  {
    id: 'pane3',
    keys: ['3'],
    label: 'Focus detail',
    group: 'Panes',
    contexts: ['global'],
    palette: false,
  },
  {
    id: 'togglePins',
    keys: ['mod+\\'],
    label: 'Show or hide pinned',
    group: 'Panes',
    contexts: ['global'],
  },
  {
    id: 'enter',
    keys: ['Enter'],
    label: 'Open detail, jump, or edit note',
    group: 'Panes',
    contexts: ITEM,
    footer: true,
    hint: { keys: '⏎', label: 'open', lane: { keys: '⏎/h/l', label: 'fold' } },
  },
  {
    id: 'escape',
    keys: ['Escape'],
    label: 'Close, clear filter, or go back',
    group: 'Panes',
    contexts: ITEM,
    footer: true,
    hint: { label: 'back', panes: ['detail'] },
  },

  {
    id: 'open',
    keys: ['o'],
    label: 'Open link in browser',
    group: 'Item',
    contexts: ITEM,
    footer: true,
    hint: { label: 'open link' },
  },
  {
    id: 'status',
    keys: ['s'],
    label: 'Set status',
    group: 'Item',
    contexts: ITEM,
    footer: true,
    hint: { label: 'status', panes: ['tree', 'detail'] },
  },
  { id: 'statusPrev', keys: ['<'], label: 'Previous status', group: 'Item', contexts: ITEM },
  { id: 'statusNext', keys: ['>'], label: 'Next status', group: 'Item', contexts: ITEM },
  {
    id: 'tags',
    keys: ['t'],
    label: 'Edit tags',
    group: 'Item',
    contexts: ITEM,
    footer: true,
    hint: { label: 'tags', panes: ['detail'] },
  },
  { id: 'kind', keys: ['T'], label: 'Change type', group: 'Item', contexts: ITEM },
  { id: 'icon', keys: ['i'], label: 'Change icon', group: 'Item', contexts: ITEM },
  {
    id: 'editNote',
    keys: ['e'],
    label: 'Edit note',
    group: 'Item',
    contexts: ITEM,
    footer: true,
    hint: { label: 'edit note', panes: ['detail'] },
  },
  { id: 'rename', keys: ['r'], label: 'Rename', group: 'Item', contexts: ITEM },
  {
    id: 'link',
    keys: ['L'],
    label: 'Edit link',
    group: 'Item',
    contexts: ITEM,
    footer: true,
    hint: { label: 'link', panes: ['detail'] },
  },
  { id: 'key', keys: ['K'], label: 'Edit key', group: 'Item', contexts: ITEM },
  { id: 'copy', keys: ['y'], label: 'Copy link', group: 'Item', contexts: ITEM },
  {
    id: 'pin',
    keys: ['p'],
    label: 'Pin or unpin',
    group: 'Item',
    contexts: ITEM,
    footer: true,
    hint: { label: 'unpin', panes: ['pins'] },
  },
  { id: 'move', keys: ['m'], label: 'Move to…', group: 'Item', contexts: ITEM },
  { id: 'delete', keys: ['d'], label: 'Delete', group: 'Item', contexts: ITEM },

  {
    id: 'add',
    keys: ['a'],
    label: 'Add ticket or note beside',
    group: 'Create',
    contexts: ['tree', 'detail'],
    footer: true,
    hint: { label: 'add', panes: ['tree'], lane: { label: 'add here' } },
  },
  {
    id: 'addChild',
    keys: ['A'],
    label: 'Add sub-ticket',
    group: 'Create',
    contexts: ['tree', 'detail'],
    footer: true,
    hint: { label: 'sub-ticket', panes: ['tree'] },
  },
  {
    id: 'newStatus',
    keys: ['S'],
    label: 'New status',
    group: 'Create',
    contexts: ['tree', 'detail'],
  },
  { id: 'newNote', keys: ['n'], label: 'New note', group: 'Create', contexts: ['tree', 'detail'] },
  { id: 'undo', keys: ['u'], label: 'Undo', group: 'Create', contexts: ['global'] },

  { id: 'filter', keys: ['/'], label: 'Filter', group: 'Find', contexts: ['tree'], footer: true },
  {
    id: 'palette',
    keys: ['mod+k', ':'],
    label: 'Command palette',
    group: 'Find',
    contexts: ['global'],
  },
  {
    id: 'prevProfile',
    keys: ['['],
    label: 'Previous profile',
    group: 'Find',
    contexts: ['global'],
  },
  { id: 'nextProfile', keys: [']'], label: 'Next profile', group: 'Find', contexts: ['global'] },
  { id: 'settings', keys: [','], label: 'Settings', group: 'App', contexts: ['global'] },
  {
    id: 'help',
    keys: ['?'],
    label: 'Help',
    group: 'App',
    contexts: ['global'],
    footer: true,
    hint: { lane: {} },
  },
];

export type ActionId = (typeof KEYMAP)[number]['id'];

const SHOWN: Record<string, string> = {
  ArrowDown: '↓',
  ArrowUp: '↑',
  ArrowLeft: '←',
  ArrowRight: '→',
  Enter: '⏎',
  Escape: 'Esc',
  ' ': 'Space',
};

/** A key as shown to people: `mod+k` is ⌘K. */
export function showKey(key: string): string {
  if (key.startsWith('mod+')) return `⌘${key.slice(4).toUpperCase()}`;
  return SHOWN[key] ?? key;
}

/** All the keys of an action, as shown: `j · ↓`. */
export function showKeys(entry: Pick<KeyEntry, 'keys'>): string {
  return entry.keys.map(showKey).join(' · ');
}

/**
 * The normalized name of a key press, or null when it is not one the map
 * can name (Alt combinations, ⌘ with Shift, bare modifiers).
 */
export function eventKey(
  event: Pick<KeyboardEvent, 'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'>,
): string | null {
  if (event.altKey || ['Shift', 'Control', 'Alt', 'Meta'].includes(event.key)) return null;
  if (event.metaKey || event.ctrlKey) {
    return event.shiftKey || event.key.length !== 1 ? null : `mod+${event.key.toLowerCase()}`;
  }
  return event.key;
}

export function findEntry(id: string): KeyEntry | undefined {
  return KEYMAP.find((entry) => entry.id === id);
}

/** The action a key triggers while `pane` has focus. */
export function entryFor(key: string, pane: Pane): KeyEntry | undefined {
  return KEYMAP.find(
    (entry) =>
      entry.keys.includes(key) &&
      (entry.contexts.includes(pane) || entry.contexts.includes('global')),
  );
}

/** What the footer shows while `pane` has focus. */
export function footerFor(
  pane: Pane,
  onLane: boolean,
): { entry: KeyEntry; keys: string; label: string }[] {
  if (onLane && pane === 'tree') {
    return KEYMAP.filter((entry) => entry.footer && entry.hint?.lane).map((entry) => ({
      entry,
      keys: entry.hint?.lane?.keys ?? entry.hint?.keys ?? showKey(entry.keys[0]!),
      label: entry.hint?.lane?.label ?? entry.hint?.label ?? entry.label.toLowerCase(),
    }));
  }
  return KEYMAP.filter(
    (entry) =>
      entry.footer &&
      (entry.hint?.panes ?? entry.contexts).some(
        (context) => context === pane || context === 'global',
      ) &&
      (entry.contexts.includes(pane) || entry.contexts.includes('global')),
  ).map((entry) => ({
    entry,
    keys: entry.hint?.keys ?? showKey(entry.keys[0]!),
    label: entry.hint?.label ?? entry.label.toLowerCase(),
  }));
}

/** Footer hints from the most to the least worth keeping when the window is narrow; `help` is always kept. */
const HINT_PRIORITY = [
  'enter',
  'add',
  'status',
  'escape',
  'filter',
  'addChild',
  'tags',
  'editNote',
  'link',
  'pin',
  'open',
  'expand',
  'down',
];

export type Hint = ReturnType<typeof footerFor>[number];

/** What the footer needs of a hint: its action, the keys shown and the wording. */
interface HintLike {
  entry: { id: string };
  keys: string;
  label: string;
}

/** Cells a hint takes: `keys label`. */
const hintWidth = (hint: HintLike) => [...hint.keys].length + 1 + [...hint.label].length;
const HINT_GAP = 2;

/** The hints that fit in `width` cells, in their usual order, dropping the lowest priority first and keeping `help` last. */
export function fitHints<T extends HintLike>(hints: T[], width: number): T[] {
  const rank = (hint: T) => {
    const at = HINT_PRIORITY.indexOf(hint.entry.id);
    return at < 0 ? HINT_PRIORITY.length : at;
  };
  const help = hints.find((hint) => hint.entry.id === 'help');
  const others = hints.filter((hint) => hint !== help);
  const kept = new Set<T>();
  let used = help ? hintWidth(help) : 0;
  for (const hint of [...others].sort((a, b) => rank(a) - rank(b))) {
    const next = used + hintWidth(hint) + (used > 0 ? HINT_GAP : 0);
    if (next > width) break;
    used = next;
    kept.add(hint);
  }
  return [...others.filter((hint) => kept.has(hint)), ...(help ? [help] : [])];
}

export const SETTINGS_SECTIONS = [
  { id: 'theme', title: 'Theme' },
  { id: 'statuses', title: 'Statuses' },
  { id: 'tags', title: 'Tags' },
  { id: 'profiles', title: 'Profiles' },
  { id: 'data', title: 'Data file' },
  { id: 'import', title: 'Import' },
] as const;

export type SectionId = (typeof SETTINGS_SECTIONS)[number]['id'];

/** Where a Settings key works: the sections pane, or the content of one section. */
export type SettingsScope = 'sections' | SectionId;

export interface SettingsEntry {
  id: string;
  keys: string[];
  label: string;
  group: string;
  scopes: SettingsScope[];
  /** Shown in the Settings footer. */
  footer: boolean;
  /** Footer wording, and the scopes where the footer shows it (all of its scopes by default). */
  hint?: { keys?: string; label?: string; scopes?: SettingsScope[] };
}

const CONTENT: SettingsScope[] = SETTINGS_SECTIONS.map((section) => section.id);
const EVERYWHERE: SettingsScope[] = ['sections', ...CONTENT];
const EDITABLE: SettingsScope[] = ['statuses', 'tags', 'profiles'];

/** Keys of the Settings panel; its footer and help are derived from this list. */
export const SETTINGS_KEYMAP: readonly SettingsEntry[] = [
  {
    id: 'down',
    keys: ['j', 'ArrowDown'],
    label: 'Move down',
    group: 'Move',
    scopes: EVERYWHERE,
    footer: true,
    hint: { keys: 'j/k', label: 'move' },
  },
  {
    id: 'up',
    keys: ['k', 'ArrowUp'],
    label: 'Move up',
    group: 'Move',
    scopes: EVERYWHERE,
    footer: false,
  },
  {
    id: 'first',
    keys: ['g'],
    label: 'Go to first',
    group: 'Move',
    scopes: EVERYWHERE,
    footer: false,
  },
  {
    id: 'last',
    keys: ['G'],
    label: 'Go to last',
    group: 'Move',
    scopes: EVERYWHERE,
    footer: false,
  },
  {
    id: 'jump',
    keys: SETTINGS_SECTIONS.map((_, index) => String(index + 1)),
    label: 'Jump to a section',
    group: 'Move',
    scopes: EVERYWHERE,
    footer: true,
    hint: { keys: `1–${SETTINGS_SECTIONS.length}`, label: 'section', scopes: ['sections'] },
  },
  {
    id: 'open',
    keys: ['Enter', 'l', 'ArrowRight'],
    label: 'Go to the section',
    group: 'Move',
    scopes: ['sections'],
    footer: true,
    hint: { keys: '⏎/l', label: 'open' },
  },
  {
    id: 'back',
    keys: ['h', 'ArrowLeft', 'Escape'],
    label: 'Back to the sections',
    group: 'Move',
    scopes: CONTENT,
    footer: true,
    hint: { keys: 'h/Esc', label: 'back' },
  },
  {
    id: 'close',
    keys: ['Escape'],
    label: 'Close settings',
    group: 'Move',
    scopes: ['sections'],
    footer: true,
    hint: { keys: 'Esc', label: 'close' },
  },
  {
    id: 'apply',
    keys: ['Enter', ' '],
    label: 'Apply the theme',
    group: 'Theme',
    scopes: ['theme'],
    footer: true,
    hint: { keys: '⏎', label: 'apply' },
  },
  {
    id: 'rename',
    keys: ['Enter', 'r'],
    label: 'Rename',
    group: 'Rows',
    scopes: EDITABLE,
    footer: true,
    hint: { keys: '⏎/r', label: 'rename' },
  },
  {
    id: 'add',
    keys: ['a'],
    label: 'Add after the selected row',
    group: 'Rows',
    scopes: EDITABLE,
    footer: true,
    hint: { label: 'add' },
  },
  {
    id: 'delete',
    keys: ['d'],
    label: 'Delete',
    group: 'Rows',
    scopes: EDITABLE,
    footer: true,
    hint: { label: 'delete' },
  },
  {
    id: 'moveDown',
    keys: ['J'],
    label: 'Move the row down',
    group: 'Rows',
    scopes: ['statuses', 'profiles'],
    footer: true,
    hint: { keys: 'J/K', label: 'reorder' },
  },
  {
    id: 'moveUp',
    keys: ['K'],
    label: 'Move the row up',
    group: 'Rows',
    scopes: ['statuses', 'profiles'],
    footer: false,
  },
  {
    id: 'color',
    keys: ['c'],
    label: 'Change color',
    group: 'Rows',
    scopes: EDITABLE,
    footer: true,
    hint: { label: 'color' },
  },
  {
    id: 'browser',
    keys: ['b'],
    label: 'Choose the browser',
    group: 'Rows',
    scopes: ['profiles'],
    footer: true,
    hint: { label: 'browser' },
  },
  {
    id: 'reveal',
    keys: ['o'],
    label: 'Show the data file in its folder',
    group: 'Data file',
    scopes: ['data'],
    footer: true,
    hint: { label: 'show' },
  },
  {
    id: 'move',
    keys: ['m'],
    label: 'Move the data to another folder…',
    group: 'Data file',
    scopes: ['data'],
    footer: true,
    hint: { label: 'move' },
  },
  {
    id: 'run',
    keys: ['Enter'],
    label: 'Run the selected action',
    group: 'Data file',
    scopes: ['data'],
    footer: true,
    hint: { keys: '⏎', label: 'run' },
  },
  {
    id: 'choose',
    keys: ['Enter'],
    label: 'Choose a data file to import…',
    group: 'Import',
    scopes: ['import'],
    footer: true,
    hint: { keys: '⏎', label: 'choose file' },
  },
  {
    id: 'help',
    keys: ['?'],
    label: 'Help',
    group: 'App',
    scopes: EVERYWHERE,
    footer: true,
    hint: { label: 'help' },
  },
];

/** The Settings action a key triggers in `scope`. */
export function settingsEntryFor(key: string, scope: SettingsScope): SettingsEntry | undefined {
  return SETTINGS_KEYMAP.find((entry) => entry.keys.includes(key) && entry.scopes.includes(scope));
}

/** What the Settings footer shows in `scope`. */
export function settingsFooterFor(scope: SettingsScope) {
  return SETTINGS_KEYMAP.filter(
    (entry) => entry.footer && (entry.hint?.scopes ?? entry.scopes).includes(scope),
  ).map((entry) => ({
    entry,
    keys: entry.hint?.keys ?? showKey(entry.keys[0]!),
    label: entry.hint?.label ?? entry.label.toLowerCase(),
  }));
}
