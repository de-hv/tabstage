import type { Note, Profile, Target, Uuid, Workspace } from '../api/types';
import { type TicketRef, findNote, findTicket } from './workspace';

/** The ticket or note the keys act on. */
export type Current =
  | { kind: 'ticket'; profile: Profile; ref: TicketRef }
  | { kind: 'note'; profile: Profile; note: Note };

export function resolveCurrent(workspace: Workspace, id: Uuid | null): Current | null {
  if (!id) return null;
  const ticket = findTicket(workspace, id);
  if (ticket) return { kind: 'ticket', profile: ticket.profile, ref: ticket };
  const note = findNote(workspace, id);
  return note ? { kind: 'note', profile: note.profile, note: note.note } : null;
}

export function currentId(current: Current): Uuid {
  return current.kind === 'ticket' ? current.ref.ticket.id : current.note.id;
}

export function currentTarget(current: Current): Target {
  return current.kind === 'ticket' ? { ticket: current.ref.ticket.id } : { note: current.note.id };
}

export function currentTitle(current: Current): string {
  return current.kind === 'ticket' ? current.ref.ticket.title : current.note.title;
}
