import { emit } from '@tauri-apps/api/event';
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';

import type { Snapshot } from './api/types';
import { TagLine } from './components/TagChip';
import { appliedCommands, snapshotFixture } from './test/ipc';
import { CARRIER, MONEY, ONBOARDING, REMOVE_MAP, dragAt, openRowMenu, renderApp, sidebar, treeRow } from './test/render';

const FRONTEND = '00000000-0000-0000-0000-000000000601';
const URGENT = '00000000-0000-0000-0000-000000000602';

const column = (name: string) => within(screen.getByRole('list', { name: 'Status board' })).getByRole('listitem', { name });
const tagsLine = (row: HTMLElement) => row.querySelector<HTMLElement>('.tree-row__tags');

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

  it('works in a sub-ticket’s own view, and the parent lists its tags as marks', async () => {
    const { user } = await renderApp();
    await user.click(within(sidebar()).getByRole('button', { name: 'Expand Carrier Commissions' }));
    await user.click(within(sidebar()).getByText('Money card'));

    expect(await screen.findByRole('button', { name: 'Remove tag urgent' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Add tags' }).textContent).toBe('Add');

    await user.click(within(sidebar()).getByText('Carrier Commissions'));
    expect(await screen.findByRole('img', { name: 'Tags: urgent' })).toBeTruthy();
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
  it('shows a second line inside the ticket’s block, and keeps the row’s name', async () => {
    await renderApp();

    const row = treeRow('Carrier Commissions');
    expect(tagsLine(row)?.textContent).toBe('frontendurgentNeeds design');
    const name = within(row).getByRole('button', { name: 'CAR-5899 Carrier Commissions' });
    expect(name.getAttribute('aria-description')).toBe('Tags: frontend, urgent, Needs design');
    expect(name.getAttribute('title')).toContain('Tags: frontend, urgent, Needs design');
    expect(tagsLine(row)?.getAttribute('aria-hidden')).toBe('true');
    // The second line is no tab stop.
    expect(row.querySelectorAll('[tabindex]').length).toBe(row.querySelectorAll('.tree-row__name[tabindex]').length);
  });

  it('keeps a single line for a ticket without tags', async () => {
    await renderApp();

    const row = treeRow('Onboarding wiki');
    expect(tagsLine(row)).toBeNull();
    expect(row.getAttribute('data-kind')).toBe('ticket');
    expect(within(row).getByRole('button', { name: 'Onboarding wiki' }).hasAttribute('aria-description')).toBe(false);
  });

  it('gives a sub-ticket its own block with its own tags', async () => {
    const { user } = await renderApp();
    await user.click(within(sidebar()).getByRole('button', { name: 'Expand Carrier Commissions' }));

    const child = treeRow('Money card');
    expect(tagsLine(child)?.textContent).toBe('urgent');
    expect(child.getAttribute('data-kind')).toBe('ticket');
    expect(child.style.getPropertyValue('--depth')).toBe('2');
    expect(treeRow('Carrier Commissions').contains(child)).toBe(false);
  });

  it('shows the tags of pinned tickets, keeping the status tint', async () => {
    const pinned = (...tickets: string[]): Snapshot => {
      const snapshot = snapshotFixture();
      snapshot.workspace.pinned = tickets.map((ticket) => ({ ticket }));
      return snapshot;
    };
    await renderApp({ snapshot: () => pinned(REMOVE_MAP, ONBOARDING) });

    const section = within(sidebar()).getByRole('region', { name: 'Pinned' });
    const rows = [...section.querySelectorAll<HTMLElement>('.pinned__row')];
    expect(rows).toHaveLength(2);
    expect(tagsLine(rows[0]!)?.textContent).toBe('frontend');
    expect(rows[0]!.hasAttribute('data-lane')).toBe(true);
    expect(tagsLine(rows[1]!)).toBeNull();
  });

  it('shows the ticket when its tag line is clicked, like the name', async () => {
    const { user } = await renderApp();

    await user.click(tagsLine(treeRow('Carrier Commissions'))!);

    expect(await screen.findByRole('main', { name: 'Carrier Commissions' })).toBeTruthy();
  });

  it('measures the drop on the whole two-line block', async () => {
    const { calls } = await renderApp();
    const block = treeRow('Carrier Commissions');

    // 20 px of a 50 px block is its middle: the ticket nests. In a one-line row it would be the bottom edge.
    dragAt(treeRow('Remove map'), block, 20, 50);
    dragAt(treeRow('Remove map'), block, 46, 50);

    const commands = appliedCommands(calls);
    expect(commands[0]).toMatchObject({ type: 'moveTicket', ticket: REMOVE_MAP, place: { ticket: CARRIER } });
    expect(commands[1]).toMatchObject({ type: 'moveTicket', ticket: REMOVE_MAP, place: { profile: expect.anything() } });
  });
});

describe('TagLine', () => {
  const tags = [
    { id: 'a', name: 'alpha', color: 1 },
    { id: 'b', name: 'beta', color: 2 },
    { id: 'c', name: 'gamma', color: 3 },
  ];
  const original = {
    client: Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientWidth'),
    offset: Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetWidth'),
    observer: globalThis.ResizeObserver,
  };

  /** Names are 60 px wide and "+n" 20 px; the line is `width.current` px. */
  function mockWidths(width: { current: number }) {
    Object.defineProperty(HTMLElement.prototype, 'clientWidth', {
      configurable: true,
      get(this: HTMLElement) {
        return this.classList.contains('tag-line') ? width.current : 0;
      },
    });
    Object.defineProperty(HTMLElement.prototype, 'offsetWidth', {
      configurable: true,
      get(this: HTMLElement) {
        if (!this.hasAttribute('data-measure')) return 0;
        return this.classList.contains('tag-line__more') ? 20 : 60;
      },
    });
  }

  afterEach(() => {
    for (const [name, saved] of [['clientWidth', original.client], ['offsetWidth', original.offset]] as const) {
      if (saved) Object.defineProperty(HTMLElement.prototype, name, saved);
      else delete (HTMLElement.prototype as unknown as Record<string, unknown>)[name];
    }
    globalThis.ResizeObserver = original.observer as typeof ResizeObserver;
  });

  const visible = (container: HTMLElement) =>
    [...container.querySelectorAll('.tag-line > .tag-line__item, .tag-line > .tag-line__more')].map((node) => node.textContent);

  it('shows every name when no width can be measured', () => {
    const { container } = render(<TagLine tags={tags} />);

    expect(visible(container)).toEqual(['alpha', 'beta', 'gamma']);
  });

  it('shows the whole names that fit and "+n" for the rest', () => {
    mockWidths({ current: 160 });
    const { container } = render(<TagLine tags={tags} />);

    expect(visible(container)).toEqual(['alpha', 'beta', '+1']);
  });

  it('always shows at least the first name, and follows the width as it changes', () => {
    const width = { current: 10 };
    mockWidths(width);
    let notify = () => undefined as void;
    globalThis.ResizeObserver = class {
      constructor(callback: () => void) {
        notify = callback;
      }
      observe() {}
      unobserve() {}
      disconnect() {}
    } as unknown as typeof ResizeObserver;
    const { container } = render(<TagLine tags={tags} />);
    expect(visible(container)).toEqual(['alpha', '+2']);

    width.current = 300;
    act(() => notify());
    expect(visible(container)).toEqual(['alpha', 'beta', 'gamma']);

    width.current = 100;
    act(() => notify());
    expect(visible(container)).toEqual(['alpha', '+2']);
  });

  it('adds no text of its own for measuring', () => {
    render(<TagLine tags={tags} />);

    expect(screen.getAllByText('alpha')).toHaveLength(1);
  });
});

describe('tags on the board, in search and in the menu', () => {
  it('shows two chips on a card and "+n" with the other names', async () => {
    await renderApp();

    const card = within(column('In TEST')).getByText('Carrier Commissions').closest<HTMLElement>('.card')!;
    expect(within(card).getByText('frontend')).toBeTruthy();
    expect(within(card).getByText('urgent')).toBeTruthy();
    expect(within(card).queryByText('Needs design')).toBeNull();
    expect(within(card).getByText('+1')).toBeTruthy();
    expect(card.textContent).toContain('and 1 more tag: Needs design');
    expect(within(column('No status')).getByText('Onboarding wiki').closest('.card')!.querySelector('.tag-chips')).toBeNull();
  });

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
    await rendered.user.click(screen.getByRole('button', { name: 'Settings' }));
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
    await user.click(screen.getByRole('button', { name: 'Settings' }));

    expect(await screen.findByRole('heading', { name: 'Tags' })).toBeTruthy();
    expect(screen.queryByRole('list', { name: 'Tags' })).toBeNull();
    expect(screen.getByRole('textbox', { name: 'Tag name' })).toBeTruthy();
  });
});
