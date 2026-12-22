/** Several tickets of one status group selected at once, to act on them together. */

import type { Command, Ticket, TicketKind, Uuid, Workspace } from '../api/types';
import { type Os, currentOs } from './shortcuts';
import { findTicket, lanes } from './workspace';

/** The tickets selected together, and where a range starts from. */
export interface MultiSelection {
  anchor: Uuid;
  ids: Uuid[];
}

/** What a click with a modifier does: select up to the row, or add and remove it. */
export type ClickModifier = 'range' | 'toggle';

export function clickModifier(event: { shiftKey: boolean; metaKey: boolean; ctrlKey: boolean }, os: Os = currentOs()): ClickModifier | null {
  if (event.shiftKey) return 'range';
  return (os === 'mac' ? event.metaKey : event.ctrlKey) ? 'toggle' : null;
}

/** The tickets of the status group a ticket is shown in, in sidebar order; a sub-ticket goes with its parent. */
function groupOf(workspace: Workspace, id: Uuid): Ticket[] {
  const found = findTicket(workspace, id);
  if (!found) return [];
  const lane = lanes(workspace, found.profile).find((candidate) => candidate.tickets.includes(found.parent ?? found.ticket));
  return (lane?.tickets ?? []).flatMap((ticket) => [ticket, ...(ticket.children ?? [])]);
}

export function sameGroup(workspace: Workspace, first: Uuid, second: Uuid): boolean {
  return groupOf(workspace, first).some((ticket) => ticket.id === second);
}

/**
 * The selected tickets as the workspace is now: those still in the shown
 * ticket's group, in sidebar order. Empty unless the shown one is among at
 * least two.
 */
export function markedTickets(workspace: Workspace, ids: readonly Uuid[], shown: Uuid | null): Ticket[] {
  if (!shown || !ids.includes(shown)) return [];
  const marked = groupOf(workspace, shown).filter((ticket) => ids.includes(ticket.id));
  return marked.length < 2 ? [] : marked;
}

/** The ids from `anchor` to `cursor`, both included, in the order of `ids`; `null` if either is not there. */
export function rangeBetween(ids: readonly Uuid[], anchor: Uuid, cursor: Uuid): Uuid[] | null {
  const from = ids.indexOf(anchor);
  const to = ids.indexOf(cursor);
  if (from === -1 || to === -1) return null;
  return ids.slice(Math.min(from, to), Math.max(from, to) + 1);
}

/** What an action on the shown ticket applies to: the whole selection when there is one. */
export function actedOn(marked: readonly Uuid[], shown: Uuid): Uuid[] {
  return marked.length > 0 ? [...marked] : [shown];
}

export function statusCommand(ids: readonly Uuid[], status: Uuid | null): Command {
  return ids.length === 1 ? { type: 'setTicketStatus', ticket: ids[0]!, status } : { type: 'setTicketsStatus', tickets: [...ids], status };
}

export function kindCommand(ids: readonly Uuid[], kind: TicketKind): Command {
  return ids.length === 1 ? { type: 'setTicketKind', ticket: ids[0]!, kind } : { type: 'setTicketsKind', tickets: [...ids], kind };
}

export const plural = (count: number, noun: string) => `${count} ${noun}${count === 1 ? '' : 's'}`;

/** What copying the links of several tickets puts on the clipboard (`null` for nothing) and says. */
export function linkList(tickets: readonly Ticket[]): { text: string | null; notice: string } {
  const urls = tickets.flatMap((ticket) => (ticket.url ? [ticket.url] : []));
  if (urls.length === 0) return { text: null, notice: 'None of the selected tickets has a link' };
  const missing = tickets.length - urls.length;
  const skipped = missing > 0 ? ` (${plural(missing, 'ticket')} ${missing === 1 ? 'has' : 'have'} no link)` : '';
  return { text: urls.join('\n'), notice: `${plural(urls.length, 'link')} copied${skipped}` };
}
