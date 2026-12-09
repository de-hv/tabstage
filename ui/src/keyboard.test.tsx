import { screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { KEYMAP, showKeys } from './lib/keymap';
import { appliedCommands, snapshotFixture } from './test/ipc';
import {
  CARRIER,
  MONEY,
  REMOVE_MAP,
  REVIEW,
  TRABAJO,
  footer,
  renderApp,
  renderFresh,
  row,
  selectedRow,
} from './test/render';

const footerText = () => footer().textContent ?? '';

describe('moving around', () => {
  it('selects the first ticket and moves with j/k and the arrows, through lane headers', async () => {
    const { user } = await renderFresh();

    expect(selectedRow()?.textContent).toContain('Remove map');
    await user.keyboard('j');
    expect(selectedRow()?.textContent).toContain('In TEST · 1');
    await user.keyboard('{ArrowDown}');
    expect(selectedRow()?.textContent).toContain('Carrier Commissions');
    await user.keyboard('j');
    expect(selectedRow()?.textContent).toContain('Money card');
  });

  it('goes to the first and last rows with g and G', async () => {
    const { user } = await renderApp();

    await user.keyboard('G');
    expect(selectedRow()?.textContent).toContain('Standup notes');
    await user.keyboard('g');
    expect(selectedRow()?.textContent).toContain('In review · 1');
  });

  it('collapses and expands with h and l, and goes to the parent or first child', async () => {
    const { user } = await renderApp();

    await user.keyboard('h');
    expect(within(screen.getByRole('tree')).queryByText('Money card')).toBeNull();
    await user.keyboard('l');
    expect(within(screen.getByRole('tree')).getByText('Money card')).toBeTruthy();
    await user.keyboard('l');
    expect(selectedRow()?.textContent).toContain('Money card');
    await user.keyboard('h');
    expect(selectedRow()?.textContent).toContain('Carrier Commissions');
    await user.keyboard('hh');
    expect(selectedRow()?.textContent).toContain('In TEST · 1');
  });

  it('focuses panes with Tab and 1, 2, 3, and Esc goes back to the tree', async () => {
    const { user } = await renderApp();

    await user.keyboard('3');
    expect(document.querySelector('.pane--detail')?.getAttribute('data-focused')).toBe('true');
    await user.keyboard('{Escape}');
    expect(document.querySelector('.pane--tree')?.getAttribute('data-focused')).toBe('true');
    await user.keyboard('{Tab}');
    expect(document.querySelector('.pane--detail')?.getAttribute('data-focused')).toBe('true');
    await user.keyboard('1');
    expect(document.querySelector('.pane--pins')?.getAttribute('data-focused')).toBe('true');
  });

  it('switches profiles with [ and ]', async () => {
    const { user } = await renderApp();

    await user.keyboard(']');
    expect(screen.getByRole('tab', { name: 'Personal' }).getAttribute('aria-selected')).toBe(
      'true',
    );
    expect(row(/HTTP caching/)).toBeTruthy();
    await user.keyboard('[[');
    expect(screen.getByRole('tab', { name: 'Trabajo' }).getAttribute('aria-selected')).toBe('true');
  });
});

describe('status', () => {
  it('opens the status popup with s and sets one with its digit', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('s');
    const popup = screen.getByRole('dialog', { name: 'status' });
    expect(
      within(popup)
        .getAllByRole('option')
        .map((option) => option.textContent),
    ).toEqual(['1In review', '2In TEST●', '3Done', '0none', 'n+ new status…']);
    await user.keyboard('3');

    expect(appliedCommands(calls)).toEqual([
      {
        type: 'setTicketStatus',
        ticket: CARRIER,
        status: '00000000-0000-0000-0000-000000000503',
      },
    ]);
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('chooses with j/k and Enter, and Esc closes without a change', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('s{Escape}');
    expect(screen.queryByRole('dialog')).toBeNull();
    await user.keyboard('s');
    await user.keyboard('k{Enter}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'setTicketStatus', ticket: CARRIER, status: REVIEW },
    ]);
  });

  it('steps the status with < and >', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('>');
    await user.keyboard('<');

    expect(appliedCommands(calls)).toEqual([
      {
        type: 'setTicketStatus',
        ticket: CARRIER,
        status: '00000000-0000-0000-0000-000000000503',
      },
      { type: 'setTicketStatus', ticket: CARRIER, status: REVIEW },
    ]);
  });
});

