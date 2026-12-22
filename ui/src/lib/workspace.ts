import type { Color, Note, Profile, Status, Tag, Target, Ticket, Uuid, Workspace } from '../api/types';

export function findProfile(workspace: Workspace, id: Uuid): Profile | undefined {
  return workspace.profiles.find((profile) => profile.id === id);
}

/** A ticket or sub-ticket with its profile and, for a sub-ticket, its parent. */
export interface TicketRef {
  profile: Profile;
  parent?: Ticket;
  ticket: Ticket;
}

export function findTicket(workspace: Workspace, id: Uuid): TicketRef | null {
  for (const profile of workspace.profiles) {
    for (const ticket of profile.tickets) {
      if (ticket.id === id) return { profile, ticket };
      const child = ticket.children?.find((candidate) => candidate.id === id);
      if (child) return { profile, parent: ticket, ticket: child };
    }
  }
  return null;
}

export function findNote(workspace: Workspace, id: Uuid): { profile: Profile; note: Note } | null {
  for (const profile of workspace.profiles) {
    const note = profile.notes.find((candidate) => candidate.id === id);
    if (note) return { profile, note };
  }
  return null;
}

export function findStatus(workspace: Workspace, id: Uuid | undefined | null): Status | undefined {
  return id ? workspace.statuses.find((status) => status.id === id) : undefined;
}

/** The workspace's tags, alphabetical: tags have no order of their own. */
export function sortedTags(workspace: Workspace): Tag[] {
  return [...(workspace.tags ?? [])].sort((a, b) => a.name.localeCompare(b.name));
}

/** The tags a ticket has, in the ticket's order. Ids that no longer exist are skipped. */
export function tagsOf(workspace: Workspace, ticket: Ticket): Tag[] {
  const known = new Map((workspace.tags ?? []).map((tag) => [tag.id, tag]));
  return (ticket.tags ?? []).flatMap((id) => known.get(id) ?? []);
}

/** A palette color no tag uses yet, for a new tag. */
export function nextTagColor(workspace: Workspace): Color {
  const tags = workspace.tags ?? [];
  const used = new Set(tags.map((tag) => tag.color));
  return [12, 3, 16, 8, 18, 1, 6, 10, 14, 19].find((color) => !used.has(color)) ?? tags.length % 20;
}

/** The tickets and sub-tickets of every profile, in order. */
export function allTickets(workspace: Workspace): TicketRef[] {
  return workspace.profiles.flatMap((profile) =>
    profile.tickets.flatMap((ticket) => [
      { profile, ticket },
      ...(ticket.children ?? []).map((child) => ({ profile, parent: ticket, ticket: child })),
    ]),
  );
}

/** A status lane of a profile: the tickets with that status, in order. */
export interface Lane {
  /** `null` for "No status". */
  status: Status | null;
  tickets: Ticket[];
}

/**
 * A profile's tickets by status, in workflow order, with "No status" last.
 * A ticket whose status no longer exists counts as having none.
 */
export function lanes(workspace: Workspace, profile: Profile): Lane[] {
  const known = new Set(workspace.statuses.map((status) => status.id));
  const result: Lane[] = workspace.statuses.map((status) => ({
    status,
    tickets: profile.tickets.filter((ticket) => ticket.status === status.id),
  }));
  result.push({ status: null, tickets: profile.tickets.filter((ticket) => !ticket.status || !known.has(ticket.status)) });
  return result;
}

/** Index in `profile.tickets` to insert at so a ticket lands at the end of a lane, or before `before`. */
export function laneIndex(profile: Profile, lane: Lane, before?: Uuid): number {
  if (before) {
    const index = profile.tickets.findIndex((ticket) => ticket.id === before);
    if (index !== -1) return index;
  }
  const last = lane.tickets.at(-1);
  return last ? profile.tickets.findIndex((ticket) => ticket.id === last.id) + 1 : profile.tickets.length;
}

/** The id a target points at. */
export function targetId(target: Target): Uuid {
  return 'ticket' in target ? target.ticket : target.note;
}

export function sameTarget(a: Target, b: Target): boolean {
  if ('ticket' in a) return 'ticket' in b && a.ticket === b.ticket;
  return 'note' in b && a.note === b.note;
}

/** Position of an item in the "Pinned" section, or -1. */
export function pinnedIndex(workspace: Workspace, target: Target): number {
  return (workspace.pinned ?? []).findIndex((pinned) => sameTarget(pinned, target));
}

