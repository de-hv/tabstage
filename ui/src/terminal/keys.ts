/** The parts of a KeyboardEvent the mapping looks at. */
export interface KeyLike {
  key: string;
  metaKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
}

/**
 * What to do with a key press:
 * - `send`: write `data` to the TUI instead of letting xterm handle it.
 * - `copy`: copy the terminal selection (if any).
 * - `native`: leave it to the app menu / webview (xterm ignores it).
 * - `pass`: xterm handles it as usual.
 */
export type KeyAction =
  | { kind: 'send'; data: string }
  | { kind: 'copy' }
  | { kind: 'native' }
  | { kind: 'pass' };

const SEND: Record<string, string> = {
  k: '\x0b', // ⌘K → Ctrl+K, the palette
  ',': ',', // ⌘, → settings
  Enter: '\x1b\r', // ⌘Enter → Alt+Enter, save the note
  s: '\x13', // ⌘S → Ctrl+S
};

export function mapKey(event: KeyLike): KeyAction {
  if (!event.metaKey || event.ctrlKey || event.altKey) return { kind: 'pass' };
  const key = event.key.toLowerCase();
  if (key === 'q' || key === 'w') return { kind: 'native' };
  if (key === 'c') return { kind: 'copy' };
  if (key === 'v') return { kind: 'pass' };
  const data = SEND[key === 'enter' ? 'Enter' : key];
  return data === undefined || event.shiftKey ? { kind: 'pass' } : { kind: 'send', data };
}