describe('tags', () => {
  it('toggles tags with Space and digits, and Enter closes', async () => {
    const { calls, user } = await renderApp();

    await user.click(row(/Remove map/));
    await user.keyboard('t');
    const popup = screen.getByRole('dialog', { name: 'tags' });
    expect(
      within(popup)
        .getAllByRole('option')
        .map((option) => option.textContent),
    ).toEqual(['1[x]#frontend', '2[ ]#Needs design', '3[ ]#urgent', 'nnew tag…']);
    await user.keyboard('2');
    await user.keyboard('{Enter}');

    const commands = appliedCommands(calls);
    expect(commands).toEqual([
      {
        type: 'setTicketTag',
        ticket: REMOVE_MAP,
        tag: '00000000-0000-0000-0000-000000000603',
        on: true,
      },
    ]);
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('creates a tag from the popup and attaches it', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('t');
    await user.keyboard('n');
    await user.type(screen.getByRole('textbox', { name: 'new tag' }), 'backend{Enter}');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTag',
      name: 'backend',
      ticket: CARRIER,
    });
    expect(await screen.findByRole('dialog', { name: 'tags' })).toBeTruthy();
  });
});

describe('adding', () => {
  it('adds a sub-ticket with A, taking a leading key', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('A');
    await user.type(
      screen.getByRole('textbox', { name: 'new sub-ticket' }),
      'CAR-7000 Cache rates{Enter}',
    );

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTicket',
      place: { ticket: CARRIER },
      title: 'Cache rates',
      key: 'CAR-7000',
    });
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('says why A does nothing on a ticket that cannot hold sub-tickets', async () => {
    const task = () => {
      const snapshot = snapshotFixture();
      snapshot.workspace.profiles[0]!.tickets[0]!.children![0]!.kind = 'task';
      return snapshot;
    };
    const { calls, user } = await renderApp({ snapshot: task });

    await user.keyboard('jA');

    expect(screen.queryByRole('dialog')).toBeNull();
    expect(footerText()).toContain("A task can't hold sub-tickets");
    expect(appliedCommands(calls)).toEqual([]);
  });

  it('adds a sibling with a, in the same parent', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('ja');
    await user.type(screen.getByRole('textbox', { name: 'new ticket' }), 'Sibling{Enter}');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTicket',
      place: { ticket: CARRIER },
      title: 'Sibling',
    });
  });

  it('adds a note with n', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('n');
    await user.type(screen.getByRole('textbox', { name: 'new note' }), 'Retro{Enter}');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addNote',
      profile: TRABAJO,
      title: 'Retro',
    });
  });
});

describe('type', () => {
  it('offers only the kinds the parent can hold and the sub-tickets allow', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('jT');
    const popup = screen.getByRole('dialog', { name: 'type' });
    expect(
      within(popup)
        .getAllByRole('option')
        .map((option) => option.textContent),
    ).toEqual(['1■ story●', '2□ task', '3✗ bug', '4◇ spike']);
    await user.keyboard('3');

    expect(appliedCommands(calls)).toEqual([{ type: 'setTicketKind', ticket: MONEY, kind: 'bug' }]);
  });

  it('keeps a ticket with sub-tickets from becoming a kind that cannot hold them', async () => {
    const { user } = await renderApp();

    await user.keyboard('T');
    const popup = screen.getByRole('dialog', { name: 'type' });
    expect(
      within(popup)
        .getAllByRole('option')
        .map((option) => option.textContent),
    ).toEqual(['1◆ epic●']);
  });
});

describe('delete and undo', () => {
  it('asks first, only y confirms, then u undoes it', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('d');
    expect(screen.getByRole('dialog', { name: 'confirm' }).textContent).toContain(
      'Delete CAR-5899 and 1 sub-ticket?',
    );
    await user.keyboard('x');
    expect(screen.getByRole('dialog', { name: 'confirm' })).toBeTruthy();
    await user.keyboard('n');
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(appliedCommands(calls)).toEqual([]);

    await user.keyboard('dy');
    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([{ type: 'removeTicket', ticket: CARRIER }]),
    );
    expect(await within(footer()).findByText('Deleted · u to undo')).toBeTruthy();

    await user.keyboard('u');
    await waitFor(() => expect(appliedCommands(calls).at(-1)?.type).toBe('restore'));
  });

  it('says there is nothing to undo at the start', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('u');

    expect(await within(footer()).findByText('Nothing to undo')).toBeTruthy();
    expect(appliedCommands(calls)).toEqual([]);
  });

  it('restores the workspace as it was before the change', async () => {
    const { calls, user } = await renderApp();
    const before = snapshotFixture().workspace;

    await user.keyboard('>');
    await user.keyboard('u');

    await waitFor(() =>
      expect(appliedCommands(calls).at(-1)).toEqual({
        type: 'restore',
        workspace: before,
      }),
    );
  });
});

