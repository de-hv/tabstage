import type { Note, Ticket, TicketKind, TicketPlace, Workspace } from '../api/types';
import { profileColor } from '../lib/profileColors';
import { KIND_GLYPH, TICKET_KINDS, allowedChildren } from '../lib/ticketKinds';
import { canBecome, canHold } from '../lib/tree';
import { allTickets, findStatus, sortedTags } from '../lib/workspace';
import { type ListItem, ListPopup } from './Popup';

const NONE = '__none';
const NEW = '__new';

/** Digits 1 to 9 for the first nine items; the rest are reached with j/k. */
const digit = (index: number) => (index < 9 ? String(index + 1) : undefined);

interface StatusProps {
  workspace: Workspace;
  ticket: Ticket;
  onPick: (status: string | null) => void;
  onNew: () => void;
  onClose: () => void;
}

export function StatusPopup({ workspace, ticket, onPick, onNew, onClose }: StatusProps) {
  const current = findStatus(workspace, ticket.status);
  const items: ListItem[] = [
    ...workspace.statuses.map((status, index) => ({
      id: status.id,
      key: digit(index),
      label: <span style={{ color: profileColor(status.color) }}>{status.name}</span>,
      current: status.id === current?.id,
    })),
    {
      id: NONE,
      key: '0',
      label: <span className="dim">none</span>,
      current: !current,
    },
    { id: NEW, key: 'n', label: <span className="dim">+ new status…</span> },
  ];
  return (
    <ListPopup
      title="status"
      items={items}
      initial={Math.max(
        0,
        items.findIndex((item) => item.current),
      )}
      onChoose={(id) => (id === NEW ? onNew() : onPick(id === NONE ? null : id))}
      onClose={onClose}
      hint="j/k · 1–9 set · 0 clear · n new · Esc"
    />
  );
}

interface TagsProps {
  workspace: Workspace;
  ticket: Ticket;
  onToggle: (tag: string, on: boolean) => void;
  onNew: () => void;
  onClose: () => void;
}

export function TagsPopup({ workspace, ticket, onToggle, onNew, onClose }: TagsProps) {
  const tags = sortedTags(workspace);
  const has = new Set(ticket.tags ?? []);
  const items: ListItem[] = [
    ...tags.map((tag, index) => ({
      id: tag.id,
      key: digit(index),
      checked: has.has(tag.id),
      label: <span style={{ color: profileColor(tag.color) }}>#{tag.name}</span>,
    })),
    { id: NEW, key: 'n', label: <span className="dim">new tag…</span> },
  ];
  return (
    <ListPopup
      title="tags"
      items={items}
      onChoose={(id) => (id === NEW ? onNew() : onToggle(id, !has.has(id)))}
      onEnter={onClose}
      spaceChooses
      onClose={onClose}
      hint="1–9 toggle · n new · Enter close"
    />
  );
}

interface KindProps {
  ticket: Ticket;
  /** The kind of the ticket this one is under, or none at the top. */
  parentKind: TicketKind | undefined;
  hasParent: boolean;
  onPick: (kind: TicketKind) => void;
  onClose: () => void;
}

/** Only the kinds the parent can hold and that can still hold the sub-tickets it has. */
export function KindPopup({ ticket, parentKind, hasParent, onPick, onClose }: KindProps) {
  const kinds = TICKET_KINDS.filter(
    ({ kind }) =>
      (!hasParent || allowedChildren(parentKind).includes(kind)) && canBecome(kind, ticket),
  );
  const current = ticket.kind ?? 'story';
  const items: ListItem[] = kinds.map(({ kind, label }, index) => ({
    id: kind,
    key: digit(index),
    current: kind === current,
    label: (
      <>
        <span style={{ color: KIND_GLYPH[kind].color }}>{KIND_GLYPH[kind].glyph}</span>{' '}
        {label.toLowerCase()}
      </>
    ),
  }));
  return (
    <ListPopup
      title="type"
      items={items}
      initial={Math.max(
        0,
        items.findIndex((item) => item.current),
      )}
      onChoose={(id) => onPick(id as TicketKind)}
      onClose={onClose}
      hint="j/k move · 1–9 set · Esc close"
    />
  );
}

export interface Destination {
  place: TicketPlace;
  /** Position at the end of the destination. */
  index: number;
}

interface MoveProps {
  workspace: Workspace;
  /** What moves: a ticket, or a note. */
  item: { kind: 'ticket'; ticket: Ticket } | { kind: 'note'; note: Note };
  onPick: (place: TicketPlace) => void;
  onClose: () => void;
}

const placeId = (place: TicketPlace) =>
  'profile' in place ? `p:${place.profile}` : `t:${place.ticket}`;

/** Profiles, and for a ticket also the tickets that can hold it. */
export function MovePopup({ workspace, item, onPick, onClose }: MoveProps) {
  const places: {
    id: string;
    place: TicketPlace;
    label: string;
    depth: number;
  }[] = [];
  if (item.kind === 'note') {
    for (const profile of workspace.profiles)
      places.push({
        id: placeId({ profile: profile.id }),
        place: { profile: profile.id },
        label: profile.name,
        depth: 0,
      });
  } else {
    const moving = item.ticket;
    const inside = new Set([moving.id, ...collect(moving)]);
    for (const profile of workspace.profiles) {
      places.push({
        id: placeId({ profile: profile.id }),
        place: { profile: profile.id },
        label: profile.name,
        depth: 0,
      });
      for (const ref of allTickets(workspace)) {
        if (
          ref.profile.id !== profile.id ||
          inside.has(ref.ticket.id) ||
          !canHold(ref.ticket.kind, moving)
        )
          continue;
        places.push({
          id: placeId({ ticket: ref.ticket.id }),
          place: { ticket: ref.ticket.id },
          label: `${ref.ticket.key ? `${ref.ticket.key} ` : ''}${ref.ticket.title}`,
          depth: 1,
        });
      }
    }
  }
  const items: ListItem[] = places.map((entry, index) => ({
    id: entry.id,
    key: digit(index),
    label: entry.depth ? <span>↳ {entry.label}</span> : entry.label,
  }));
  return (
    <ListPopup
      title="move to"
      items={items}
      onChoose={(id) => {
        const found = places.find((entry) => entry.id === id);
        if (found) onPick(found.place);
      }}
      onClose={onClose}
      hint="1–9 move · Esc close"
    />
  );
}

function collect(ticket: Ticket): string[] {
  return (ticket.children ?? []).flatMap((child) => [child.id, ...collect(child)]);
}