/** A pinned item with what the sidebar shows of it. */
export type PinnedItem = { target: Target; profile: Profile } & (
  | { kind: 'ticket'; item: Ticket; status?: Status }
  | { kind: 'note'; item: Note }
);

/** The pinned items that still exist, in order. */
export function pinnedItems(workspace: Workspace): PinnedItem[] {
  return (workspace.pinned ?? []).flatMap((target): PinnedItem[] => {
    if ('ticket' in target) {
      const found = findTicket(workspace, target.ticket);
      return found
        ? [{ target, profile: found.profile, kind: 'ticket', item: found.ticket, status: findStatus(workspace, found.ticket.status) }]
        : [];
    }
    const found = findNote(workspace, target.note);
    return found ? [{ target, profile: found.profile, kind: 'note', item: found.note }] : [];
  });
}

/** The notes that mention a ticket's key, in any profile. */
export function mentionsOf(workspace: Workspace, key: string | undefined): { profile: Profile; note: Note }[] {
  if (!key) return [];
  const pattern = new RegExp(`(^|[^A-Za-z0-9-])${escapeRegExp(key)}(?![A-Za-z0-9-])`, 'i');
  return workspace.profiles.flatMap((profile) =>
    profile.notes.filter((note) => pattern.test(note.body ?? '')).map((note) => ({ profile, note })),
  );
}

/** Tickets with a key, by key in upper case, for linking keys in notes. */
export function ticketsByKey(workspace: Workspace): Map<string, Ticket> {
  const keys = new Map<string, Ticket>();
  for (const { ticket } of allTickets(workspace)) {
    if (ticket.key && !keys.has(ticket.key.toUpperCase())) keys.set(ticket.key.toUpperCase(), ticket);
  }
  return keys;
}

export function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** A profile's name as a path segment: `Side projects` is `side-projects`. */
export function profileSlug(name: string): string {
  return name.trim().toLowerCase().replace(/\s+/g, '-');
}

/** The id of the profile an item belongs to. */
export function profileIdOf(workspace: Workspace, selection: { kind: 'profile' | 'ticket' | 'note'; id: Uuid }): Uuid | undefined {
  if (selection.kind === 'profile') return findProfile(workspace, selection.id)?.id;
  if (selection.kind === 'ticket') return findTicket(workspace, selection.id)?.profile.id;
  return findNote(workspace, selection.id)?.profile.id;
}

/** How many of a ticket's sub-tickets are done: in the last status of the workflow. */
export function subProgress(workspace: Workspace, ticket: Ticket): { done: number; total: number } {
  const children = ticket.children ?? [];
  const last = workspace.statuses.at(-1)?.id;
  return { done: last ? children.filter((child) => child.status === last).length : 0, total: children.length };
}

/** What a profile has in a status: top-level tickets and their sub-tickets, `null` status for none. */
export interface StatusCount {
  status: Status | null;
  tickets: number;
  subTickets: number;
}

/** A profile's counts per status, in workflow order; "No status" comes last, only when something has it. */
export function statusCounts(workspace: Workspace, profile: Profile): StatusCount[] {
  const known = new Set(workspace.statuses.map((status) => status.id));
  const count = (status: Status | null): StatusCount => {
    const inStatus = (ticket: Ticket) => (status ? ticket.status === status.id : !ticket.status || !known.has(ticket.status));
    return {
      status,
      tickets: profile.tickets.filter(inStatus).length,
      subTickets: profile.tickets.reduce((total, ticket) => total + (ticket.children ?? []).filter(inStatus).length, 0),
    };
  };
  const counts = workspace.statuses.map(count);
  const none = count(null);
  return none.tickets + none.subTickets > 0 ? [...counts, none] : counts;
}

/** The tickets and sub-tickets of a profile, counted. */
export function ticketTotals(profile: Profile): { tickets: number; subTickets: number } {
  return {
    tickets: profile.tickets.length,
    subTickets: profile.tickets.reduce((total, ticket) => total + (ticket.children?.length ?? 0), 0),
  };
}

/** The tickets whose key a text mentions, in the order of their keys in the workspace. */
export function ticketsMentionedIn(workspace: Workspace, text: string | undefined): TicketRef[] {
  if (!text) return [];
  return allTickets(workspace).filter(({ ticket }) => {
    if (!ticket.key) return false;
    return new RegExp(`(^|[^A-Za-z0-9-])${escapeRegExp(ticket.key)}(?![A-Za-z0-9-])`, 'i').test(text);
  });
}