describe('filter', () => {
  it('keeps the ancestors of matches, shows the filter and clears with Esc', async () => {
    const { user } = await renderApp();

    await user.keyboard('/');
    expect(footerText()).toContain('Enter keeps · Esc clears');
    await user.type(screen.getByRole('textbox', { name: 'Filter' }), 'money');

    const items = within(screen.getByRole('tree'))
      .getAllByRole('treeitem')
      .map((item) => item.textContent);
    expect(items.some((text) => text?.includes('Carrier Commissions'))).toBe(true);
    expect(items.some((text) => text?.includes('Money card'))).toBe(true);
    expect(items.some((text) => text?.includes('Remove map'))).toBe(false);

    await user.keyboard('{Enter}');
    expect(within(footer()).getByText('filter: money')).toBeTruthy();
    await user.keyboard('{Escape}');
    expect(within(footer()).queryByText('filter: money')).toBeNull();
    expect(row(/Remove map/)).toBeTruthy();
  });

  it('matches tag names and keys', async () => {
    const { user } = await renderApp();

    await user.keyboard('/');
    await user.type(screen.getByRole('textbox', { name: 'Filter' }), 'frontend');

    const items = within(screen.getByRole('tree'))
      .getAllByRole('treeitem')
      .map((item) => item.textContent ?? '');
    expect(items.some((text) => text.includes('Remove map'))).toBe(true);
    expect(items.some((text) => text.includes('Onboarding'))).toBe(false);
  });
});

describe('prompts', () => {
  it('renames with r', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('r');
    const input = screen.getByRole('textbox', { name: 'rename' });
    await user.clear(input);
    await user.type(input, 'Carrier fees{Enter}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'rename', target: { ticket: CARRIER }, name: 'Carrier fees' },
    ]);
  });

  it('edits the key with K and the link with L', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('K');
    await user.type(
      screen.getByRole('textbox', { name: 'key' }),
      '{Control>}a{/Control}PAY-1{Enter}',
    );
    await user.keyboard('L');
    await user.type(screen.getByRole('textbox', { name: 'link' }), 'x{Enter}');

    const commands = appliedCommands(calls);
    expect(commands[0]).toMatchObject({
      type: 'setTicketKey',
      ticket: CARRIER,
    });
    expect(commands[1]).toMatchObject({
      type: 'setTicketUrl',
      ticket: CARRIER,
    });
  });

  it('shows a message and stays open when the change fails', async () => {
    const { user } = await renderApp({
      apply: () => {
        throw { code: 'invalidUrl', message: 'bad' };
      },
    });

    await user.keyboard('L');
    await user.type(screen.getByRole('textbox', { name: 'link' }), 'x{Enter}');

    expect((await screen.findByRole('alert')).textContent).toContain('http://');
    expect(screen.getByRole('dialog', { name: 'link' })).toBeTruthy();
  });
});

describe('open, copy, pin and move', () => {
  it('opens the link with o, and says when there is none', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('o');
    expect(calls.some((call) => call.cmd === 'open_ticket' && call.args.ticket === CARRIER)).toBe(
      true,
    );

    await user.keyboard('GkkkK');
    await user.keyboard('{Escape}');
    await user.keyboard('jjo');
    expect(await within(footer()).findByText('No link · L adds one')).toBeTruthy();
  });

  it('opens the link on a double click', async () => {
    const { calls, user } = await renderApp();

    await user.dblClick(row(/Remove map/));

    expect(
      calls.some((call) => call.cmd === 'open_ticket' && call.args.ticket === REMOVE_MAP),
    ).toBe(true);
  });

  it('pins and unpins with p', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('p');

    expect(appliedCommands(calls)).toEqual([{ type: 'pin', target: { ticket: CARRIER } }]);
  });

  it('moves a ticket to a profile with m', async () => {
    const { calls, user } = await renderApp();

    await user.click(row(/Remove map/));
    await user.keyboard('m');
    const popup = screen.getByRole('dialog', { name: 'move to' });
    expect(
      within(popup)
        .getAllByRole('option')
        .map((option) => option.textContent ?? '')
        .some((text) => text.includes('Personal')),
    ).toBe(true);
    await user.click(within(popup).getByText('Personal'));

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'moveTicket',
      ticket: REMOVE_MAP,
      place: { profile: '00000000-0000-0000-0000-0000000000c2' },
    });
  });

  it('only offers destinations that can hold the ticket', async () => {
    const { user } = await renderApp();

    await user.click(row(/Remove map/));
    await user.keyboard('m');
    const labels = within(screen.getByRole('dialog', { name: 'move to' }))
      .getAllByRole('option')
      .map((option) => option.textContent ?? '');

    expect(labels.some((text) => text.includes('CAR-5899'))).toBe(true);
    expect(labels.some((text) => text.includes('Money card'))).toBe(false);
  });
});

