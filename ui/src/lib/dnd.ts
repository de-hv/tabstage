import type { Command, Target, Ticket, Uuid, Workspace } from '../api/types';
import { findNote, findProfile, findStatus, findTicket, laneIndex, lanes, pinnedIndex, targetId } from './workspace';

/** What is being dragged. */
export type DragItem =
  | { kind: 'ticket'; ticket: Uuid }
  | { kind: 'note'; note: Uuid }
  | { kind: 'status'; status: Uuid }
  | { kind: 'profile'; profile: Uuid };

/** Where it is dropped. */
export type DropTarget =
  /** A status lane of a profile (`status: null` is "No status"): a ticket goes there, before `before` or at the end. */
  | { kind: 'lane'; profile: Uuid; status: Uuid | null; before?: Uuid }
  /** Before a sub-ticket, as a sibling. */
  | { kind: 'beforeSubTicket'; ticket: Uuid }
  /** Into a top-level ticket, as its last sub-ticket. */
  | { kind: 'intoTicket'; ticket: Uuid }
  /** Before or after a status in the workflow; `null` is "No status", which stays last. */
  | { kind: 'status'; status: Uuid | null; after: boolean }
  /** Before a note, or at the end of a profile's notes. */
  | { kind: 'notes'; profile: Uuid; before?: Uuid }
  /** A profile row: a ticket or note moves to it, a profile moves to its place. */
  | { kind: 'profile'; profile: Uuid }
  /** The "Pinned" section: pin it, or reorder it, before `before` or at the end. */
  | { kind: 'pinned'; before?: Target };

/** The target a dragged ticket or note stands for. */
export function dragTarget(item: DragItem): Target | null {
  switch (item.kind) {
    case 'ticket':
      return { ticket: item.ticket };
    case 'note':
      return { note: item.note };
    case 'status':
    case 'profile':
      return null;
  }
}

/** The command a drop means, or `null` when it would change nothing. */
export function dropCommand(item: DragItem, target: DropTarget, workspace: Workspace): Command | null {
  if (target.kind === 'pinned') return dropPinned(item, target.before, workspace);
  switch (item.kind) {
    case 'ticket':
      return dropTicket(item.ticket, target, workspace);
    case 'note':
      return dropNote(item.note, target, workspace);
    case 'status':
      return dropStatus(item.status, target, workspace);
    case 'profile':
      return dropProfile(item.profile, target, workspace);
  }
}

function dropTicket(id: Uuid, target: DropTarget, workspace: Workspace): Command | null {
  const from = findTicket(workspace, id);
  if (!from) return null;
  if (target.kind === 'lane') {
    if (target.before === id) return null;
    const profile = findProfile(workspace, target.profile);
    const lane = profile && lanes(workspace, profile).find((candidate) => (candidate.status?.id ?? null) === target.status);
    if (!profile || !lane) return null;
    let index = laneIndex(profile, lane, target.before);
    const fromIndex = from.parent || from.profile.id !== profile.id ? -1 : profile.tickets.findIndex((t) => t.id === id);
    // The Rust side removes the ticket first, so a move down lands one slot earlier.
    if (fromIndex !== -1 && fromIndex < index) index -= 1;
    const sameStatus = (from.ticket.status ?? null) === target.status;
    if (fromIndex === index && sameStatus) return null;
    return {
      type: 'moveTicket',
      ticket: id,
      place: { profile: profile.id },
      index,
      ...(sameStatus && !from.parent ? {} : { lane: { status: target.status } }),
    };
  }
  if (target.kind === 'intoTicket') {
    if (target.ticket === id || (from.ticket.children?.length ?? 0) > 0) return null;
    const to = findTicket(workspace, target.ticket);
    if (!to || to.parent) return null;
    const siblings = to.ticket.children ?? [];
    if (from.parent?.id === to.ticket.id) {
      // Already in it: move it to the end.
      const fromIndex = siblings.findIndex((child) => child.id === id);
      const index = siblings.length - 1;
      return fromIndex === index ? null : { type: 'moveTicket', ticket: id, place: { ticket: to.ticket.id }, index };
    }
    return { type: 'moveTicket', ticket: id, place: { ticket: to.ticket.id }, index: siblings.length, ...parentLane(from.ticket, to.ticket) };
  }
  if (target.kind === 'beforeSubTicket') {
    if (target.ticket === id || (from.ticket.children?.length ?? 0) > 0) return null;
    const to = findTicket(workspace, target.ticket);
    if (!to?.parent) return null;
    const siblings = to.parent.children ?? [];
    let index = siblings.findIndex((child) => child.id === target.ticket);
    if (from.parent?.id === to.parent.id) {
      const fromIndex = siblings.findIndex((child) => child.id === id);
      if (fromIndex < index) index -= 1;
      if (fromIndex === index) return null;
    }
    return {
      type: 'moveTicket',
      ticket: id,
      place: { ticket: to.parent.id },
      index,
      ...(from.parent?.id === to.parent.id ? {} : parentLane(from.ticket, to.parent)),
    };
  }
  if (target.kind === 'profile') {
    if (from.profile.id === target.profile && !from.parent) return null;
    const profile = findProfile(workspace, target.profile);
    return profile ? { type: 'moveTicket', ticket: id, place: { profile: profile.id }, index: profile.tickets.length } : null;
  }
  return null;
}

