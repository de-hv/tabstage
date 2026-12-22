import { describe, expect, it } from 'vitest';

import type { Workspace } from '../api/types';
import { snapshotFixture } from '../test/ipc';
import { CACHING, CARRIER, DONE, IN_TEST, MONEY, ONBOARDING, PERSONAL, REMOVE_MAP, REVIEW, STANDUP, TRABAJO } from '../test/render';
import { NEST_OFFSET_X, UNNEST_OFFSET_X, dropCommand, laneHeaderHit, noteRowHit, pinnedRowHit, ticketRowHit } from './dnd';

const workspace = (): Workspace => snapshotFixture().workspace;
const ticket = (id: string) => ({ kind: 'ticket', ticket: id }) as const;

describe('dropping tickets on lanes', () => {
  it('moves a ticket to the end of another lane and changes its status', () => {
    expect(dropCommand(ticket(ONBOARDING), { kind: 'lane', profile: TRABAJO, status: DONE }, workspace())).toEqual({
      type: 'moveTicket',
      ticket: ONBOARDING,
      place: { profile: TRABAJO },
      index: 2,
      lane: { status: DONE },
    });
  });

  it('reorders within a lane without touching the status, and ignores no-op drops', () => {
    const extra = workspace();
    extra.profiles[0]!.tickets.push({ id: 'x', title: 'Extra', status: IN_TEST });
    expect(dropCommand(ticket('x'), { kind: 'lane', profile: TRABAJO, status: IN_TEST, before: CARRIER }, extra)).toEqual({
      type: 'moveTicket',
      ticket: 'x',
      place: { profile: TRABAJO },
      index: 0,
    });
    expect(dropCommand(ticket(CARRIER), { kind: 'lane', profile: TRABAJO, status: IN_TEST }, workspace())).toBeNull();
    expect(dropCommand(ticket(CARRIER), { kind: 'lane', profile: TRABAJO, status: IN_TEST, before: CARRIER }, workspace())).toBeNull();
  });

  it('takes a sub-ticket out of its parent into the lane', () => {
    expect(dropCommand(ticket(MONEY), { kind: 'lane', profile: TRABAJO, status: REVIEW }, workspace())).toEqual({
      type: 'moveTicket',
      ticket: MONEY,
      place: { profile: TRABAJO },
      index: 2,
      lane: { status: REVIEW },
    });
  });

  it('moves a ticket to another profile when dropped on it', () => {
    expect(dropCommand(ticket(REMOVE_MAP), { kind: 'profile', profile: PERSONAL }, workspace())).toEqual({
      type: 'moveTicket',
      ticket: REMOVE_MAP,
      place: { profile: PERSONAL },
      index: 1,
    });
    expect(dropCommand(ticket(REMOVE_MAP), { kind: 'profile', profile: TRABAJO }, workspace())).toBeNull();
  });

  it('puts a ticket before a sub-ticket as a sibling, unless it has sub-tickets', () => {
    expect(dropCommand(ticket(REMOVE_MAP), { kind: 'beforeSubTicket', ticket: MONEY }, workspace())).toEqual({
      type: 'moveTicket',
      ticket: REMOVE_MAP,
      place: { ticket: CARRIER },
      index: 0,
      lane: { status: IN_TEST },
    });
    expect(dropCommand(ticket(CARRIER), { kind: 'beforeSubTicket', ticket: MONEY }, workspace())).toBeNull();
    expect(dropCommand(ticket(CACHING), { kind: 'beforeSubTicket', ticket: REMOVE_MAP }, workspace())).toBeNull();
  });
});

describe('changing a sub-ticket’s parent', () => {
  it('takes the new parent’s status, so its color follows the parent', () => {
    const moved = workspace();
    moved.profiles[0]!.tickets.push({ id: 'y', title: 'Other parent', status: DONE });
    expect(dropCommand(ticket(MONEY), { kind: 'intoTicket', ticket: 'y' }, moved)).toEqual({
      type: 'moveTicket',
      ticket: MONEY,
      place: { ticket: 'y' },
      index: 0,
      lane: { status: DONE },
    });
  });

  it('keeps the status when reordering within the same parent or when it already matches', () => {
    const same = workspace();
    const carrier = same.profiles[0]!.tickets.find((candidate) => candidate.id === CARRIER)!;
    carrier.children = [...(carrier.children ?? []), { id: 'z', title: 'Second child', status: REVIEW }];
    expect(dropCommand(ticket('z'), { kind: 'beforeSubTicket', ticket: MONEY }, same)).not.toHaveProperty('lane');
  });
});

describe('dropping notes and pinning', () => {
  it('reorders notes and moves them across profiles', () => {
    expect(dropCommand({ kind: 'note', note: STANDUP }, { kind: 'profile', profile: PERSONAL }, workspace())).toEqual({
      type: 'moveNote',
      note: STANDUP,
      profile: PERSONAL,
      index: 0,
    });
    expect(dropCommand({ kind: 'note', note: STANDUP }, { kind: 'notes', profile: TRABAJO, before: STANDUP }, workspace())).toBeNull();
  });

  it('pins on the pinned section and reorders pinned items', () => {
    const pinned = { ...workspace(), pinned: [{ ticket: CARRIER }, { note: STANDUP }] };
    expect(dropCommand(ticket(REMOVE_MAP), { kind: 'pinned' }, pinned)).toEqual({ type: 'pin', target: { ticket: REMOVE_MAP } });
    expect(dropCommand({ kind: 'note', note: STANDUP }, { kind: 'pinned', before: { ticket: CARRIER } }, pinned)).toEqual({
      type: 'movePinned',
      target: { note: STANDUP },
      index: 0,
    });
    expect(dropCommand({ kind: 'profile', profile: TRABAJO }, { kind: 'pinned' }, pinned)).toBeNull();
  });
});

