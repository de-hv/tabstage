import { screen, waitFor, within } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';

import type { Command } from './api/types';
import { laneId } from './lib/tree';
import { appError, appliedCommands, snapshotFixture } from './test/ipc';
import {
  CARRIER,
  DONE,
  IN_TEST,
  REMOVE_MAP,
  REVIEW,
  TRABAJO,
  footer,
  renderApp,
  renderFresh,
  row,
  selectedRow,
  tree,
} from './test/render';

const rowTexts = () =>
  within(tree())
    .getAllByRole('treeitem')
    .map((item) => item.textContent ?? '');

const header = (text: string) => row(new RegExp(`${text} · \\d`));
const footerText = () => footer().textContent ?? '';
const statusOf = (name: RegExp) => row(name).querySelector('.row__status')?.textContent;

beforeEach(() => localStorage.clear());

describe('status lanes', () => {
  it('lists one lane per status in workflow order, with no status last, then the notes', async () => {
    await renderFresh();

    expect(rowTexts()).toEqual([
      '▾In review · 1',
      '■CAR-6163Remove map',
      '▾In TEST · 1',
      '▾🧪CAR-5899Carrier Commissions0/1',
      '■CAR-6020Money card',
      '▾No status · 1',
      '■Onboarding wiki',
      '≡Standup notes',
    ]);
    expect(within(tree()).getByText('── notes')).toBeTruthy();
  });

  it('hides the lanes without tickets, and the "No status" lane when it is empty', async () => {
    const tagged = () => {
      const snapshot = snapshotFixture();
      snapshot.workspace.profiles[0]!.tickets[2]!.status = DONE;
      return snapshot;
    };
    await renderFresh({ snapshot: tagged });

    const headers = rowTexts().filter((text) => text.includes(' · '));
    expect(headers).toEqual(['▾In review · 1', '▾In TEST · 1', '▾Done · 1']);
  });

  it('counts a ticket with an unknown status under "No status"', async () => {
    const unknown = () => {
      const snapshot = snapshotFixture();
      snapshot.workspace.profiles[0]!.tickets[2]!.status = '00000000-0000-0000-0000-00000000ffff';
      return snapshot;
    };
    await renderFresh({ snapshot: unknown });

    expect(header('No status').textContent).toContain('1');
    expect(row(/Onboarding wiki/)).toBeTruthy();
  });

  it('colors the status name and makes headers selectable rows', async () => {
    const { user } = await renderFresh();

    await user.keyboard('j');

    expect(selectedRow()?.textContent).toBe('▾In TEST · 1');
    expect(selectedRow()?.getAttribute('aria-expanded')).toBe('true');
    expect(
      (header('In TEST').querySelector('.row__lane span') as HTMLElement).style.color,
    ).toBe('var(--profile-0)');
  });

  it('folds with h, unfolds with l and goes to the first ticket with l again', async () => {
    const { user } = await renderFresh();

    await user.keyboard('jh');
    expect(header('In TEST').textContent).toBe('▸In TEST · 1');
    expect(within(tree()).queryByText('Carrier Commissions')).toBeNull();
    await user.keyboard('l');
    expect(header('In TEST').textContent).toBe('▾In TEST · 1');
    await user.keyboard('l');
    expect(selectedRow()?.textContent).toContain('Carrier Commissions');
    await user.keyboard('hh');
    expect(selectedRow()?.textContent).toBe('▾In TEST · 1');
  });

  it('folds with Enter and with a click, and remembers it across reloads', async () => {
    const { user } = await renderFresh();

    await user.keyboard('j{Enter}');
    expect(within(tree()).queryByText('Carrier Commissions')).toBeNull();
    expect(JSON.parse(localStorage.getItem('tabstage.tree')!)).toMatchObject({
      [laneId(TRABAJO, IN_TEST)]: false,
    });
    await user.click(header('In TEST'));
    expect(within(tree()).getByText('Carrier Commissions')).toBeTruthy();
    await user.click(header('In review'));
    expect(within(tree()).queryByText('Remove map')).toBeNull();
  });

  it('starts with the lanes the last session folded', async () => {
    localStorage.setItem('tabstage.tree', JSON.stringify({ [laneId(TRABAJO, REVIEW)]: false }));
    await renderFresh();

    expect(header('In review').textContent).toBe('▸In review · 1');
    expect(within(tree()).queryByText('Remove map')).toBeNull();
    expect(within(tree()).getByText('Carrier Commissions')).toBeTruthy();
  });

  it('puts top-level tickets one level in and leaves their status to the lane', async () => {
    await renderFresh();

    expect(statusOf(/Carrier Commissions/)).toBe('');
    expect(statusOf(/Money card/)).toBe('');
    expect(
      (row(/Carrier Commissions/).querySelector('.row__indent') as HTMLElement).style.width,
    ).toBe('2ch');
  });

  it('says the status of a sub-ticket in another status than its parent', async () => {
    const mixed = () => {
      const snapshot = snapshotFixture();
      snapshot.workspace.profiles[0]!.tickets[0]!.children![0]!.status = REVIEW;
      return snapshot;
    };
    await renderFresh({ snapshot: mixed });

    expect(statusOf(/Money card/)).toBe('In review');
    expect(statusOf(/Carrier Commissions/)).toBe('');
  });

  it('keeps the lanes that hold a match, expanded, and hides the others', async () => {
    const { user } = await renderFresh();
    await user.click(header('In TEST'));
    await user.click(header('In TEST'));
    await user.keyboard('h');

    await user.keyboard('/money{Enter}');

    expect(rowTexts().filter((text) => text.includes(' · '))).toEqual(['▾In TEST · 1']);
    expect(within(tree()).getByText('Money card')).toBeTruthy();
  });
});