describe('help and palette', () => {
  it('lists every action with its keys in the help', async () => {
    const { user } = await renderApp();

    await user.keyboard('?');
    const help = screen.getByRole('dialog', { name: 'keys' });

    for (const entry of KEYMAP) {
      const line = within(help).getByText(entry.label);
      expect(line.parentElement?.textContent).toContain(showKeys(entry));
    }
    await user.keyboard('{Escape}');
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('lists every action but the navigation ones, with its keys, in the palette', async () => {
    const { user } = await renderApp();

    await user.keyboard('{Meta>}k{/Meta}');
    const palette = screen.getByRole('dialog', { name: 'palette' });
    const options = within(palette).getAllByRole('option');

    for (const entry of KEYMAP) {
      const option = options.find((item) => item.textContent?.startsWith(entry.label));
      if (entry.palette === false) {
        expect(option, entry.id).toBeUndefined();
        continue;
      }
      expect(option, entry.id).toBeTruthy();
      expect(option?.textContent).toContain(showKeys(entry));
    }
  });

  it('lists items before commands when the query is empty: pinned, then the profile, then the others', async () => {
    const { user } = await renderApp();

    await user.keyboard('{Meta>}k{/Meta}');
    const texts = within(screen.getByRole('dialog', { name: 'palette' }))
      .getAllByRole('option')
      .map((item) => item.textContent ?? '');
    const at = (text: string) => texts.findIndex((item) => item.includes(text));

    expect(texts[0]).not.toMatch(/Move|Go to/);
    expect(at('Carrier Commissions')).toBeLessThan(at('Remove map'));
    expect(at('Remove map')).toBeLessThan(at('HTTP caching'));
    expect(at('HTTP caching')).toBeLessThan(at('Set status'));
  });

  it('puts a command first when its label starts with the query', async () => {
    const { user } = await renderApp();

    await user.keyboard('{Meta>}k{/Meta}');
    await user.type(screen.getByRole('textbox', { name: 'Search' }), 'rename');

    expect(screen.getAllByRole('option')[0]?.textContent).toContain('Rename');
  });

  it('runs a command from the palette on the selected item', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard(':');
    await user.type(screen.getByRole('textbox', { name: 'Search' }), 'next status{Enter}');

    expect(appliedCommands(calls)).toEqual([
      {
        type: 'setTicketStatus',
        ticket: CARRIER,
        status: '00000000-0000-0000-0000-000000000503',
      },
    ]);
  });

  it('finds tickets and notes of any profile and jumps to them', async () => {
    const { user } = await renderApp();

    await user.keyboard('{Meta>}k{/Meta}');
    await user.type(screen.getByRole('textbox', { name: 'Search' }), 'caching');
    expect(screen.getAllByRole('option')[0]?.textContent).toContain('HTTP caching');
    await user.keyboard('{Enter}');

    expect(screen.getByRole('tab', { name: 'Personal' }).getAttribute('aria-selected')).toBe(
      'true',
    );
    expect(selectedRow()?.textContent).toContain('HTTP caching');
    expect(screen.queryByRole('dialog')).toBeNull();
  });
});

describe('typing', () => {
  it('leaves keys alone while a field has focus', async () => {
    const { user } = await renderApp();

    await user.keyboard('r');
    await user.type(screen.getByRole('textbox', { name: 'rename' }), 'jjj');

    expect(selectedRow()?.textContent).toContain('Carrier');
    expect((screen.getByRole('textbox', { name: 'rename' }) as HTMLInputElement).value).toBe(
      'Carrier Commissionsjjj',
    );
  });
});