describe('drop position from the pointer', () => {
  const at = (offsetY: number, offsetX = 0) => ({ offsetX, offsetY, height: 24 });
  const row = (id: string, expanded = true) => ({ ticket: id, expanded });
  const withExtra = () => {
    const ws = workspace();
    ws.profiles[0]!.tickets.splice(1, 0, { id: 'x', title: 'Extra', status: IN_TEST });
    return ws;
  };

  it('nests over the middle of a top-level row and lights the row up', () => {
    const hit = ticketRowHit(withExtra(), ticket('x'), row(CARRIER), at(12));
    expect(hit).toMatchObject({ target: { kind: 'intoTicket', ticket: CARRIER }, highlight: 'nest' });
    expect(hit?.edge).toBeUndefined();
  });

  it('puts a line before or after a row over its top or bottom quarter', () => {
    const ws = withExtra();
    ws.profiles[0]!.tickets.push({ id: 'y', title: 'Other', status: IN_TEST });
    expect(ticketRowHit(ws, ticket('y'), row('x'), at(2))).toMatchObject({
      target: { kind: 'lane', status: IN_TEST, before: 'x' },
      edge: 'top',
      level: 'top',
    });
    expect(ticketRowHit(ws, ticket('y'), row('x'), at(22))).toBeNull();
    expect(ticketRowHit(ws, ticket('x'), row('y'), at(2))).toMatchObject({ target: { kind: 'lane', before: 'y' }, edge: 'top' });
  });

  it('under a top-level row, far enough right nests with an indented line, else it stays top level', () => {
    const ws = withExtra();
    expect(ticketRowHit(ws, ticket(REMOVE_MAP), row('x', false), at(22, NEST_OFFSET_X + 1))).toMatchObject({
      target: { kind: 'intoTicket', ticket: 'x' },
      edge: 'bottom',
      level: 'sub',
    });
    expect(ticketRowHit(ws, ticket(REMOVE_MAP), row('x', false), at(22, 0))).toMatchObject({
      target: { kind: 'lane', status: IN_TEST },
      edge: 'bottom',
      level: 'top',
    });
  });

  it('below an open parent, the line goes before its first sub-ticket or under all of them', () => {
    const ws = withExtra();
    expect(ticketRowHit(ws, ticket('x'), row(CARRIER), at(22, NEST_OFFSET_X + 1))).toMatchObject({
      target: { kind: 'beforeSubTicket', ticket: MONEY },
      level: 'sub',
    });
    expect(ticketRowHit(ws, ticket(REMOVE_MAP), row(CARRIER), at(22, 0))).toMatchObject({
      target: { kind: 'lane', status: IN_TEST },
      edge: 'bottom',
      subtree: true,
    });
  });

  it('leaves the parent when dropped left of its last sub-ticket, and shows nothing for a ticket with sub-tickets', () => {
    const ws = withExtra();
    expect(ticketRowHit(ws, ticket(REMOVE_MAP), row(MONEY), at(22, UNNEST_OFFSET_X - 1))).toMatchObject({
      target: { kind: 'lane', status: IN_TEST, before: 'x' },
      level: 'top',
    });
    expect(ticketRowHit(ws, ticket(CARRIER), row(MONEY), at(4))).toBeNull();
    expect(ticketRowHit(ws, ticket('x'), row('x'), at(4))).toBeNull();
  });

  it('shows nothing for a drop that would change nothing', () => {
    expect(ticketRowHit(workspace(), ticket(REMOVE_MAP), row(REMOVE_MAP), at(12))).toBeNull();
    expect(laneHeaderHit(workspace(), ticket(ONBOARDING), { profile: TRABAJO, status: null }, at(12))).toBeNull();
    expect(laneHeaderHit(workspace(), ticket(ONBOARDING), { profile: TRABAJO, status: DONE }, at(12))).toMatchObject({
      highlight: 'group',
    });
  });

  it('places notes and pinned items before or after a row', () => {
    const ws = workspace();
    ws.profiles[0]!.notes.push({ id: 'n2', title: 'Second' });
    expect(noteRowHit(ws, { kind: 'note', note: 'n2' }, { profile: TRABAJO, note: STANDUP }, at(2))).toMatchObject({
      target: { kind: 'notes', before: STANDUP },
      edge: 'top',
    });
    ws.pinned = [{ ticket: CARRIER }, { note: STANDUP }];
    expect(pinnedRowHit(ws, ticket(CARRIER), { note: STANDUP }, at(22))).toMatchObject({ target: { kind: 'pinned' }, edge: 'bottom' });
    expect(pinnedRowHit(ws, ticket(ONBOARDING), { note: STANDUP }, at(2))).toMatchObject({
      target: { kind: 'pinned', before: { note: STANDUP } },
    });
  });
});