describe('changing the status', () => {
  const movedTo = (status: string) => (args: Record<string, unknown>) => {
    const command = args.command as Command;
    const snapshot = snapshotFixture();
    if (command.type === 'setTicketStatus') {
      snapshot.workspace.profiles[0]!.tickets[1]!.status = status;
    }
    return snapshot;
  };

  it('moves a top-level ticket to the other lane and keeps it selected', async () => {
    const { user } = await renderFresh({ apply: movedTo(IN_TEST) });
    await user.click(row(/Remove map/));

    await user.keyboard('>');

    await waitFor(() => expect(header('In TEST').textContent).toBe('▾In TEST · 2'));
    expect(rowTexts().some((text) => text.includes('In review'))).toBe(false);
    expect(selectedRow()?.textContent).toContain('Remove map');
    expect(selectedRow()?.getAttribute('aria-level')).toBe('2');
  });

  it('opens a folded lane when a ticket moves into it', async () => {
    const { user } = await renderFresh({ apply: movedTo(IN_TEST) });
    await user.click(header('In TEST'));
    expect(within(tree()).queryByText('Carrier Commissions')).toBeNull();
    await user.click(row(/Remove map/));

    await user.keyboard('>');

    expect(await within(tree()).findByText('Carrier Commissions')).toBeTruthy();
    expect(header('In TEST').textContent).toBe('▾In TEST · 2');
  });
});

describe('creating in a lane', () => {
  const add = async (user: Awaited<ReturnType<typeof renderFresh>>['user'], text: string) =>
    user.type(screen.getByRole('textbox', { name: 'new ticket' }), `${text}{Enter}`);

  it('adds with the status of the lane header', async () => {
    const { calls, user } = await renderFresh();
    await user.click(header('In TEST'));

    await user.keyboard('a');
    await add(user, 'Fresh');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTicket',
      place: { profile: TRABAJO },
      title: 'Fresh',
      status: IN_TEST,
    });
  });

  it('adds without a status on the "No status" header', async () => {
    const { calls, user } = await renderFresh();
    await user.click(header('No status'));

    await user.keyboard('a');
    await add(user, 'Loose');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTicket',
      place: { profile: TRABAJO },
      status: null,
    });
  });

  it('adds a sibling with the status of a top-level ticket', async () => {
    const { calls, user } = await renderFresh();
    await user.click(row(/Remove map/));

    await user.keyboard('a');
    await add(user, 'Sibling');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTicket',
      place: { profile: TRABAJO },
      status: REVIEW,
    });
  });

  it('adds a sibling of a sub-ticket under the same parent', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('ja');
    await add(user, 'Sibling');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTicket',
      place: { ticket: CARRIER },
    });
  });

  it('asks for a ticket instead of adding a sub-ticket to a header', async () => {
    const { calls, user } = await renderFresh();
    await user.click(header('In TEST'));

    await user.keyboard('A');

    expect(footerText()).toContain('Select a ticket to add a sub-ticket');
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(appliedCommands(calls)).toEqual([]);
  });
});

