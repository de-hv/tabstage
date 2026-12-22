import type { Command, Uuid, Workspace } from '../api/types';
import { dropCommand } from './dnd';
import { statusCommand } from './multiSelect';
import { findTicket, lanes } from './workspace';

/**
 * Moves a ticket one place up or down in its list. At the end of a status
 * group a top-level ticket crosses into the next group in the workflow
 * (and takes its status); a sub-ticket stays in its parent.
 */
export function moveStep(workspace: Workspace, id: Uuid, step: 1 | -1): Command | null {
  const found = findTicket(workspace, id);
  if (!found) return null;
  const item = { kind: 'ticket', ticket: id } as const;

  if (found.parent) {
    const siblings = found.parent.children ?? [];
    const at = siblings.findIndex((child) => child.id === id);
    const before = step === -1 ? siblings[at - 1] : siblings[at + 2];
    if (step === -1 && !before) return null;
    if (step === 1 && at === siblings.length - 1) return null;
    return before
      ? dropCommand(item, { kind: 'beforeSubTicket', ticket: before.id }, workspace)
      : dropCommand(item, { kind: 'intoTicket', ticket: found.parent.id }, workspace);
  }

  const all = lanes(workspace, found.profile);
  const laneAt = all.findIndex((lane) => lane.tickets.some((ticket) => ticket.id === id));
  const lane = all[laneAt];
  if (!lane) return null;
  const at = lane.tickets.findIndex((ticket) => ticket.id === id);
  const status = lane.status?.id ?? null;
  const target = { kind: 'lane', profile: found.profile.id, status } as const;

  if (step === -1 && at > 0) return dropCommand(item, { ...target, before: lane.tickets[at - 1]!.id }, workspace);
  if (step === 1 && at < lane.tickets.length - 1) {
    const after = lane.tickets[at + 2];
    return dropCommand(item, after ? { ...target, before: after.id } : target, workspace);
  }

  const next = all[laneAt + step];
  if (!next) return null;
  const into = { kind: 'lane', profile: found.profile.id, status: next.status?.id ?? null } as const;
  // Up lands at the end of the group above, down at the start of the one below.
  const first = step === 1 ? next.tickets[0] : undefined;
  return dropCommand(item, first ? { ...into, before: first.id } : into, workspace);
}

/** Makes a top-level ticket without sub-tickets a sub-ticket of the one above it in its group. */
export function nest(workspace: Workspace, id: Uuid): Command | null {
  const found = findTicket(workspace, id);
  if (!found || found.parent) return null;
  const lane = lanes(workspace, found.profile).find((candidate) => candidate.tickets.some((ticket) => ticket.id === id));
  const above = lane?.tickets[lane.tickets.findIndex((ticket) => ticket.id === id) - 1];
  if (!above) return null;
  return dropCommand({ kind: 'ticket', ticket: id }, { kind: 'intoTicket', ticket: above.id }, workspace);
}

/** Makes a sub-ticket a top-level ticket, right after its parent. */
export function unnest(workspace: Workspace, id: Uuid): Command | null {
  const found = findTicket(workspace, id);
  if (!found?.parent) return null;
  const parentAt = found.profile.tickets.findIndex((ticket) => ticket.id === found.parent!.id);
  return { type: 'moveTicket', ticket: id, place: { profile: found.profile.id }, index: parentAt + 1 };
}

/**
 * The status one step on in the workflow from that of `id`, clamped at its ends;
 * "No status" comes before the first. All of `ids` get it, so they stay together.
 */
export function stepStatus(workspace: Workspace, id: Uuid, step: 1 | -1, ids: readonly Uuid[] = [id]): Command | null {
  const found = findTicket(workspace, id);
  if (!found) return null;
  const { statuses } = workspace;
  const at = statuses.findIndex((status) => status.id === found.ticket.status);
  const next = Math.min(statuses.length - 1, at + step);
  if (next === at || (at === -1 && step === -1)) return null;
  const status = next < 0 ? null : statuses[next]!.id;
  return statusCommand(ids, status);
}

/** Sets the status that is number `number` (from 1) in the workflow, unless every ticket already has it. */
export function numberedStatus(workspace: Workspace, ids: readonly Uuid[], number: number): Command | null {
  const status = workspace.statuses[number - 1];
  if (!status || ids.every((id) => findTicket(workspace, id)?.ticket.status === status.id)) return null;
  return statusCommand(ids, status.id);
}
