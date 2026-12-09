import { describe, expect, it } from 'vitest';

import { snapshotFixture } from '../test/ipc';
import { CARRIER, MONEY, STANDUP, TRABAJO } from '../test/render';
import {
  findTicket,
  mentionsOf,
  statusWidth,
  pinnedIndex,
  pinnedItems,
  ticketsByKey,
} from './workspace';

const workspace = () => snapshotFixture().workspace;

describe('lookups', () => {
  it('finds tickets and sub-tickets with what holds them', () => {
    expect(findTicket(workspace(), MONEY)).toMatchObject({
      profile: { id: TRABAJO },
      parent: { id: CARRIER },
    });
    expect(findTicket(workspace(), CARRIER)?.parent).toBeUndefined();
    expect(findTicket(workspace(), 'nope')).toBeNull();
  });

  it('finds the notes that mention a key, whole words only', () => {
    expect(mentionsOf(workspace(), 'CAR-6163').map(({ note }) => note.id)).toEqual([STANDUP]);
    expect(mentionsOf(workspace(), 'CAR-616')).toEqual([]);
    expect(mentionsOf(workspace(), undefined)).toEqual([]);
  });

  it('maps keys in upper case to their tickets', () => {
    const keys = ticketsByKey(workspace());
    expect(keys.get('CAR-6020')?.id).toBe(MONEY);
    expect(keys.size).toBe(3);
  });
});

describe('pinned', () => {
  it('lists pinned items that still exist, in order', () => {
    const changed = {
      ...workspace(),
      pinned: [{ note: STANDUP }, { ticket: 'gone' }, { ticket: MONEY }],
    };
    expect(pinnedItems(changed).map((entry) => [entry.kind, entry.item.id])).toEqual([
      ['note', STANDUP],
      ['ticket', MONEY],
    ]);
    expect(pinnedIndex(changed, { ticket: MONEY })).toBe(2);
    expect(pinnedIndex(changed, { note: MONEY })).toBe(-1);
  });
});

describe('statusWidth', () => {
  const named = (...names: string[]) => ({
    statuses: names.map((name) => ({ id: name, name, color: 1 })),
  });

  it('fits the longest name', () => {
    expect(statusWidth(named('Done', 'In review'))).toBe(9);
  });

  it('stops at 14 cells', () => {
    expect(statusWidth(named('Waiting for the customer'))).toBe(14);
  });

  it('is 0 without statuses', () => {
    expect(statusWidth(named())).toBe(0);
  });
});
