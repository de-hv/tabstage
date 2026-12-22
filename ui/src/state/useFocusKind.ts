import { useEffect, useState } from 'react';

/** What has the keyboard focus, when it is somewhere text is typed. */
export type FocusKind = 'note' | 'field' | null;

const NON_TEXT_INPUTS = new Set(['checkbox', 'radio', 'button', 'submit', 'reset', 'color', 'range', 'file', 'image']);

function kindOf(target: EventTarget | null): FocusKind {
  if (!(target instanceof HTMLElement)) return null;
  if (target instanceof HTMLTextAreaElement) return target.classList.contains('note__editor') ? 'note' : 'field';
  if (target instanceof HTMLInputElement) return NON_TEXT_INPUTS.has(target.type) ? null : 'field';
  return target.isContentEditable ? 'field' : null;
}

/** Tracks where text is being typed, so the status line shows the keys for typing. */
export function useFocusKind(): FocusKind {
  const [kind, setKind] = useState<FocusKind>(() => kindOf(document.activeElement));
  useEffect(() => {
    const onIn = (event: FocusEvent) => setKind(kindOf(event.target));
    const onOut = (event: FocusEvent) => setKind(kindOf(event.relatedTarget));
    // A focused field that is taken out of the page (a form closed with Esc) fires no focusout.
    const removed = new MutationObserver(() => setKind(kindOf(document.activeElement)));
    removed.observe(document.body, { childList: true, subtree: true });
    document.addEventListener('focusin', onIn);
    document.addEventListener('focusout', onOut);
    return () => {
      removed.disconnect();
      document.removeEventListener('focusin', onIn);
      document.removeEventListener('focusout', onOut);
    };
  }, []);
  return kind;
}
