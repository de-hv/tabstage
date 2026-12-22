import { emit } from '@tauri-apps/api/event';
import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { Snapshot } from './api/types';
import { appliedCommands, snapshotFixture } from './test/ipc';
import { MONEY, REMOVE_MAP, openRowMenu, openSettingsSection, renderApp, sidebar, treeRow } from './test/render';

const FRONTEND = '00000000-0000-0000-0000-000000000601';
const URGENT = '00000000-0000-0000-0000-000000000602';


async function openRemoveMap() {
  const rendered = await renderApp();
  await rendered.user.click(within(sidebar()).getByText('Remove map'));
  await screen.findByRole('main', { name: 'Remove map' });
  return rendered;
}

async function openPicker(user: Awaited<ReturnType<typeof renderApp>>['user']) {
  await user.click(screen.getByRole('button', { name: 'Add tags' }));
  return screen.findByRole('combobox', { name: 'Find or create a tag' });
}

describe('tag picker', () => {
  it('ticks and unticks tags without closing, and tells which are on', async () => {
    const { calls, user } = await openRemoveMap();
    const input = await openPicker(user);

    expect(screen.getByRole('option', { name: 'frontend', checked: true })).toBeTruthy();
    expect(screen.getByRole('option', { name: 'urgent', checked: false })).toBeTruthy();
    const names = screen.getAllByRole('option').map((option) => option.textContent);
    expect(names).toEqual(['frontend', 'Needs design', 'urgent', 'Edit tags…']);

    await user.click(screen.getByRole('option', { name: 'urgent' }));
    await user.click(screen.getByRole('option', { name: 'frontend' }));

    expect(appliedCommands(calls)).toEqual([
      { type: 'setTicketTag', ticket: REMOVE_MAP, tag: URGENT, on: true },
      { type: 'setTicketTag', ticket: REMOVE_MAP, tag: FRONTEND, on: false },
    ]);
    expect(input.isConnected).toBe(true);
  });

  it('creates a tag from what was typed, with the keyboard, and assigns it', async () => {
    const { calls, user } = await openRemoveMap();
    const input = await openPicker(user);

    await user.type(input, '  Backend ');
    expect(screen.getByRole('option', { name: 'Create “Backend”' })).toBeTruthy();
    await user.keyboard('{Enter}');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        expect.objectContaining({ type: 'addTag', name: 'Backend', ticket: REMOVE_MAP, color: expect.anything() }),
      ]),
    );
    await waitFor(() => expect((input as HTMLInputElement).value).toBe(''));
  });

  it('does not offer to create a name that exists in another case', async () => {
    const { user } = await openRemoveMap();
    const input = await openPicker(user);

    await user.type(input, 'URGENT');

    expect(screen.queryByRole('option', { name: /Create/ })).toBeNull();
    expect(screen.getByRole('option', { name: 'urgent' })).toBeTruthy();
  });

  it('closes with Escape and gives focus back to its button', async () => {
    const { user } = await openRemoveMap();
    await openPicker(user);

    await user.keyboard('{Escape}');

    await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Find or create a tag' })).toBeNull());
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Add tags' }));
  });

  it('opens Settings at the tags from "Edit tags…"', async () => {
    const { user } = await openRemoveMap();
    await openPicker(user);

    await user.click(screen.getByRole('option', { name: 'Edit tags…' }));

    expect(await screen.findByRole('heading', { name: 'Tags' })).toBeTruthy();
  });

  it('removes a tag from the ticket with its chip', async () => {
    const { calls, user } = await openRemoveMap();

    await user.click(screen.getByRole('button', { name: 'Remove tag frontend' }));

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketTag', ticket: REMOVE_MAP, tag: FRONTEND, on: false }]);
  });

  it('works in a sub-ticket’s own view', async () => {
    const { user } = await renderApp();
    await user.click(within(sidebar()).getByText('Money card'));

    expect(await screen.findByRole('button', { name: 'Remove tag urgent' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Add tags' }).textContent).toBe('+ #');
  });

  it('says how to start when there are no tags', async () => {
    const noTags = () => {
      const snapshot = snapshotFixture();
      delete snapshot.workspace.tags;
      for (const profile of snapshot.workspace.profiles) {
        for (const ticket of profile.tickets) {
          delete ticket.tags;
          for (const child of ticket.children ?? []) delete child.tags;
        }
      }
      return snapshot;
    };
    const { user } = await renderApp({ snapshot: noTags });
    await user.click(within(sidebar()).getByText('Remove map'));

    await user.click(await screen.findByRole('button', { name: 'Add tags' }));

    expect(await screen.findByText('Type a name to create your first tag.')).toBeTruthy();
  });
});

describe('tags in the sidebar', () => {
  it('keeps them out of the row, in its description and tooltip', async () => {
    await renderApp();

    const row = treeRow('Carrier Commissions');
    expect(row.querySelector('.tree-row__tags')).toBeNull();
    const name = within(row).getByRole('button', { name: 'CAR-5899 Carrier Commissions' });
    expect(name.getAttribute('aria-description')).toBe('Tags: frontend, urgent, Needs design');
    expect(name.getAttribute('title')).toContain('Tags: frontend, urgent, Needs design');
  });

  it('gives no description to a ticket without tags', async () => {
    await renderApp();

    const row = treeRow('Onboarding wiki');
    expect(within(row).getByRole('button', { name: 'Onboarding wiki' }).hasAttribute('aria-description')).toBe(false);
  });
});

describe('tags in search and in the menu', () => {
  it('finds tickets by tag in the search, and shows the matching tag first', async () => {
    const { user } = await renderApp();
    await act(async () => {
      await emit('open-palette');
    });
    const input = await screen.findByRole('combobox', { name: 'Search' });

    await user.type(input, 'needs design');

    const option = await screen.findByRole('option', { name: /Carrier Commissions/ });
    expect(screen.queryByRole('option', { name: /Remove map/ })).toBeNull();
    expect(option.querySelector('.tag-chip__name')?.textContent).toBe('Needs design');
  });

  it('toggles tags from the ticket menu, ticked ones marked', async () => {
    const { calls } = await renderApp();

    await openRowMenu('Remove map');
    fireEvent.click(screen.getByRole('menuitem', { name: 'Tags' }));
    const items = await screen.findAllByRole('menuitem', { name: /frontend|Needs design|urgent|Edit tags/ });
    expect(items.map((item) => item.textContent)).toEqual(['✓ frontend', 'Needs design', 'urgent', 'Edit tags…']);
    fireEvent.click(items[2]!);

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketTag', ticket: REMOVE_MAP, tag: URGENT, on: true }]);
    expect(MONEY).toBeTruthy();
  });
});

describe('tags in settings', () => {
  async function openSettings(snapshot?: () => Snapshot) {
    const rendered = await renderApp(snapshot ? { snapshot } : {});
    await openSettingsSection(rendered.user, 'Tags');
    return { ...rendered, list: await screen.findByRole('list', { name: 'Tags' }) };
  }

  it('lists the tags alphabetically with how many tickets have each, sub-tickets included', async () => {
    const { list } = await openSettings();

    const names = within(list)
      .getAllByRole('textbox')
      .map((input) => (input as HTMLInputElement).value);
    expect(names).toEqual(['frontend', 'Needs design', 'urgent']);
    expect(within(list).getAllByText(/tickets?$/).map((cell) => cell.textContent)).toEqual(['2 tickets', '1 ticket', '2 tickets']);
  });

  it('adds, renames and recolors a tag', async () => {
    const { calls, list, user } = await openSettings();

    await user.type(screen.getByRole('textbox', { name: 'Tag name' }), 'Backend{Enter}');
    const name = within(list).getByRole('textbox', { name: 'Name of frontend' });
    await user.clear(name);
    await user.type(name, 'web{Enter}');
    await user.click(within(list).getByRole('button', { name: 'Color of frontend' }));
    await user.click(await screen.findByRole('radio', { name: 'Teal' }));

    const commands = appliedCommands(calls);
    expect(commands[0]).toMatchObject({ type: 'addTag', name: 'Backend' });
    expect(commands.slice(1)).toEqual([
      { type: 'renameTag', tag: FRONTEND, name: 'web' },
      { type: 'setTagColor', tag: FRONTEND, color: 10 },
    ]);
  });

  it('deletes an unused tag right away and asks first for one in use', async () => {
    const unused = '00000000-0000-0000-0000-000000000699';
    const withUnused = () => {
      const snapshot = snapshotFixture();
      snapshot.workspace.tags!.push({ id: unused, name: 'zzz', color: 3 });
      return snapshot;
    };
    const { calls, list, user } = await openSettings(withUnused);

    await user.click(within(list).getByRole('button', { name: 'Delete tag zzz' }));
    await user.click(within(list).getByRole('button', { name: 'Delete tag urgent' }));
    const dialog = await screen.findByRole('alertdialog');
    expect(dialog.textContent).toContain('2 tickets have it');
    expect(dialog.textContent).toContain('keep everything else');
    fireEvent.click(within(dialog).getByRole('button', { name: 'Delete tag' }));

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        { type: 'removeTag', tag: unused },
        { type: 'removeTag', tag: URGENT },
      ]),
    );
  });

  it('shows no empty list when there are no tags', async () => {
    const noTags = () => {
      const snapshot = snapshotFixture();
      delete snapshot.workspace.tags;
      return snapshot;
    };
    const { user } = await renderApp({ snapshot: noTags });
    await openSettingsSection(user, 'Tags');

    expect(await screen.findByRole('heading', { name: 'Tags' })).toBeTruthy();
    expect(screen.queryByRole('list', { name: 'Tags' })).toBeNull();
    expect(screen.getByRole('textbox', { name: 'Tag name' })).toBeTruthy();
  });
});