/** A sub-ticket that changes parent takes the new parent's status, and so its color, as new sub-tickets do. */
function parentLane(ticket: Ticket, parent: Ticket): { lane?: { status: Uuid | null } } {
  const status = parent.status ?? null;
  return (ticket.status ?? null) === status ? {} : { lane: { status } };
}

function dropNote(id: Uuid, target: DropTarget, workspace: Workspace): Command | null {
  const from = findNote(workspace, id);
  if (!from) return null;
  const profileId = target.kind === 'notes' || target.kind === 'profile' ? target.profile : null;
  const profile = profileId ? findProfile(workspace, profileId) : undefined;
  if (!profile) return null;
  let index = profile.notes.length;
  if (target.kind === 'notes' && target.before) {
    if (target.before === id) return null;
    index = profile.notes.findIndex((note) => note.id === target.before);
    if (index === -1) return null;
  } else if (target.kind === 'profile' && from.profile.id === profile.id) {
    return null;
  }
  if (from.profile.id === profile.id) {
    const fromIndex = profile.notes.findIndex((note) => note.id === id);
    if (fromIndex < index) index -= 1;
    if (fromIndex === index) return null;
  }
  return { type: 'moveNote', note: id, profile: profile.id, index };
}

function dropStatus(id: Uuid, target: DropTarget, workspace: Workspace): Command | null {
  if (target.kind !== 'status') return null;
  const { statuses } = workspace;
  const fromIndex = statuses.findIndex((status) => status.id === id);
  if (fromIndex === -1) return null;
  let index: number;
  if (target.status === null) {
    // "No status" is always last: dropping on it moves a status to the end.
    index = statuses.length;
  } else {
    const at = statuses.findIndex((status) => status.id === target.status);
    if (at === -1) return null;
    index = target.after ? at + 1 : at;
  }
  // The Rust side removes the status first, so a move down lands one slot earlier.
  if (fromIndex < index) index -= 1;
  return index === fromIndex ? null : { type: 'moveStatus', status: id, index };
}

function dropProfile(profile: Uuid, target: DropTarget, workspace: Workspace): Command | null {
  if (target.kind !== 'profile' || target.profile === profile) return null;
  const index = workspace.profiles.findIndex((candidate) => candidate.id === target.profile);
  return index === -1 ? null : { type: 'moveProfile', profile, index };
}

/** Pins what is dropped on the "Pinned" section, or moves it there when it already is. */
function dropPinned(item: DragItem, before: Target | undefined, workspace: Workspace): Command | null {
  const target = dragTarget(item);
  if (!target) return null;
  const from = pinnedIndex(workspace, target);
  if (from === -1) return { type: 'pin', target };
  const count = workspace.pinned?.length ?? 0;
  const to = before ? pinnedIndex(workspace, before) : count;
  if (to === -1) return null;
  const index = from < to ? to - 1 : to;
  return index === from ? null : { type: 'movePinned', target, index };
}

/** Where the pointer is over a drop zone, from its top left corner. */
export interface PointerAt {
  offsetX: number;
  offsetY: number;
  height: number;
}

