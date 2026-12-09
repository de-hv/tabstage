import type { Note, Profile, Status, Ticket, TicketKind, Uuid, Workspace } from '../api/types';
import { allowedChildren } from './ticketKinds';
import { lanes, tagsOf } from './workspace';

export type Row =
  | {
      type: 'lane';
      id: string;
      /** `null` for "No status". */
      status: Status | null;
      /** Top-level tickets in the lane. */
      count: number;
      expanded: boolean;
    }
  | {
      type: 'ticket';
      id: Uuid;
      ticket: Ticket;
      parent: Ticket | null;
      depth: number;
      hasChildren: boolean;
      expanded: boolean;
      /** The lane the ticket is in, at any depth. */
      lane: string;
      /** Whether the status is worth saying: the lane says it for top-level tickets. */
      showStatus: boolean;
    }
  | { type: 'separator' }
  | { type: 'note'; id: Uuid; note: Note };

export type ItemRow = Exclude<Row, { type: 'separator' }>;

/** The id of a profile's lane for a status (`null`: no status), also its key in the tree state. */
export function laneId(profile: Uuid, status: Uuid | null): string {
  return `lane:${profile}:${status ?? 'none'}`;
}

/** What the tree pane lists for a profile: status lanes of tickets by nesting, then notes. */
export function buildRows(
  workspace: Workspace,
  profile: Profile,
  isExpanded: (id: Uuid) => boolean,
  filter: string,
): Row[] {
  const needle = filter.trim().toLowerCase();
  const matches = (ticket: Ticket) =>
    ticket.title.toLowerCase().includes(needle) ||
    (ticket.key ?? '').toLowerCase().includes(needle) ||
    tagsOf(workspace, ticket).some((tag) => tag.name.toLowerCase().includes(needle));
  // Ancestors of a match stay, expanded, so the match can be seen in place.
  const keeps = (ticket: Ticket): boolean => matches(ticket) || (ticket.children ?? []).some(keeps);

  const rows: Row[] = [];
  const walk = (tickets: Ticket[], parent: Ticket | null, depth: number, lane: string) => {
    for (const ticket of tickets) {
      if (needle && !keeps(ticket)) continue;
      const children = ticket.children ?? [];
      const shown = needle ? children.filter(keeps) : children;
      const expanded = needle ? shown.length > 0 : isExpanded(ticket.id);
      rows.push({
        type: 'ticket',
        id: ticket.id,
        ticket,
        parent,
        depth,
        hasChildren: children.length > 0,
        expanded,
        lane,
        showStatus: parent !== null && (parent.status ?? null) !== (ticket.status ?? null),
      });
      if (expanded) walk(children, ticket, depth + 1, lane);
    }
  };
  for (const { status, tickets } of lanes(workspace, profile)) {
    const shown = needle ? tickets.filter(keeps) : tickets;
    if (shown.length === 0) continue;
    const id = laneId(profile.id, status?.id ?? null);
    const expanded = needle ? true : isExpanded(id);
    rows.push({ type: 'lane', id, status, count: shown.length, expanded });
    if (expanded) walk(shown, null, 1, id);
  }

  const notes = needle
    ? profile.notes.filter((note) => note.title.toLowerCase().includes(needle))
    : profile.notes;
  if (notes.length > 0) {
    rows.push({ type: 'separator' });
    for (const note of notes) rows.push({ type: 'note', id: note.id, note });
  }
  return rows;
}

export function itemRows(rows: Row[]): ItemRow[] {
  return rows.filter((row): row is ItemRow => row.type !== 'separator');
}

/** The ids of a ticket's ancestors, nearest last, or null when the ticket is not in the profile. */
export function ancestorsOf(profile: Profile, id: Uuid): Uuid[] | null {
  const walk = (tickets: Ticket[], path: Uuid[]): Uuid[] | null => {
    for (const ticket of tickets) {
      if (ticket.id === id) return path;
      const found = walk(ticket.children ?? [], [...path, ticket.id]);
      if (found) return found;
    }
    return null;
  };
  return walk(profile.tickets, []);
}

/** Whether `parent` may hold `ticket` and everything under it. */
export function canHold(parent: TicketKind | undefined, ticket: Ticket): boolean {
  if (!allowedChildren(parent).includes(ticket.kind ?? 'story')) return false;
  return (ticket.children ?? []).every((child) => canHold(ticket.kind, child));
}

/** Whether a ticket of `kind` would still hold the sub-tickets it has. */
export function canBecome(kind: TicketKind, ticket: Ticket): boolean {
  return (ticket.children ?? []).every((child) => canHold(kind, child));
}

export function countDescendants(ticket: Ticket): number {
  return (ticket.children ?? []).reduce((total, child) => total + 1 + countDescendants(child), 0);
}

/** How many direct sub-tickets are done: those in the last status of the workflow. */
export function doneCount(workspace: Workspace, ticket: Ticket): number {
  const done = workspace.statuses.at(-1);
  return done ? (ticket.children ?? []).filter((child) => child.status === done.id).length : 0;
}

export function isDone(workspace: Workspace, status: Status | undefined): boolean {
  return status !== undefined && workspace.statuses.at(-1)?.id === status.id;
}

export function descendantIds(ticket: Ticket): Uuid[] {
  return (ticket.children ?? []).flatMap((child) => [child.id, ...descendantIds(child)]);
}
