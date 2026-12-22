import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { Command, Snapshot } from './api/types';
import { appliedCommands, snapshotFixture } from './test/ipc';
import { CARRIER, DONE, IN_TEST, MONEY, REVIEW, clickMenuItem, openRowMenu, renderApp, sidebar, treeRow } from './test/render';

const url = (name: string) => `https://example.com/${name}`;

/** Adds three tickets to "In TEST", after Carrier Commissions (CAR-5899) and its Money card, which has no link. */
const withMore = () => {
  const snapshot = snapshotFixture();
  snapshot.workspace.profiles[0]!.tickets.push(
    { id: '00000000-0000-0000-0000-00000000e001', title: 'Alpha', status: IN_TEST, url: url('alpha') },
    { id: '00000000-0000-0000-0000-00000000e002', title: 'Beta', status: IN_TEST, url: url('beta') },
    { id: '00000000-0000-0000-0000-00000000e003', title: 'Gamma', status: IN_TEST },
  );
  return snapshot;
};

async function setup(handlers: Parameters<typeof renderApp>[0] = { snapshot: withMore, apply: withMore }) {
  const rendered = await renderApp(handlers);
  const writeText = vi.fn(() => Promise.resolve());
  Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
  const row = (title: string) => treeRow(title).querySelector<HTMLElement>('.tree-row__name')!;
  const click = async (title: string) => {
    await rendered.user.click(row(title));
    await screen.findByRole('main', { name: title });
  };
  const modified = async (title: string, key: 'Shift' | 'Meta') => {
    await rendered.user.keyboard(`{${key}>}`);
    await rendered.user.click(row(title));
    await rendered.user.keyboard(`{/${key}}`);
  };
  return { ...rendered, writeText, row, click, modified };
}

const ALPHA = '00000000-0000-0000-0000-00000000e001';
const BETA = '00000000-0000-0000-0000-00000000e002';

/** Like `setup`, with the status and type changes showing up in the snapshots that follow. */
async function setupApplying() {
  const current: Snapshot = withMore();
  const rendered = await setup({
    snapshot: () => structuredClone(current),
    apply: ({ command }) => {
      const change = command as Command;
      const all = current.workspace.profiles[0]!.tickets.flatMap((ticket) => [ticket, ...(ticket.children ?? [])]);
      for (const ticket of all) {
        if (change.type === 'setTicketsStatus' && change.tickets.includes(ticket.id)) ticket.status = change.status ?? undefined;
        if (change.type === 'setTicketsKind' && change.tickets.includes(ticket.id)) ticket.kind = change.kind;
      }
      return structuredClone(current);
    },
  });
  return rendered;
}

const focused = () => document.activeElement?.closest<HTMLElement>('[role="treeitem"]')?.dataset.selectId;

const marked = () => [...sidebar().querySelectorAll('[data-marked] .tree-row__text')].map((item) => item.textContent);
const status = () => screen.getByRole('contentinfo', { name: 'Status' }).textContent;