describe('a lane header selected', () => {
  it.each(['s', 't', 'T', 'e', 'o', 'd', 'r', 'm', 'p', 'i', 'K', 'L', '>', '<'])(
    'says to select a ticket on %s instead of failing silently',
    async (key) => {
      const { calls, user } = await renderFresh();
      await user.click(header('In TEST'));
      await user.click(header('In TEST'));

      await user.keyboard(key);

      expect(footerText()).toContain('Select a ticket first');
      expect(screen.queryByRole('dialog')).toBeNull();
      expect(appliedCommands(calls)).toEqual([]);
    },
  );

  it('shows the fold, add and help hints', async () => {
    const { user } = await renderFresh();
    await user.click(header('In TEST'));

    const hints = [...footer().querySelectorAll('.footer__hint')].map((hint) =>
      hint.textContent?.replace(/\s+/g, ' ').trim(),
    );

    expect(hints).toEqual(['⏎/h/l fold', 'a add here', '? help']);
  });
});

describe('a new status from the main screen', () => {
  /** Answers `addStatus` with the workspace holding the status, then `setTicketStatus`. */
  const workflow = () => {
    const snapshot = snapshotFixture();
    return (args: Record<string, unknown>) => {
      const command = args.command as Command;
      if (command.type === 'addStatus') {
        snapshot.workspace.statuses.push({ id: NEW_STATUS, name: command.name, color: command.color });
      } else if (command.type === 'setTicketStatus') {
        for (const ticket of snapshot.workspace.profiles[0]!.tickets)
          if (ticket.id === command.ticket && command.status) ticket.status = command.status;
      }
      return structuredClone(snapshot);
    };
  };
  const NEW_STATUS = '00000000-0000-0000-0000-000000000599';

  it('creates it from the status popup, assigns it and shows its lane', async () => {
    const { calls, user } = await renderFresh({ apply: workflow() });
    await user.click(row(/Remove map/));

    await user.keyboard('s');
    const popup = screen.getByRole('dialog', { name: 'status' });
    expect(within(popup).getAllByRole('option').at(-1)?.textContent).toBe('n+ new status…');
    await user.keyboard('n');
    await user.type(screen.getByRole('textbox', { name: 'new status' }), 'Blocked{Enter}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'addStatus', name: 'Blocked', color: 5 },
      { type: 'setTicketStatus', ticket: REMOVE_MAP, status: NEW_STATUS },
    ]);
    await waitFor(() => expect(header('Blocked').textContent).toBe('▾Blocked · 1'));
    expect(rowTexts().some((text) => text.includes('In review'))).toBe(false);
    expect(selectedRow()?.textContent).toContain('Remove map');
  });

  it('takes the next palette color not used by a status', async () => {
    const { calls, user } = await renderFresh({ apply: workflow() });
    await user.click(row(/Remove map/));

    await user.keyboard('sn');
    await user.type(screen.getByRole('textbox', { name: 'new status' }), 'Blocked{Enter}');

    expect(appliedCommands(calls)[0]).toMatchObject({ type: 'addStatus', color: 5 });
  });

  it('refuses a duplicate name in the prompt, as Settings does', async () => {
    const { calls, user } = await renderFresh({
      apply: () => {
        throw appError('invalid', 'That status already exists');
      },
    });
    await user.click(row(/Remove map/));

    await user.keyboard('sn');
    await user.type(screen.getByRole('textbox', { name: 'new status' }), 'Done{Enter}');

    expect((await screen.findByRole('alert')).textContent).toBe('That status already exists');
    expect(appliedCommands(calls)).toHaveLength(1);
  });

  it('is a palette command and a key', async () => {
    const { calls, user } = await renderFresh({ apply: workflow() });
    await user.click(row(/Remove map/));

    await user.keyboard('{Meta>}k{/Meta}');
    await user.type(screen.getByRole('textbox', { name: 'Search' }), 'new status{Enter}');
    await user.type(screen.getByRole('textbox', { name: 'new status' }), 'Blocked{Enter}');

    expect(appliedCommands(calls)[0]).toMatchObject({ type: 'addStatus', name: 'Blocked' });
    await user.keyboard('S');
    expect(screen.getByRole('textbox', { name: 'new status' })).toBeTruthy();
  });

  it('only creates the status when a lane header is selected', async () => {
    const { calls, user } = await renderFresh({ apply: workflow() });
    await user.click(header('In TEST'));

    await user.keyboard('S');
    await user.type(screen.getByRole('textbox', { name: 'new status' }), 'Blocked{Enter}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'addStatus', name: 'Blocked', color: 5 },
    ]);
  });
});
