import type { Icon, Status, TicketKind } from '../api/types';
import { profileColor } from '../lib/profileColors';
import { KIND_GLYPH } from '../lib/ticketKinds';
import { ItemIcon } from './ItemIcon';

interface GlyphProps {
  kind: TicketKind | 'note';
  icon: Icon | undefined;
}

/** The kind's glyph in its color, or the custom icon when the item has one. */
export function Glyph({ kind, icon }: GlyphProps) {
  if (icon) {
    return (
      <span className="row__glyph">
        <ItemIcon icon={icon} kind={kind === 'note' ? 'note' : kind} />
      </span>
    );
  }
  if (kind === 'note') return <span className="row__glyph row__glyph--note">≡</span>;
  const { glyph, color } = KIND_GLYPH[kind];
  return (
    <span className="row__glyph" style={{ color }} aria-label={kind}>
      {glyph}
    </span>
  );
}

/** A status's name in a column `width` cells wide, colored; its name is also its accessible text. */
export function StatusWord({ status, width }: { status: Status | undefined; width: number }) {
  return (
    <span
      className="row__status"
      style={{
        width: `${width}ch`,
        ...(status ? { color: profileColor(status.color) } : {}),
      }}
    >
      {status?.name ?? ''}
    </span>
  );
}