describe('selecting several tickets', () => {
  it('extends with ⇧↓ and copies the links in order with c', async () => {
    const { user, click, writeText } = await setup();
    await click('Carrier Commissions');

    await user.keyboard('{Shift>}{ArrowDown}{ArrowDown}{/Shift}');
    expect(marked()).toEqual(['Carrier Commissions', 'Money card', 'Alpha']);
    expect(status()).toContain('3 selected');
    expect(screen.getByRole('main', { name: 'Alpha' })).toBeTruthy();
    expect(document.activeElement?.textContent).toBe('Alpha');
    await user.keyboard('c');

    expect(writeText).toHaveBeenCalledWith(`https://jira.example.com/browse/CAR-5899\n${url('alpha')}`);
    expect(await screen.findByText('2 links copied (1 ticket has no link)')).toBeTruthy();
  });

  it('shrinks with ⇧↑ and stops at the edge of the status group', async () => {
    const { user, click } = await setup();
    await click('Beta');

    await user.keyboard('{Shift>}{ArrowDown}{ArrowDown}{/Shift}');
    expect(marked()).toEqual(['Beta', 'Gamma']);
    expect(screen.getByRole('main', { name: 'Gamma' })).toBeTruthy();

    await user.keyboard('{Shift>}{ArrowUp}{/Shift}');
    expect(marked()).toEqual([]);
    await user.keyboard('{Shift>}{ArrowUp}{ArrowUp}{/Shift}');
    expect(marked()).toEqual(['Money card', 'Alpha', 'Beta']);
  });

  it('selects a range with a Shift click, without opening on a modified double-click', async () => {
    const { calls, row, click, modified } = await setup();
    await click('Beta');

    await modified('Money card', 'Shift');
    fireEvent.doubleClick(row('Carrier Commissions'), { shiftKey: true });

    expect(marked()).toEqual(['Money card', 'Alpha', 'Beta']);
    expect(row('Alpha').closest('[role="treeitem"]')?.getAttribute('aria-selected')).toBe('true');
    expect(calls.some((call) => call.cmd === 'open_tab')).toBe(false);
  });

  it('toggles with ⌘ click out of order and copies in sidebar order', async () => {
    const { user, click, modified, writeText } = await setup();
    await click('Beta');

    await modified('Carrier Commissions', 'Meta');
    await modified('Alpha', 'Meta');
    expect(marked()).toEqual(['Carrier Commissions', 'Alpha', 'Beta']);
    await modified('Alpha', 'Meta');
    expect(marked()).toEqual(['Carrier Commissions', 'Beta']);
    expect(screen.getByRole('main', { name: 'Carrier Commissions' })).toBeTruthy();
    await user.keyboard('c');

    expect(writeText).toHaveBeenCalledWith(`https://jira.example.com/browse/CAR-5899\n${url('beta')}`);
  });

  it('starts over with a modified click in another status group', async () => {
    const { click, modified } = await setup();
    await click('Alpha');
    await modified('Beta', 'Shift');

    await modified('Remove map', 'Shift');

    expect(marked()).toEqual([]);
    expect(screen.getByRole('main', { name: 'Remove map' })).toBeTruthy();
  });

  it('is cleared by a plain click, a plain move and Esc', async () => {
    const { user, click, modified } = await setup();
    await click('Alpha');

    await modified('Beta', 'Shift');
    await click('Beta');
    expect(marked()).toEqual([]);

    await modified('Alpha', 'Shift');
    await user.keyboard('j');
    expect(marked()).toEqual([]);

    await modified('Gamma', 'Shift');
    expect(marked().length).toBeGreaterThan(1);
    await user.keyboard('{Escape}');
    expect(marked()).toEqual([]);
    expect(status()).not.toContain('selected');
  });

  it('leaves the clipboard alone when no selected ticket has a link', async () => {
    const { user, click, modified, writeText } = await setup();
    await click('Money card');
    await modified('Gamma', 'Meta');

    await user.keyboard('c');

    expect(await screen.findByText('None of the selected tickets has a link')).toBeTruthy();
    expect(writeText).not.toHaveBeenCalled();
  });

  it('copies them all from the menu of a selected row, even one without a link', async () => {
    const { click, modified, writeText } = await setup();
    await click('Alpha');
    await modified('Gamma', 'Shift');

    await openRowMenu('Gamma');
    expect(within(screen.getByRole('menu')).queryByRole('menuitem', { name: /^Copy link/ })).toBeNull();
    clickMenuItem(/^Copy 2 links/);

    expect(writeText).toHaveBeenCalledWith(`${url('alpha')}\n${url('beta')}`);
  });
});

