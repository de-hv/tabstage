import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import { appliedCommands, snapshotFixture } from './test/ipc';
import {
  CARRIER,
  DONE,
  IN_TEST,
  MONEY,
  ONBOARDING,
  REMOVE_MAP,
  REVIEW,
  STANDUP,
  TRABAJO,
  clickMenuItem,
  drag,
  dragAt,
  renderApp,
  openRowMenu,
  sidebar,
  treeRow,
} from './test/render';

const lane = (name: string) => within(sidebar()).getByRole('treeitem', { name: `Trabajo: ${name}` }).closest('li')!;

describe('sidebar lanes', () => {
  it('shows each profile’s tickets by status, in workflow order, then its notes', async () => {
    await renderApp();

    const lanes = within(sidebar())
      .getAllByRole('treeitem')
      .map((item) => item.getAttribute('aria-label'))
      .filter((label): label is string => label?.startsWith('Trabajo: ') ?? false);
    expect(lanes).toEqual(['Trabajo: In review', 'Trabajo: In TEST', 'Trabajo: No status', 'Trabajo: Notes']);
    expect(within(lane('In TEST')).getByRole('button', { name: 'CAR-5899 Carrier Commissions' })).toBeTruthy();
    expect(within(lane('Notes')).getByRole('button', { name: 'Standup notes' })).toBeTruthy();
  });

  it('shows ticket ids whole and no "note" label on notes', async () => {
    await renderApp();

    expect(treeRow('Carrier Commissions').querySelector('.tree-row__key')?.textContent).toBe('CAR-5899');
    expect(treeRow('Standup notes').querySelector('.tree-row__key')).toBeNull();
  });

  it('leaves rows uncolored, with the status in the tooltip', async () => {
    await renderApp();

    const row = treeRow('Carrier Commissions');
    expect(row.hasAttribute('data-lane')).toBe(false);
    expect(within(row).getByRole('button', { name: 'CAR-5899 Carrier Commissions' }).getAttribute('title')).toContain(
      'Status: In TEST',
    );
  });

  it('gives each sub-ticket a dot for its own status, grey for none', async () => {
    const withChildren = () => {
      const snapshot = snapshotFixture();
      const carrier = snapshot.workspace.profiles[0]!.tickets.find((ticket) => ticket.id === CARRIER)!;
      carrier.children = [
        ...(carrier.children ?? []),
        { id: '00000000-0000-0000-0000-00000000a003', title: 'Reviewed child', status: REVIEW },
        { id: '00000000-0000-0000-0000-00000000a004', title: 'Unsorted child' },
      ];
      return snapshot;
    };
    await renderApp({ snapshot: withChildren });

    expect(treeRow('Carrier Commissions').querySelector('.status-dot')).toBeNull();
    expect(treeRow('Reviewed child').querySelector('.status-dot')?.hasAttribute('data-none')).toBe(false);
    expect(treeRow('Unsorted child').querySelector('.status-dot')?.hasAttribute('data-none')).toBe(true);
  });

  it('shows sub-tickets under their parent with their progress, and a thread line collapses them', async () => {
    const { user } = await renderApp();

    expect(treeRow('Money card').getAttribute('data-sub')).toBe('true');
    expect(treeRow('Carrier Commissions').querySelector('.tree-row__count')?.textContent).toBe('0/1');

    await user.click(within(sidebar()).getByRole('button', { name: 'Collapse sub-tickets of Carrier Commissions' }));
    expect(within(sidebar()).queryByText('Money card')).toBeNull();

    await user.click(within(sidebar()).getByRole('button', { name: 'Expand Carrier Commissions' }));
    expect(treeRow('Money card')).toBeTruthy();
  });

  it('adds a ticket in a lane, taking a leading key as its key', async () => {
    const { calls, user } = await renderApp();

    await user.click(within(sidebar()).getByRole('button', { name: 'New ticket in In review' }));
    await user.type(screen.getByRole('textbox', { name: 'Ticket title' }), 'CAR-7000 Fix the map{Meta>}{Enter}{/Meta}');

    const [command] = appliedCommands(calls);
    expect(command).toMatchObject({
      type: 'addTicket',
      place: { profile: TRABAJO },
      title: 'Fix the map',
      key: 'CAR-7000',
      status: REVIEW,
    });
    expect(command && 'id' in command && command.id).toBeTruthy();
  });

  it('adds a note from the Notes group', async () => {
    const { calls, user } = await renderApp();

    await user.click(within(sidebar()).getByRole('button', { name: 'New note in Trabajo' }));
    await user.type(await screen.findByRole('textbox', { name: 'Note title' }), 'Retro{Enter}');

    expect(appliedCommands(calls)[0]).toMatchObject({ type: 'addNote', profile: TRABAJO, title: 'Retro' });
  });

  it('changes a ticket’s status by dragging it to another lane', async () => {
    const { calls } = await renderApp();

    drag(treeRow('Onboarding wiki'), lane('In review').querySelector('.lane__head')!);

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveTicket', ticket: ONBOARDING, place: { profile: TRABAJO }, index: 2, lane: { status: REVIEW } },
    ]);
  });

  it('sets a ticket’s status from its menu', async () => {
    const { calls } = await renderApp();

    await openRowMenu('Onboarding wiki');
    fireEvent.click(screen.getByRole('menuitem', { name: 'Status' }));
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Done' }));

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketStatus', ticket: ONBOARDING, status: DONE }]);
  });

  it('makes a ticket a sub-ticket of another from its menu', async () => {
    const { calls } = await renderApp();

    await openRowMenu('Remove map');
    fireEvent.click(screen.getByRole('menuitem', { name: 'Make sub-ticket of' }));
    fireEvent.click(await screen.findByRole('menuitem', { name: 'CAR-5899 Carrier Commissions' }));

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveTicket', ticket: REMOVE_MAP, place: { ticket: CARRIER }, index: 1, lane: { status: IN_TEST } },
    ]);
  });

  it('asks before deleting a ticket with sub-tickets', async () => {
    const { calls } = await renderApp();

    await openRowMenu('Carrier Commissions');
    clickMenuItem('Delete…');
    const dialog = await screen.findByRole('alertdialog');
    expect(dialog.textContent).toContain('its 1 sub-ticket');
    fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' }));

    await waitFor(() => expect(appliedCommands(calls)).toEqual([{ type: 'removeTicket', ticket: CARRIER }]));
    expect(IN_TEST && MONEY && STANDUP).toBeTruthy();
  });
});

