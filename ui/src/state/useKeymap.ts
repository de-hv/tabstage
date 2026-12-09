import { useEffect, useRef } from 'react';

import { type Pane, entryFor, eventKey } from '../lib/keymap';

export type Handlers = Partial<Record<string, () => void>>;

/** Whether keys go to a text field instead of the keymap. */
export function isTyping(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName);
}

interface Options {
  pane: Pane;
  /** False while a popup or panel is open: it reads its own keys. */
  enabled: boolean;
  handlers: Handlers;
}

/**
 * Runs the action of the key pressed, for the focused pane. Typing in a
 * field and open popups are left alone; a field handles its own Esc and ⌘⏎.
 */
export function useKeymap({ pane, enabled, handlers }: Options) {
  const latest = useRef({ pane, enabled, handlers });
  latest.current = { pane, enabled, handlers };

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const current = latest.current;
      if (!current.enabled || event.defaultPrevented || isTyping(event.target)) return;
      const key = eventKey(event);
      if (!key) return;
      const entry = entryFor(key, current.pane);
      const run = entry && current.handlers[entry.id];
      if (!run) return;
      event.preventDefault();
      run();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);
}
