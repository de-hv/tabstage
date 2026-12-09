import type {
  Color,
  Note,
  Profile,
  Status,
  Tag,
  Target,
  Ticket,
  Uuid,
  Workspace,
} from '../api/types';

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
  for (const ref of allTickets(workspace)) {
    if (ref.ticket.id === id) return ref;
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

export function nextStatusColor(workspace: Workspace): Color {
  const used = new Set(workspace.statuses.map((status) => status.color));
  return (
    [14, 0, 5, 7, 16, 11, 3, 9, 18, 1].find((color) => !used.has(color)) ??
    workspace.statuses.length % 20
  );
}

/** The tickets and sub-tickets, at any depth, of every profile, in order. */
export function allTickets(workspace: Workspace): TicketRef[] {
  const walk = (profile: Profile, tickets: Ticket[], parent?: Ticket): TicketRef[] =>
    tickets.flatMap((ticket) => [
      parent ? { profile, parent, ticket } : { profile, ticket },
      ...walk(profile, ticket.children ?? [], ticket),
    ]);
  return workspace.profiles.flatMap((profile) => walk(profile, profile.tickets));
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
  { kind: 'ticket'; item: Ticket; status?: Status } | { kind: 'note'; item: Note }
);

/** The pinned items that still exist, in order. */
export function pinnedItems(workspace: Workspace): PinnedItem[] {
  return (workspace.pinned ?? []).flatMap((target): PinnedItem[] => {
    if ('ticket' in target) {
      const found = findTicket(workspace, target.ticket);
      return found
        ? [
            {
              target,
              profile: found.profile,
              kind: 'ticket',
              item: found.ticket,
              status: findStatus(workspace, found.ticket.status),
            },
          ]
        : [];
    }
    const found = findNote(workspace, target.note);
    return found ? [{ target, profile: found.profile, kind: 'note', item: found.note }] : [];
  });
}

/** The notes that mention a ticket's key, in any profile. */
export function mentionsOf(
  workspace: Workspace,
  key: string | undefined,
): { profile: Profile; note: Note }[] {
  if (!key) return [];
  const pattern = new RegExp(`(^|[^A-Za-z0-9-])${escapeRegExp(key)}(?![A-Za-z0-9-])`, 'i');
  return workspace.profiles.flatMap((profile) =>
    profile.notes
      .filter((note) => pattern.test(note.body ?? ''))
      .map((note) => ({ profile, note })),
  );
}

/** Tickets with a key, by key in upper case, for linking keys in notes. */
export function ticketsByKey(workspace: Workspace): Map<string, Ticket> {
  const keys = new Map<string, Ticket>();
  for (const { ticket } of allTickets(workspace)) {
    if (ticket.key && !keys.has(ticket.key.toUpperCase()))
      keys.set(ticket.key.toUpperCase(), ticket);
  }
  return keys;
}

export function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

export const STATUS_MAX_WIDTH = 14;

/** A status lane of a profile: its top-level tickets with that status, in order. */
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
  result.push({
    status: null,
    tickets: profile.tickets.filter((ticket) => !ticket.status || !known.has(ticket.status)),
  });
  return result;
}

/** The id of the status a ticket sits under in its lane: `null` when it has none or it is gone. */
export function laneStatus(workspace: Workspace, ticket: Ticket): Uuid | null {
  return workspace.statuses.some((status) => status.id === ticket.status)
    ? (ticket.status ?? null)
    : null;
}

/** Cells for the status column: the longest status name, so every row lines up. */
export function statusWidth(workspace: Pick<Workspace, 'statuses'>): number {
  return Math.min(
    STATUS_MAX_WIDTH,
    Math.max(0, ...workspace.statuses.map((status) => [...status.name].length)),
  );
}