describe('lanes: collapsing and reordering statuses', () => {
  it('collapses and expands a lane with a click on its status pill', async () => {
    const { user } = await renderApp();
    const toggle = within(lane('In TEST')).getByRole('button', { name: 'Collapse In TEST' });

    await user.click(toggle);
    expect(within(lane('In TEST')).queryByRole('button', { name: 'CAR-5899 Carrier Commissions' })).toBeNull();
    expect(within(lane('In TEST')).getByRole('button', { name: 'Expand In TEST' }).getAttribute('aria-expanded')).toBe('false');

    await user.click(within(lane('In TEST')).getByRole('button', { name: 'Expand In TEST' }));
    expect(within(lane('In TEST')).getByRole('button', { name: 'CAR-5899 Carrier Commissions' })).toBeTruthy();
  });

  it('reorders statuses by dragging a lane head before or after another', async () => {
    const { calls } = await renderApp();
    const head = (name: string) => lane(name).querySelector<HTMLElement>('.lane__head')!;

    dragAt(head('In TEST'), head('In review'), 4, 24);
    dragAt(head('In review'), head('No status'), 4, 24);

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveStatus', status: IN_TEST, index: 0 },
      { type: 'moveStatus', status: REVIEW, index: 2 },
    ]);
  });
});

describe('tickets: menu, nesting by drag, type and link', () => {
  it('opens a row’s menu only from its ⋯ button, not with a right-click', async () => {
    await renderApp();

    fireEvent.contextMenu(treeRow('Carrier Commissions'));
    expect(screen.queryByRole('menu')).toBeNull();
    expect(await openRowMenu('Carrier Commissions')).toBeTruthy();
  });

  it('makes a ticket a sub-ticket when dropped on another ticket’s body', async () => {
    const { calls } = await renderApp();

    dragAt(treeRow('Remove map'), treeRow('Carrier Commissions'), 14);

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveTicket', ticket: REMOVE_MAP, place: { ticket: CARRIER }, index: 1, lane: { status: IN_TEST } },
    ]);
  });

  it('reorders sub-tickets within their parent by their top and bottom edges', async () => {
    const third = '00000000-0000-0000-0000-00000000a002';
    const withChildren = () => {
      const snapshot = snapshotFixture();
      const carrier = snapshot.workspace.profiles[0]!.tickets.find((ticket) => ticket.id === CARRIER)!;
      carrier.children = [...(carrier.children ?? []), { id: third, title: 'Third child', kind: 'bug' }];
      return snapshot;
    };
    const { calls } = await renderApp({ snapshot: withChildren, apply: withChildren });

    dragAt(treeRow('Third child'), treeRow('Money card'), 3);
    dragAt(treeRow('Third child'), treeRow('Money card'), 14);
    dragAt(treeRow('Money card'), treeRow('Third child'), 25, 28, 100);

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveTicket', ticket: third, place: { ticket: CARRIER }, index: 0 },
      { type: 'moveTicket', ticket: third, place: { ticket: CARRIER }, index: 0 },
      { type: 'moveTicket', ticket: MONEY, place: { ticket: CARRIER }, index: 1 },
    ]);
  });

  it('places a ticket next to another when dropped on its top or bottom edge', async () => {
    const { calls } = await renderApp();

    dragAt(treeRow('Remove map'), treeRow('Carrier Commissions'), 3);

    expect(appliedCommands(calls)).toEqual([
      expect.objectContaining({ type: 'moveTicket', ticket: REMOVE_MAP, place: { profile: TRABAJO }, lane: { status: IN_TEST } }),
    ]);
  });

  it('changes a ticket’s type from its menu', async () => {
    const { calls } = await renderApp();

    await openRowMenu('Money card');
    fireEvent.click(screen.getByRole('menuitem', { name: 'Type' }));
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Task' }));

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketKind', ticket: MONEY, kind: 'task' }]);
  });

  it('copies a ticket’s link from its menu', async () => {
    await renderApp();
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });

    await openRowMenu('Carrier Commissions');
    clickMenuItem('Copy link');

    expect(writeText).toHaveBeenCalledWith('https://jira.example.com/browse/CAR-5899');
  });
});

describe('colors', () => {
  it('sets a custom color from its hex code', async () => {
    const { calls, user } = await renderApp();

    await user.click(screen.getByRole('button', { name: 'Color of Trabajo' }));
    await user.click(await screen.findByRole('button', { name: 'custom…' }));
    const hex = screen.getByRole('textbox', { name: 'Custom color as hex' });
    await user.clear(hex);
    await user.type(hex, 'FF6A3D{Enter}');

    expect(appliedCommands(calls)).toEqual([{ type: 'setProfileColor', profile: TRABAJO, color: '#ff6a3d' }]);
  });
});