/** A drop target with how to show where the item lands. */
export interface DropHit {
  target: DropTarget;
  /** The item lands before or after the element: a line shows it. */
  edge?: 'top' | 'bottom';
  /** The indent of the line: a top-level row's or a sub-ticket's. */
  level?: 'top' | 'sub';
  /** The line goes under the element's whole list item, sub-tickets included. */
  subtree?: boolean;
  /** How the element lights up: its own outline for a nest, a group header or a plain row. */
  highlight?: 'nest' | 'group' | 'row';
}

/** Share of a top-level row's height, around its middle, where a drop nests the ticket. */
export const NEST_BAND = { from: 0.25, to: 0.75 } as const;
/** Pointer offset from a row's left edge beyond which a drop under a top-level ticket nests. */
export const NEST_OFFSET_X = 36;
/** Pointer offset from a row's left edge below which a drop under a last sub-ticket leaves its parent. */
export const UNNEST_OFFSET_X = 22;

/** What `hit` does, or `null` for a drop that would change nothing, so it shows no target. */
function valid(item: DragItem, hit: DropHit, workspace: Workspace): DropHit | null {
  return dropCommand(item, hit.target, workspace) ? hit : null;
}

/**
 * Where a ticket dragged over a ticket row lands. Over the middle of a
 * top-level row it nests (the row lights up); over its top or bottom half it goes
 * before or after it. Under a top-level row, a pointer far enough right
 * nests it too, and under a parent's last sub-ticket, far enough left it leaves the parent.
 * `expanded` is whether the row's sub-tickets are shown.
 */
export function ticketRowHit(workspace: Workspace, item: DragItem, row: { ticket: Uuid; expanded: boolean }, at: PointerAt): DropHit | null {
  if (item.kind !== 'ticket' || item.ticket === row.ticket) return null;
  const dragged = findTicket(workspace, item.ticket);
  const over = findTicket(workspace, row.ticket);
  if (!dragged || !over) return null;
  const canNest = (dragged.ticket.children?.length ?? 0) === 0;
  const after = at.offsetY > at.height / 2;
  const middle = at.offsetY >= at.height * NEST_BAND.from && at.offsetY <= at.height * NEST_BAND.to;

  if (over.parent) {
    if (!canNest) return null;
    const siblings = over.parent.children ?? [];
    const next = siblings[siblings.findIndex((child) => child.id === row.ticket) + 1];
    if (!after) return valid(item, { target: { kind: 'beforeSubTicket', ticket: row.ticket }, edge: 'top', level: 'sub' }, workspace);
    if (!next && at.offsetX < UNNEST_OFFSET_X) {
      const lane = lanes(workspace, over.profile).find((candidate) => candidate.tickets.some((ticket) => ticket.id === over.parent!.id));
      if (!lane) return null;
      const parentNext = lane.tickets[lane.tickets.findIndex((ticket) => ticket.id === over.parent!.id) + 1];
      const target: DropTarget = { kind: 'lane', profile: over.profile.id, status: lane.status?.id ?? null, ...(parentNext ? { before: parentNext.id } : {}) };
      return valid(item, { target, edge: 'bottom', level: 'top' }, workspace);
    }
    const target: DropTarget = next ? { kind: 'beforeSubTicket', ticket: next.id } : { kind: 'intoTicket', ticket: over.parent.id };
    return valid(item, { target, edge: 'bottom', level: 'sub' }, workspace);
  }

  if (canNest && middle) return valid(item, { target: { kind: 'intoTicket', ticket: row.ticket }, highlight: 'nest' }, workspace);
  const lane = lanes(workspace, over.profile).find((candidate) => candidate.tickets.some((ticket) => ticket.id === row.ticket));
  if (!lane) return null;
  const laneTarget = (before?: Uuid): DropTarget => ({
    kind: 'lane',
    profile: over.profile.id,
    status: lane.status?.id ?? null,
    ...(before ? { before } : {}),
  });
  if (!after) return valid(item, { target: laneTarget(row.ticket), edge: 'top', level: 'top' }, workspace);
  const children = over.ticket.children ?? [];
  const shownChildren = row.expanded && children.length > 0;
  if (canNest && at.offsetX > NEST_OFFSET_X) {
    const target: DropTarget = shownChildren ? { kind: 'beforeSubTicket', ticket: children[0]!.id } : { kind: 'intoTicket', ticket: row.ticket };
    return valid(item, { target, edge: 'bottom', level: 'sub' }, workspace);
  }
  const next = lane.tickets[lane.tickets.findIndex((ticket) => ticket.id === row.ticket) + 1];
  return valid(item, { target: laneTarget(next?.id), edge: 'bottom', level: 'top', subtree: shownChildren }, workspace);
}