describe('changing the selected tickets', () => {
  /** Alpha to Gamma, selected in an order other than the sidebar's, with Gamma shown. */
  const select = async () => {
    const rendered = await setupApplying();
    await rendered.click('Beta');
    await rendered.modified('Alpha', 'Meta');
    await rendered.modified('Gamma', 'Meta');
    return rendered;
  };
  const GAMMA = '00000000-0000-0000-0000-00000000e003';
  const all = [ALPHA, BETA, GAMMA];
  const picker = (name: string) => screen.getByRole('group', { name });

  it('sets the status of all from the picker, which keeps them selected', async () => {
    const { user, calls } = await select();

    await user.keyboard('s');
    const options = within(picker('Status · 3 tickets'));
    expect(options.getByRole('option', { name: /In TEST/ }).getAttribute('aria-selected')).toBe('true');
    await user.keyboard('1');

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketsStatus', tickets: all, status: REVIEW }]);
    await waitFor(() => expect(focused()).toBe(GAMMA));
    expect(marked()).toEqual(['Alpha', 'Beta', 'Gamma']);
  });

  it('sets the type of all from the picker, checked only when they share it', async () => {
    const { user, calls } = await select();

    await user.keyboard('t');
    expect(within(picker('Type · 3 tickets')).getByRole('option', { name: /ticket/ }).getAttribute('aria-selected')).toBe('true');
    await user.keyboard('2');
    await user.keyboard('t');

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketsKind', tickets: all, kind: expect.any(String) }]);
    expect(marked()).toEqual(['Alpha', 'Beta', 'Gamma']);
  });

  it('sets a numbered status on all, and does nothing when all have it', async () => {
    const { user, calls } = await select();

    await user.keyboard('2');
    expect(appliedCommands(calls)).toEqual([]);

    await user.keyboard('1');
    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketsStatus', tickets: all, status: REVIEW }]);
    await waitFor(() => expect(focused()).toBe(GAMMA));
    expect(marked()).toEqual(['Alpha', 'Beta', 'Gamma']);
  });

  it('steps all from the status of the shown ticket with ⇧→', async () => {
    const { user, calls } = await select();

    await user.keyboard('{Shift>}{ArrowRight}{/Shift}');

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketsStatus', tickets: all, status: DONE }]);
    await waitFor(() => expect(status()).toContain('3 selected'));
  });

  it('applies the status from the menu of a selected row to all', async () => {
    const { calls } = await select();

    await openRowMenu('Alpha');
    fireEvent.keyDown(screen.getByRole('menuitem', { name: /^Status \(3 tickets\)/ }), { key: 'ArrowRight' });
    expect(await screen.findByRole('menuitem', { name: /✓ In TEST/ })).toBeTruthy();
    clickMenuItem(/In review/);

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketsStatus', tickets: all, status: REVIEW }]);
    await waitFor(() => expect(marked()).toEqual(['Alpha', 'Beta', 'Gamma']));
    expect(screen.getByRole('main', { name: 'Gamma' })).toBeTruthy();
  });

  it('keeps the menu of a row outside the selection to that ticket', async () => {
    const { calls } = await select();

    await openRowMenu('Carrier Commissions');
    expect(screen.queryByRole('menuitem', { name: /tickets\)/ })).toBeNull();
    fireEvent.keyDown(screen.getByRole('menuitem', { name: /^Status/ }), { key: 'ArrowRight' });
    await screen.findByRole('menuitem', { name: /In review/ });
    clickMenuItem(/In review/);

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketStatus', ticket: CARRIER, status: REVIEW }]);
  });

  it('sends the single-ticket commands without a selection', async () => {
    const { user, calls, click } = await setupApplying();
    await click('Money card');

    await user.keyboard('1');
    await user.keyboard('t');
    expect(picker('Type')).toBeTruthy();
    await user.keyboard('2');

    expect(appliedCommands(calls)).toEqual([
      { type: 'setTicketStatus', ticket: MONEY, status: REVIEW },
      { type: 'setTicketKind', ticket: MONEY, kind: expect.any(String) },
    ]);
  });
});
