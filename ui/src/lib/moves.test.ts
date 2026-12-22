import { describe, expect, it } from 'vitest';

import type { Workspace } from '../api/types';
import { snapshotFixture } from '../test/ipc';
import { CARRIER, DONE, IN_TEST, MONEY, ONBOARDING, REMOVE_MAP, REVIEW, TRABAJO } from '../test/render';
import { moveStep, nest, numberedStatus, stepStatus, unnest } from './moves';

const workspace = (): Workspace => snapshotFixture().workspace;

describe('moving a ticket one place', () => {
  it('moves up into the end of the group above, taking its status', () => {
    expect(moveStep(workspace(), ONBOARDING, -1)).toEqual({
      type: 'moveTicket',
      ticket: ONBOARDING,
      place: { profile: TRABAJO },
      index: 2,
      lane: { status: DONE },
    });
  });

  it('moves down into the start of the group below, taking its status', () => {
    expect(moveStep(workspace(), REMOVE_MAP, 1)).toEqual({
      type: 'moveTicket',
      ticket: REMOVE_MAP,
      place: { profile: TRABAJO },
      index: 0,
      lane: { status: IN_TEST },
    });
  });

  it('does nothing past the first group, and reorders inside a group without changing the status', () => {
    expect(moveStep(workspace(), REMOVE_MAP, -1)).toBeNull();
    const ws = workspace();
    ws.profiles[0]!.tickets.push({ id: 'x', title: 'Extra', status: IN_TEST });
    expect(moveStep(ws, 'x', -1)).toEqual({ type: 'moveTicket', ticket: 'x', place: { profile: TRABAJO }, index: 0 });
  });

  it('keeps a sub-ticket inside its parent', () => {
    const ws = workspace();
    ws.profiles[0]!.tickets[0]!.children!.push({ id: 'c2', title: 'Second' });
    expect(moveStep(ws, 'c2', -1)).toEqual({ type: 'moveTicket', ticket: 'c2', place: { ticket: CARRIER }, index: 0 });
    expect(moveStep(ws, 'c2', 1)).toBeNull();
    expect(moveStep(ws, MONEY, 1)).toEqual({ type: 'moveTicket', ticket: MONEY, place: { ticket: CARRIER }, index: 1 });
  });
});

describe('nesting', () => {
  it('nests under the ticket above in the same group, and not when first in its group', () => {
    const ws = workspace();
    ws.profiles[0]!.tickets.push({ id: 'x', title: 'Extra', status: IN_TEST });
    expect(nest(ws, 'x')).toEqual({ type: 'moveTicket', ticket: 'x', place: { ticket: CARRIER }, index: 1 });
    expect(nest(ws, ONBOARDING)).toBeNull();
  });

  it('does not nest a ticket that has sub-tickets', () => {
    const ws = workspace();
    ws.profiles[0]!.tickets.splice(0, 0, { id: 'top', title: 'Top', status: IN_TEST });
    expect(nest(ws, CARRIER)).toBeNull();
  });

  it('un-nests right after the parent', () => {
    expect(unnest(workspace(), MONEY)).toEqual({ type: 'moveTicket', ticket: MONEY, place: { profile: TRABAJO }, index: 1 });
    expect(unnest(workspace(), CARRIER)).toBeNull();
  });
});

describe('status keys', () => {
  it('steps through the workflow, with "No status" before the first, and stops at the last', () => {
    const ws = workspace();
    expect(stepStatus(ws, REMOVE_MAP, 1)).toEqual({ type: 'setTicketStatus', ticket: REMOVE_MAP, status: IN_TEST });
    expect(stepStatus(ws, REMOVE_MAP, -1)).toEqual({ type: 'setTicketStatus', ticket: REMOVE_MAP, status: null });
    expect(stepStatus(ws, ONBOARDING, 1)).toEqual({ type: 'setTicketStatus', ticket: ONBOARDING, status: REVIEW });
    expect(stepStatus(ws, ONBOARDING, -1)).toBeNull();
    ws.profiles[0]!.tickets[1]!.status = DONE;
    expect(stepStatus(ws, REMOVE_MAP, 1)).toBeNull();
  });

  it('sets the numbered status, and ignores numbers past the list or the current status', () => {
    expect(numberedStatus(workspace(), [ONBOARDING], 2)).toEqual({ type: 'setTicketStatus', ticket: ONBOARDING, status: IN_TEST });
    expect(numberedStatus(workspace(), [ONBOARDING], 9)).toBeNull();
    expect(numberedStatus(workspace(), [REMOVE_MAP], 1)).toBeNull();
  });

  it('gives several tickets the status next to the first one\'s, unless all already have the numbered one', () => {
    const ws = workspace();
    const tickets = [ONBOARDING, REMOVE_MAP];
    expect(stepStatus(ws, REMOVE_MAP, 1, tickets)).toEqual({ type: 'setTicketsStatus', tickets, status: IN_TEST });
    expect(numberedStatus(ws, tickets, 1)).toEqual({ type: 'setTicketsStatus', tickets, status: REVIEW });
    expect(numberedStatus(ws, [REMOVE_MAP, REMOVE_MAP], 1)).toBeNull();
  });
});
