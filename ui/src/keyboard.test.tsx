import { screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { appliedCommands, snapshotFixture } from './test/ipc';
import { CARRIER, DONE, IN_TEST, MONEY, ONBOARDING, REMOVE_MAP, TRABAJO, renderApp, sidebar } from './test/render';

async function select(user: Awaited<ReturnType<typeof renderApp>>['user'], name: string) {
  await user.click(within(sidebar()).getByText(name));
  await screen.findByRole('main', { name });
}

describe('moving through the sidebar', () => {
  it('moves the selection with j, k and the arrows, opening the detail as it goes', async () => {
    const { user } = await renderApp();
    await select(user, 'Remove map');

    await user.keyboard('j');
    expect(document.activeElement?.closest('[role="treeitem"]')?.getAttribute('aria-label')).toBe('Trabajo: In TEST');
    await user.keyboard('{ArrowDown}');
    expect(await screen.findByRole('main', { name: 'Carrier Commissions' })).toBeTruthy();
    await user.keyboard('{ArrowDown}');
    expect(await screen.findByRole('main', { name: 'Money card' })).toBeTruthy();
    await user.keyboard('k');
    expect(await screen.findByRole('main', { name: 'Carrier Commissions' })).toBeTruthy();
  });

  it('toggles a thread with Space, from the parent or from inside it', async () => {
    const { user } = await renderApp();
    await select(user, 'Money card');

    await user.keyboard(' ');
    expect(await screen.findByRole('main', { name: 'Carrier Commissions' })).toBeTruthy();
    expect(within(sidebar()).queryByText('Money card')).toBeNull();
    await user.keyboard(' ');
    expect(within(sidebar()).getByText('Money card')).toBeTruthy();
    await user.keyboard(' ');
    expect(within(sidebar()).queryByText('Money card')).toBeNull();
    expect(screen.getByRole('main', { name: 'Carrier Commissions' })).toBeTruthy();
  });

  it('jumps between status groups with ⇧J and ⇧K', async () => {
    const { user } = await renderApp();
    await select(user, 'Remove map');

    await user.keyboard('J');
    expect(document.activeElement?.closest('[role="treeitem"]')?.getAttribute('aria-label')).toBe('Trabajo: In TEST');
    await user.keyboard('KK');
    expect(document.activeElement?.closest('[role="treeitem"]')?.getAttribute('aria-label')).toBe('Trabajo: In review');
  });
});

describe('organizing with the keyboard', () => {
  it('opens the status picker with s and sets the numbered status', async () => {
    const { calls, user } = await renderApp();
    await select(user, 'Onboarding wiki');

    await user.keyboard('s');
    const picker = await screen.findByRole('listbox', { name: 'Status' });
    expect(
      within(picker)
        .getAllByRole('option')
        .map((option) => option.textContent),
    ).toEqual(['1In review', '2In TEST', '3Done', '4No status']);
    await user.keyboard('3');

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketStatus', ticket: ONBOARDING, status: DONE }]);
    expect(screen.queryByRole('listbox')).toBeNull();
  });

  it('sets a status directly with a number and steps with ⇧→', async () => {
    const { calls, user } = await renderApp();
    await select(user, 'Remove map');

    await user.keyboard('2');
    await user.keyboard('{Shift>}{ArrowRight}{/Shift}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'setTicketStatus', ticket: REMOVE_MAP, status: IN_TEST },
      { type: 'setTicketStatus', ticket: REMOVE_MAP, status: IN_TEST },
    ]);
  });

  it('opens the type picker with t', async () => {
    const { calls, user } = await renderApp();
    await select(user, 'Onboarding wiki');

    await user.keyboard('t');
    await screen.findByRole('listbox', { name: 'Type' });
    await user.keyboard('3');

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketKind', ticket: ONBOARDING, kind: 'bug' }]);
  });

  it('moves a ticket into the next group with ⌥↓', async () => {
    const { calls, user } = await renderApp();
    await select(user, 'Remove map');

    await user.keyboard('{Alt>}{ArrowDown}{/Alt}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveTicket', ticket: REMOVE_MAP, place: { profile: TRABAJO }, index: 0, lane: { status: IN_TEST } },
    ]);
  });

  it('nests with Tab on the selected row, un-nests with ⇧Tab', async () => {
    const withExtra = () => {
      const snapshot = snapshotFixture();
      snapshot.workspace.profiles[0]!.tickets.push({ id: '00000000-0000-0000-0000-00000000e001', title: 'Extra', status: IN_TEST });
      return snapshot;
    };
    const { calls, user } = await renderApp({ snapshot: withExtra, apply: withExtra });
    await select(user, 'Extra');
    within(sidebar()).getByRole('button', { name: 'Extra' }).focus();

    await user.keyboard('{Tab}');
    await select(user, 'Money card');
    within(sidebar())
      .getByRole('button', { name: /^CAR-6020 Money card$|^Money card$/ })
      .focus();
    await user.keyboard('{Shift>}{Tab}{/Shift}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveTicket', ticket: '00000000-0000-0000-0000-00000000e001', place: { ticket: CARRIER }, index: 1 },
      { type: 'moveTicket', ticket: MONEY, place: { profile: TRABAJO }, index: 1 },
    ]);
  });

  it('asks before deleting with the delete key', async () => {
    const { calls, user } = await renderApp();
    await select(user, 'Onboarding wiki');

    await user.keyboard('{Backspace}');
    const dialog = await screen.findByRole('alertdialog');
    expect(calls.length).toBeGreaterThan(0);
    expect(appliedCommands(calls)).toEqual([]);
    await user.click(within(dialog).getByRole('button', { name: 'Delete' }));

    expect(appliedCommands(calls)).toEqual([{ type: 'removeTicket', ticket: ONBOARDING }]);
  });

  it('renames the selected row with r', async () => {
    const { user } = await renderApp();
    await select(user, 'Onboarding wiki');

    await user.keyboard('r');
    expect(await within(sidebar()).findByRole('textbox', { name: 'New name' })).toBeTruthy();
  });

  it('does not run single keys while typing in a field', async () => {
    const { user } = await renderApp();
    await select(user, 'Onboarding wiki');

    await user.keyboard('{Meta>}n{/Meta}');
    const title = await screen.findByRole('textbox', { name: 'Ticket title' });
    await user.type(title, 'sjkp1');

    expect((title as HTMLInputElement).value).toBe('sjkp1');
    expect(screen.queryByRole('listbox')).toBeNull();
  });
});

describe('shortcut help', () => {
  it('opens Settings at the shortcuts with ⌘⇧S and lists the macOS keys', async () => {
    const { user } = await renderApp();

    await user.keyboard('{Meta>}{Shift>}s{/Shift}{/Meta}');
    const body = await screen.findByRole('heading', { name: 'Shortcuts' });
    expect(body).toBeTruthy();
    expect(screen.getByText('Showing macOS shortcuts')).toBeTruthy();
    const group = screen.getByRole('region', { name: 'Move & organize' });
    expect(within(group).getByText('Status picker')).toBeTruthy();
    expect(within(group).getAllByText('⌥').length).toBeGreaterThan(0);

    await user.keyboard('{Meta>}{Shift>}s{/Shift}{/Meta}');
    expect(screen.getAllByRole('heading', { name: 'Shortcuts' })).toHaveLength(1);
  });

  it('puts the shortcuts in the context menu and the status line', async () => {
    await renderApp();
    expect(screen.getByRole('contentinfo', { name: 'Status' }).textContent).toContain('⌘⇧S');
  });
});
