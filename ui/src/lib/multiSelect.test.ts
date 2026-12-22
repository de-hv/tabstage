import { describe, expect, it } from 'vitest';

import { snapshotFixture } from '../test/ipc';
import { CARRIER, MONEY, ONBOARDING, REMOVE_MAP } from '../test/render';
import { actedOn, clickModifier, kindCommand, linkList, markedTickets, rangeBetween, statusCommand } from './multiSelect';

const workspace = snapshotFixture().workspace;
const ids = (tickets: { id: string }[]) => tickets.map((ticket) => ticket.id);

describe('markedTickets', () => {
  it('keeps the sidebar order, with sub-tickets after their parent', () => {
    expect(ids(markedTickets(workspace, [MONEY, CARRIER], MONEY))).toEqual([CARRIER, MONEY]);
  });

  it('drops tickets of other groups and ids that no longer exist', () => {
    expect(ids(markedTickets(workspace, [CARRIER, REMOVE_MAP, 'gone', MONEY], CARRIER))).toEqual([CARRIER, MONEY]);
  });

  it('is empty without the shown ticket or with fewer than two', () => {
    expect(markedTickets(workspace, [CARRIER, MONEY], ONBOARDING)).toEqual([]);
    expect(markedTickets(workspace, [CARRIER, MONEY], null)).toEqual([]);
    expect(markedTickets(workspace, [CARRIER, REMOVE_MAP], CARRIER)).toEqual([]);
  });
});

describe('rangeBetween', () => {
  it('goes either way from the anchor', () => {
    expect(rangeBetween(['a', 'b', 'c', 'd'], 'c', 'a')).toEqual(['a', 'b', 'c']);
    expect(rangeBetween(['a', 'b', 'c', 'd'], 'b', 'd')).toEqual(['b', 'c', 'd']);
    expect(rangeBetween(['a', 'b'], 'x', 'b')).toBeNull();
  });
});

describe('linkList', () => {
  const ticket = (id: string, url?: string) => ({ id, title: id, ...(url ? { url } : {}) });

  it('lists one address per line and counts the tickets without one', () => {
    expect(linkList([ticket('a', 'https://a'), ticket('b', 'https://b')])).toEqual({ text: 'https://a\nhttps://b', notice: '2 links copied' });
    expect(linkList([ticket('a', 'https://a'), ticket('b')]).notice).toBe('1 link copied (1 ticket has no link)');
    expect(linkList([ticket('a', 'https://a'), ticket('b'), ticket('c')]).notice).toBe('1 link copied (2 tickets have no link)');
    expect(linkList([ticket('a'), ticket('b')])).toEqual({ text: null, notice: 'None of the selected tickets has a link' });
  });
});

describe('acting on a selection', () => {
  it('falls back to the shown ticket, and sends the plural command only for several', () => {
    expect(actedOn([], 'a')).toEqual(['a']);
    expect(actedOn(['a', 'b'], 'b')).toEqual(['a', 'b']);
    expect(statusCommand(['a'], null)).toEqual({ type: 'setTicketStatus', ticket: 'a', status: null });
    expect(statusCommand(['a', 'b'], 's')).toEqual({ type: 'setTicketsStatus', tickets: ['a', 'b'], status: 's' });
    expect(kindCommand(['a'], 'bug')).toEqual({ type: 'setTicketKind', ticket: 'a', kind: 'bug' });
    expect(kindCommand(['a', 'b'], 'bug')).toEqual({ type: 'setTicketsKind', tickets: ['a', 'b'], kind: 'bug' });
  });
});

describe('clickModifier', () => {
  it('toggles with ⌘ on macOS and Ctrl on Linux, and selects a range with Shift', () => {
    const none = { shiftKey: false, metaKey: false, ctrlKey: false };

    expect(clickModifier({ ...none, metaKey: true }, 'mac')).toBe('toggle');
    expect(clickModifier({ ...none, ctrlKey: true }, 'mac')).toBeNull();
    expect(clickModifier({ ...none, ctrlKey: true }, 'linux')).toBe('toggle');
    expect(clickModifier({ ...none, shiftKey: true }, 'linux')).toBe('range');
    expect(clickModifier(none, 'mac')).toBeNull();
  });
});
