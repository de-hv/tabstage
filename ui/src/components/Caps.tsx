import { type ShortcutId, shortcutCaps } from '../lib/shortcuts';

/** The keys of a shortcut as key caps, for this system. */
export function Caps({ id }: { id: ShortcutId }) {
  return (
    <>
      {shortcutCaps(id).map((cap) => (
        <kbd key={cap}>{cap}</kbd>
      ))}
    </>
  );
}