/** A ticket dropped on a status group's header goes to the end of the group; a status, before or after it. */
export function laneHeaderHit(workspace: Workspace, item: DragItem, lane: { profile: Uuid; status: Uuid | null }, at: PointerAt): DropHit | null {
  if (item.kind === 'status') {
    if (lane.status === null) return valid(item, { target: { kind: 'status', status: null, after: false }, edge: 'top', level: 'top' }, workspace);
    const after = at.offsetY > at.height / 2;
    return valid(item, { target: { kind: 'status', status: lane.status, after }, edge: after ? 'bottom' : 'top', level: 'top' }, workspace);
  }
  if (item.kind !== 'ticket') return null;
  return valid(item, { target: { kind: 'lane', profile: lane.profile, status: lane.status }, highlight: 'group' }, workspace);
}

/** A note dragged over a note row goes before or after it. */
export function noteRowHit(workspace: Workspace, item: DragItem, row: { profile: Uuid; note: Uuid }, at: PointerAt): DropHit | null {
  if (item.kind !== 'note' || item.note === row.note) return null;
  const profile = findProfile(workspace, row.profile);
  if (!profile) return null;
  const after = at.offsetY > at.height / 2;
  const next = profile.notes[profile.notes.findIndex((note) => note.id === row.note) + 1];
  const before = after ? next?.id : row.note;
  const target: DropTarget = { kind: 'notes', profile: row.profile, ...(before ? { before } : {}) };
  return valid(item, { target, edge: after ? 'bottom' : 'top', level: 'top' }, workspace);
}

/** A ticket or note dragged over a pinned row goes before or after it, or is pinned there. */
export function pinnedRowHit(workspace: Workspace, item: DragItem, row: Target, at: PointerAt): DropHit | null {
  const dragged = dragTarget(item);
  if (!dragged || targetId(dragged) === targetId(row)) return null;
  const pinned = workspace.pinned ?? [];
  const after = at.offsetY > at.height / 2;
  const next = pinned[pinnedIndex(workspace, row) + 1];
  const before = after ? next : row;
  const target: DropTarget = { kind: 'pinned', ...(before ? { before } : {}) };
  return valid(item, { target, edge: after ? 'bottom' : 'top', level: 'top' }, workspace);
}

/** A whole target that lights up, such as the "Notes" header or the "Pinned" one. */
export function targetHit(workspace: Workspace, item: DragItem, target: DropTarget): DropHit | null {
  return valid(item, { target, highlight: 'group' }, workspace);
}

/** What a drop is, in words, for the status line and the ghost: "to" is the status or place it lands in. */
export function describeDrop(workspace: Workspace, item: DragItem, target: DropTarget): { name: string; to: string | null; status: string | null } {
  let name = '';
  let current: Uuid | null | undefined;
  if (item.kind === 'ticket') {
    const found = findTicket(workspace, item.ticket);
    name = found ? (found.ticket.key ?? found.ticket.title) : '';
    current = found?.ticket.status ?? null;
  } else if (item.kind === 'note') {
    name = findNote(workspace, item.note)?.note.title ?? '';
  } else if (item.kind === 'status') {
    name = findStatus(workspace, item.status)?.name ?? '';
  } else {
    name = findProfile(workspace, item.profile)?.name ?? '';
  }
  let to: string | null = null;
  let landing: Uuid | null | undefined;
  switch (target.kind) {
    case 'lane':
      landing = target.status;
      to = findStatus(workspace, target.status)?.name.toLowerCase() ?? 'no status';
      break;
    case 'intoTicket':
    case 'beforeSubTicket': {
      const found = findTicket(workspace, target.ticket);
      const parent = target.kind === 'intoTicket' ? found?.ticket : found?.parent;
      landing = parent?.status ?? null;
      to = parent ? `under ${parent.key ?? parent.title}` : null;
      break;
    }
    case 'notes':
      to = 'notes';
      break;
    case 'pinned':
      to = 'pinned';
      break;
    case 'status':
    case 'profile':
      to = null;
      break;
  }
  const status = item.kind === 'ticket' && landing !== undefined && landing !== current ? (findStatus(workspace, landing)?.name ?? 'No status') : null;
  return { name, to, status };
}
