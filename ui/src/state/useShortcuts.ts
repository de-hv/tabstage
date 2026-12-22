import { type RefObject, useEffect } from 'react';

import { type ShortcutId, type ShortcutMatch, currentOs, matchShortcut } from '../lib/shortcuts';

/** What a handler is told; returning `false` says nothing was done, so the key keeps its usual meaning. */
export type ShortcutHandler = (match: ShortcutMatch & { event: KeyboardEvent }) => boolean | void;
export type ShortcutHandlers = Partial<Record<ShortcutId, ShortcutHandler>>;

const MODAL = '[role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"]';

function isTyping(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName);
}

function inTree(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return true;
  if (target === document.body || target === document.documentElement) return true;
  return target.closest('[role="treeitem"]') !== null && target.matches('.tree-row__name, .lane__toggle');
}

/**
 * Listens for the registry's shortcuts on the whole window, ahead of the
 * elements, and runs the handler of the one pressed.
 */
export function useShortcuts(latest: RefObject<ShortcutHandlers>) {
  useEffect(() => {
    const os = currentOs();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing) return;
      const match = matchShortcut(event, os, {
        typing: isTyping(event.target),
        modal: document.querySelector(MODAL) !== null,
        inTree: inTree(event.target),
      });
      const handler = match && latest.current[match.id];
      if (!match || !handler) return;
      if (handler({ ...match, event }) === false) return;
      event.preventDefault();
      event.stopPropagation();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [latest]);
}
