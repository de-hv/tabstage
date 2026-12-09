import { render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { Command, DataFileInfo, ImportPreview, Snapshot } from './api/types';
import { Settings } from './components/Settings';
import { appError, appliedCommands, installIpc, snapshotFixture } from './test/ipc';
import {
  IN_TEST,
  PERSONAL,
  QA,
  REVIEW,
  TRABAJO,
  chooseOption,
  renderApp,
  renderRaw,
} from './test/render';

const FRONTEND = '00000000-0000-0000-0000-000000000601';
const URGENT = '00000000-0000-0000-0000-000000000602';
const ADDED = '00000000-0000-0000-0000-0000000005ff';

async function openSettings(
  snapshot?: () => Snapshot,
  handlers: Parameters<typeof renderApp>[0] = {},
) {
  const rendered = await renderApp(snapshot ? { snapshot, ...handlers } : handlers);
  await rendered.user.keyboard(',');
  await screen.findByRole('dialog', { name: 'settings' });
  return rendered;
}

const listOf = (name: string) => within(screen.getByRole('listbox', { name }));
const optionsOf = (name: string) => listOf(name).getAllByRole('option');
const selectedOf = (name: string) =>
  optionsOf(name).find((option) => option.getAttribute('aria-selected') === 'true');
const selectedText = (name: string) => selectedOf(name)?.textContent ?? '';
const focusedPane = () =>
  document.querySelector('.settings__pane[data-focused="true"]')?.classList.contains(
    'settings__pane--sections',
  )
    ? 'sections'
    : 'content';
const footerText = () => document.querySelector('.settings__footer')?.textContent ?? '';
const popup = (name: string | RegExp) => screen.findByRole('dialog', { name });

/** An `apply` that keeps the status added by `addStatus`, and moves it with `moveStatus`. */
const applyWithNewStatus = () => {
  let statuses: Snapshot['workspace']['statuses'] | null = null;
  return (args: Record<string, unknown>) => {
    const snapshot = snapshotFixture();
    const command = args.command as Command;
    if (command.type === 'addStatus')
      statuses = [...snapshot.workspace.statuses, { id: ADDED, name: command.name, color: 3 }];
    if (command.type === 'moveStatus' && statuses) {
      const moved = statuses.find((status) => status.id === command.status)!;
      statuses = statuses.filter((status) => status !== moved);
      statuses.splice(command.index, 0, moved);
    }
    if (statuses) snapshot.workspace.statuses = statuses;
    return snapshot;
  };
};

describe('settings navigation', () => {
  it('opens on the sections, numbered, with the theme selected', async () => {
    await openSettings();

    expect(optionsOf('Sections').map((option) => option.textContent)).toEqual([
      '1Theme',
      '2Statuses',
      '3Tags',
      '4Profiles',
      '5Data file',
      '6Import',
    ]);
    expect(selectedText('Sections')).toBe('1Theme');
    expect(focusedPane()).toBe('sections');
  });

  it('moves with j/k or arrows, goes into a section with l or Enter, back with h or Esc', async () => {
    const { user } = await openSettings();

    await user.keyboard('j');
    expect(selectedText('Sections')).toBe('2Statuses');
    await user.keyboard('{ArrowDown}');
    expect(selectedText('Sections')).toBe('3Tags');
    await user.keyboard('k');
    expect(selectedText('Sections')).toBe('2Statuses');

    await user.keyboard('l');
    expect(focusedPane()).toBe('content');
    await user.keyboard('j');
    expect(selectedText('Statuses')).toContain('In TEST');
    await user.keyboard('{ArrowUp}');
    expect(selectedText('Statuses')).toContain('In review');
    await user.keyboard('h');
    expect(focusedPane()).toBe('sections');

    await user.keyboard('{Enter}');
    expect(focusedPane()).toBe('content');
    await user.keyboard('{Escape}');
    expect(focusedPane()).toBe('sections');
    expect(screen.getByRole('dialog', { name: 'settings' })).toBeTruthy();
    await user.keyboard('{ArrowRight}');
    expect(focusedPane()).toBe('content');
    await user.keyboard('{ArrowLeft}');
    expect(focusedPane()).toBe('sections');
  });

  it('goes to the first and last row with g and G, in both panes', async () => {
    const { user } = await openSettings();

    await user.keyboard('G');
    expect(selectedText('Sections')).toBe('6Import');
    await user.keyboard('g');
    expect(selectedText('Sections')).toBe('1Theme');
    await user.keyboard('2lG');
    expect(selectedText('Statuses')).toContain('Done');
    await user.keyboard('g');
    expect(selectedText('Statuses')).toContain('In review');
  });

  it('jumps to a section with 1 to 6 and focuses its content', async () => {
    const { user } = await openSettings();

    await user.keyboard('3');
    expect(selectedText('Sections')).toBe('3Tags');
    expect(focusedPane()).toBe('content');
    await user.keyboard('5');
    expect(selectedText('Sections')).toBe('5Data file');
    await user.keyboard('1');
    expect(selectedText('Sections')).toBe('1Theme');
    expect(focusedPane()).toBe('content');
  });

  it('keeps the selected row of each section when coming back to it', async () => {
    const { user } = await openSettings();

    await user.keyboard('2jh');
    await user.keyboard('j');
    await user.keyboard('k');
    await user.keyboard('l');
    expect(selectedText('Statuses')).toContain('In TEST');
  });

  it('closes with Esc from the sections', async () => {
    const { user } = await openSettings();

    await user.keyboard('{Escape}');

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  });

  it('does not move focus with Tab or Shift+Tab, not even in a text field', async () => {
    const { user } = await openSettings();
    const panel = screen.getByRole('dialog', { name: 'settings' });

    await user.keyboard('{Tab}');
    await user.keyboard('{Shift>}{Tab}{/Shift}');
    expect(document.activeElement).toBe(panel);
    expect(selectedText('Sections')).toBe('1Theme');

    await user.keyboard('2r');
    const input = await screen.findByRole('textbox', { name: 'rename status' });
    await user.keyboard('{Tab}');
    expect(document.activeElement).toBe(input);
    await user.type(input, 'x');
    expect((input as HTMLInputElement).value).toBe('In reviewx');
  });

  it('lets the main keymap sleep while it is open, and wakes it after', async () => {
    const { user } = await openSettings();
    const before = document.querySelector('.pane--tree')?.getAttribute('data-focused');

    await user.keyboard('{Tab}');
    await user.keyboard('a');
    await user.keyboard('/');
    await user.keyboard('2');
    await user.keyboard(':');
    expect(screen.queryByRole('dialog', { name: 'new status' })).toBeNull();
    expect(screen.queryByRole('textbox', { name: 'Filter' })).toBeNull();
    expect(screen.queryByRole('dialog', { name: 'command palette' })).toBeNull();
    expect(document.querySelector('.pane--tree')?.getAttribute('data-focused')).toBe(before);

    await user.keyboard('{Escape}');
    await user.keyboard('{Escape}');
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    await user.keyboard('?');
    expect(await popup('keys')).toBeTruthy();
  });

  it('shows the Settings keys with ?, not the main ones', async () => {
    const { user } = await openSettings();

    await user.keyboard('?');

    const help = await popup('settings keys');
    expect(help.textContent).toContain('Jump to a section');
    expect(help.textContent).toContain('Choose the browser');
    expect(screen.queryByRole('dialog', { name: 'keys' })).toBeNull();
    await user.keyboard('{Escape}');
    expect(screen.queryByRole('dialog', { name: 'settings keys' })).toBeNull();
    expect(screen.getByRole('dialog', { name: 'settings' })).toBeTruthy();
  });

  it('changes the footer hints with the pane and the section', async () => {
    const { user } = await openSettings();

    expect(footerText()).toContain('j/k move');
    expect(footerText()).toContain('1–6 section');
    expect(footerText()).toContain('⏎/l open');
    expect(footerText()).toContain('Esc close');
    expect(footerText()).toContain('? help');

    await user.keyboard('1');
    expect(footerText()).toContain('⏎ apply');
    expect(footerText()).toContain('h/Esc back');
    expect(footerText()).not.toContain('rename');
    await user.keyboard('2');
    expect(footerText()).toContain('⏎/r rename');
    expect(footerText()).toContain('J/K reorder');
    expect(footerText()).not.toContain('browser');
    await user.keyboard('3');
    expect(footerText()).toContain('d delete');
    expect(footerText()).not.toContain('reorder');
    await user.keyboard('4');
    expect(footerText()).toContain('b browser');
    expect(footerText()).toContain('J/K reorder');
    await user.keyboard('5');
    expect(footerText()).toContain('o show');
    expect(footerText()).toContain('m move');
    await user.keyboard('6');
    expect(footerText()).toContain('⏎ choose file');
    await user.keyboard('h');
    expect(footerText()).toContain('⏎/l open');
  });

  it('runs a footer hint when it is clicked', async () => {
    const { user } = await openSettings();

    await user.keyboard('2');
    await user.click(
      within(document.querySelector<HTMLElement>('.settings__footer')!).getByRole('button', {
        name: /a add/,
      }),
    );

    expect(await popup('new status')).toBeTruthy();
  });
});

describe('settings with the mouse', () => {
  it('selects a section or row with a click and acts with a double click', async () => {
    const { user } = await openSettings();

    await user.click(optionsOf('Sections')[2]!);
    expect(selectedText('Sections')).toBe('3Tags');
    expect(focusedPane()).toBe('sections');
    await user.dblClick(optionsOf('Sections')[1]!);
    expect(selectedText('Sections')).toBe('2Statuses');
    expect(focusedPane()).toBe('content');

    await user.click(optionsOf('Statuses')[2]!);
    expect(selectedText('Statuses')).toContain('Done');
    await user.dblClick(optionsOf('Statuses')[1]!);
    expect(await popup('rename status')).toBeTruthy();
  });

  it('opens at the profile whose browser is not chosen, from the detail', async () => {
    const unbound = () => {
      const snapshot = snapshotFixture();
      snapshot.profiles[0] = { ...snapshot.profiles[0]!, binding: null, isBound: false };
      return snapshot;
    };
    const { user } = await renderApp({ snapshot: unbound });

    await user.click(screen.getByRole('button', { name: 'not chosen · choose' }));

    await screen.findByRole('dialog', { name: 'settings' });
    expect(selectedText('Sections')).toBe('4Profiles');
    expect(focusedPane()).toBe('content');
    expect(selectedText('Profiles')).toContain('Trabajo');
  });
});

describe('settings entry points', () => {
  const renderSettings = (props: { statuses: boolean; tags: boolean }) => {
    installIpc();
    render(
      <Settings
        snapshot={snapshotFixture()}
        apply={async () => null}
        inspectDataFolder={async () => null}
        relocate={async () => undefined}
        onRevealDataFile={() => undefined}
        focusProfile={null}
        focusStatuses={props.statuses}
        focusTags={props.tags}
        onImport={() => undefined}
        onNotify={() => undefined}
        theme="phosphor"
        onTheme={() => undefined}
        onClose={() => undefined}
      />,
    );
  };

  it('opens on the statuses with their content focused', () => {
    renderSettings({ statuses: true, tags: false });
    expect(selectedText('Sections')).toBe('2Statuses');
    expect(focusedPane()).toBe('content');
  });

  it('opens on the tags with their content focused', () => {
    renderSettings({ statuses: false, tags: true });
    expect(selectedText('Sections')).toBe('3Tags');
    expect(focusedPane()).toBe('content');
  });
});

describe('theme', () => {
  it('starts in phosphor, applies a theme with Enter and remembers the choice', async () => {
    const { user } = await openSettings();

    expect(document.documentElement.dataset.theme).toBe('phosphor');
    await user.keyboard('1');
    expect(optionsOf('Theme').map((option) => option.textContent)).toEqual([
      '●Phosphor night',
      'Tokyo ink',
      'Paper terminal',
    ]);
    await user.keyboard('j');
    expect(document.documentElement.dataset.theme).toBe('phosphor');
    await user.keyboard('{Enter}');

    expect(document.documentElement.dataset.theme).toBe('tokyo');
    expect(localStorage.getItem('tabstage.theme')).toBe('tokyo');
    expect(optionsOf('Theme')[1]!.textContent).toBe('●Tokyo ink');
    await user.keyboard('j ');
    expect(document.documentElement.dataset.theme).toBe('paper');
  });

  it('starts in the saved theme and ignores an unknown one', async () => {
    localStorage.setItem('tabstage.theme', 'paper');
    await renderApp();
    expect(document.documentElement.dataset.theme).toBe('paper');
  });

  it('falls back to phosphor for a value it does not know', async () => {
    localStorage.setItem('tabstage.theme', 'neon');
    await renderApp();
    expect(document.documentElement.dataset.theme).toBe('phosphor');
  });
});

describe('statuses in settings', () => {
  it('lists the statuses with how many tickets have each', async () => {
    const { user } = await openSettings();
    await user.keyboard('2');

    expect(optionsOf('Statuses').map((option) => option.textContent)).toEqual([
      '● In review1 ticket',
      '● In TEST2 tickets',
      '● Done0 tickets',
    ]);
  });

  it('renames the selected status with Enter or r', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('2{Enter}');

    const input = await screen.findByRole('textbox', { name: 'rename status' });
    expect((input as HTMLInputElement).value).toBe('In review');
    await user.clear(input);
    await user.type(input, 'Review{Enter}');
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'rename status' })).toBeNull());
    await user.keyboard('jr');
    await user.type(await screen.findByRole('textbox', { name: 'rename status' }), '{Escape}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'renameStatus', status: REVIEW, name: 'Review' },
    ]);
  });

  it('adds a status after the selected row', async () => {
    const { calls, user } = await openSettings(undefined, { apply: applyWithNewStatus() });
    await user.keyboard('2a');

    await user.type(await screen.findByRole('textbox', { name: 'new status' }), 'Blocked{Enter}');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        expect.objectContaining({ type: 'addStatus', name: 'Blocked' }),
        { type: 'moveStatus', status: ADDED, index: 1 },
      ]),
    );
    await waitFor(() => expect(selectedText('Statuses')).toContain('Blocked'));
  });

  it('shows the message of a refused name in the prompt', async () => {
    const { user } = await openSettings(undefined, {
      apply: () => {
        throw appError('invalid', 'That status already exists');
      },
    });
    await user.keyboard('2a');

    await user.type(await screen.findByRole('textbox', { name: 'new status' }), 'Done{Enter}');

    expect((await screen.findByRole('alert')).textContent).toBe('That status already exists');
  });

  it('asks before deleting, and says its tickets get no status', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('2j');

    await user.keyboard('d');
    const dialog = await popup('confirm');
    expect(dialog.textContent).toContain('2 tickets have it');
    expect(dialog.textContent).toContain('They stay, with no status');
    await user.keyboard('n');
    expect(appliedCommands(calls)).toEqual([]);
    await user.keyboard('d');
    await popup('confirm');
    await user.keyboard('y');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([{ type: 'removeStatus', status: IN_TEST }]),
    );
    expect(screen.queryByRole('dialog', { name: 'confirm' })).toBeNull();
  });

  it('moves the row down and up with J and K, and the selection follows', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('2J');

    expect(selectedText('Statuses')).toContain('In TEST');
    await user.keyboard('K');
    await user.keyboard('K');

    expect(appliedCommands(calls)).toEqual([
      { type: 'moveStatus', status: REVIEW, index: 1 },
      { type: 'moveStatus', status: IN_TEST, index: 0 },
    ]);
    expect(selectedText('Statuses')).toContain('In review');
  });

  it('does not move past the ends', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('2K');
    await user.keyboard('GJ');

    expect(appliedCommands(calls)).toEqual([]);
  });

  it('changes the color from a list of named colors, or a custom hex', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('2c');

    const list = await popup('color of In review');
    expect(within(list).getByRole('option', { name: /Rose/ })).toBeTruthy();
    expect(within(list).getByRole('option', { name: /Custom color…/ })).toBeTruthy();
    await user.keyboard('5');
    await user.keyboard('jc');
    await user.keyboard('#');
    const input = await screen.findByRole('textbox', { name: 'custom color' });
    await user.type(input, 'nope{Enter}');
    expect((await screen.findByRole('alert')).textContent).toContain('#ff6a3d');
    await user.clear(input);
    await user.type(input, 'FF6A3D{Enter}');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        { type: 'setStatusColor', status: REVIEW, color: 4 },
        { type: 'setStatusColor', status: IN_TEST, color: '#ff6a3d' },
      ]),
    );
  });
});

describe('tags in settings', () => {
  it('lists the tags alphabetically with their tickets, sub-tickets included', async () => {
    const { user } = await openSettings();
    await user.keyboard('3');

    expect(optionsOf('Tags').map((option) => option.textContent)).toEqual([
      '● frontend2 tickets',
      '● Needs design1 ticket',
      '● urgent2 tickets',
    ]);
  });

  it('adds, renames and recolors a tag', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('3a');

    await user.type(await screen.findByRole('textbox', { name: 'new tag' }), 'Backend{Enter}');
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'new tag' })).toBeNull());
    await user.keyboard('r');
    const input = await screen.findByRole('textbox', { name: 'rename tag' });
    await user.clear(input);
    await user.type(input, 'web{Enter}');
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'rename tag' })).toBeNull());
    await user.keyboard('c');
    await popup('color of frontend');
    await user.keyboard('{ArrowDown}{ArrowDown}{Enter}');

    const commands = appliedCommands(calls);
    expect(commands[0]).toMatchObject({ type: 'addTag', name: 'Backend' });
    expect(commands.slice(1)).toEqual([
      { type: 'renameTag', tag: FRONTEND, name: 'web' },
      { type: 'setTagColor', tag: FRONTEND, color: 4 },
    ]);
  });

  it('has no reordering', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('3JK');

    expect(appliedCommands(calls)).toEqual([]);
  });

  it('asks before deleting a tag and says how many tickets use it', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('3G');

    await user.keyboard('d');
    const dialog = await popup('confirm');
    expect(dialog.textContent).toContain('2 tickets have it');
    await user.keyboard('y');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([{ type: 'removeTag', tag: URGENT }]),
    );
  });

  it('says what is missing when there are no tags', async () => {
    const { user } = await openSettings(() => {
      const snapshot = snapshotFixture();
      delete snapshot.workspace.tags;
      return snapshot;
    });
    await user.keyboard('3');

    expect(screen.getByText('No tags yet · a adds one')).toBeTruthy();
    expect(screen.queryByRole('listbox', { name: 'Tags' })).toBeNull();
    await user.keyboard('a');
    expect(await screen.findByRole('textbox', { name: 'new tag' })).toBeTruthy();
  });
});

describe('profiles in settings', () => {
  it('lists the profiles with their browser', async () => {
    const { user } = await openSettings();
    await user.keyboard('4');

    expect(optionsOf('Profiles').map((option) => option.textContent)).toEqual([
      '● Trabajo · Google Chrome',
      '● Personal · Firefox',
      '● QA · System browser',
    ]);
  });

  it('chooses the browser of a profile with b, or the system browser', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('4jj');

    await user.keyboard('b');
    const list = await popup('browser for QA');
    expect(within(list).getByRole('option', { name: /System browser \(Firefox\)/ })).toBeTruthy();
    await user.keyboard('3');
    await user.keyboard('kk');
    await user.keyboard('b');
    await popup('browser for Trabajo');
    await user.keyboard('0');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        { type: 'bindProfile', profile: QA, browser: 'com.apple.Safari' },
        { type: 'bindProfile', profile: TRABAJO, browser: null },
      ]),
    );
  });

  it('marks the browser in use in the list', async () => {
    const { user } = await openSettings();
    await user.keyboard('4b');

    const list = await popup('browser for Trabajo');
    const current = within(list)
      .getAllByRole('option')
      .find((option) => option.querySelector('[aria-label="current"]'));
    expect(current?.textContent).toContain('Google Chrome');
  });

  it('adds, renames, recolors and reorders profiles', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('4a');
    await user.type(await screen.findByRole('textbox', { name: 'new profile' }), 'Client X{Enter}');
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'new profile' })).toBeNull());
    await user.keyboard('r');
    const input = await screen.findByRole('textbox', { name: 'rename profile' });
    await user.clear(input);
    await user.type(input, 'Work{Enter}');
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: 'rename profile' })).toBeNull(),
    );
    await user.keyboard('c');
    await popup('color of Trabajo');
    await user.keyboard('2');
    await user.keyboard('J');

    expect(appliedCommands(calls)).toEqual([
      { type: 'addProfile', name: 'Client X' },
      { type: 'renameProfile', profile: TRABAJO, name: 'Work' },
      { type: 'setProfileColor', profile: TRABAJO, color: 1 },
      { type: 'moveProfile', profile: TRABAJO, index: 1 },
    ]);
  });

  it('chooses which profile takes over the items of a deleted one', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('4d');

    const list = await popup(/Delete “Trabajo”/);
    expect(within(list).getAllByRole('option').map((option) => option.textContent)).toEqual([
      '1Personal',
      '2QA',
    ]);
    await user.keyboard('2');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        { type: 'removeProfile', profile: TRABAJO, moveItemsTo: QA },
      ]),
    );
  });

  it('cancels a profile delete with Esc', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('4d');
    await popup(/Delete “Trabajo”/);
    await user.keyboard('{Escape}');

    expect(appliedCommands(calls)).toEqual([]);
    expect(screen.getByRole('dialog', { name: 'settings' })).toBeTruthy();
  });

  it('sets a custom profile color from its hex code', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('4jc#');

    await user.type(await screen.findByRole('textbox', { name: 'custom color' }), 'FF6A3D{Enter}');

    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        { type: 'setProfileColor', profile: PERSONAL, color: '#ff6a3d' },
      ]),
    );
  });
});

describe('data file in settings', () => {
  const folderHandlers = (info: Partial<DataFileInfo>) => ({
    'plugin:dialog|open': () => '/Users/me/Other',
    inspect_data_folder: () => ({
      path: '/Users/me/Other/workspace.json',
      exists: true,
      tickets: 3,
      notes: 1,
      ...info,
    }),
  });

  it('describes the local data file and offers to move it', async () => {
    const { user } = await openSettings();
    await user.keyboard('5');

    const section = screen.getByLabelText('Where your data lives');
    expect(section.textContent).toContain('A local file. Changes save instantly.');
    expect(section.textContent).toContain('workspace.json');
    expect(
      listOf('Data file')
        .getAllByRole('button')
        .map((button) => button.textContent),
    ).toEqual([
      expect.stringMatching(/^Show in/),
      'Move to another folder…',
    ]);
  });

  it('warns when an old config still points at a cloud folder', async () => {
    const { user } = await openSettings(() => ({
      ...snapshotFixture(),
      dataLocation: { kind: 'dropbox', folder: '/Users/me/Dropbox/Tabstage' },
    }));
    await user.keyboard('5');

    expect(screen.getByLabelText('Where your data lives').textContent).toContain(
      'Cloud folders are no longer supported',
    );
  });

  it('shows the data file in its folder with o, Enter or a click', async () => {
    const { calls, user } = await openSettings();
    await user.keyboard('5o');
    await user.keyboard('{Enter}');
    await user.click(screen.getByRole('button', { name: /Show in/ }));

    expect(calls.filter((call) => call.cmd === 'reveal_data_file')).toHaveLength(3);
  });

  it('moves to a folder without data right away', async () => {
    const { calls, user } = await openSettings(undefined, folderHandlers({ exists: false }));
    await user.keyboard('5m');

    await waitFor(() =>
      expect(calls).toContainEqual({
        cmd: 'relocate',
        args: { folder: '/Users/me/Other', mode: 'useExisting' },
      }),
    );
  });

  it('asks what to do with a folder that has data, by key', async () => {
    const { calls, user } = await openSettings(undefined, folderHandlers({}));
    await user.keyboard('5m');

    const list = await popup('That folder already has Tabstage data');
    expect(list.textContent).toContain('3 tickets, 1 note');
    expect(
      within(list)
        .getAllByRole('option')
        .map((option) => option.textContent),
    ).toEqual([
      '1Use that data · 3 tickets, 1 note',
      '2Replace with my current data',
      '3Cancel',
    ]);
    await user.keyboard('2');

    await waitFor(() =>
      expect(calls).toContainEqual({
        cmd: 'relocate',
        args: { folder: '/Users/me/Other', mode: 'replaceWithMine' },
      }),
    );
  });

  it('chooses with j and Enter, and cancels with Esc or the Cancel item', async () => {
    const { calls, user } = await openSettings(undefined, folderHandlers({}));
    await user.keyboard('5m');
    await popup('That folder already has Tabstage data');
    await user.keyboard('{Enter}');
    await waitFor(() =>
      expect(calls).toContainEqual({
        cmd: 'relocate',
        args: { folder: '/Users/me/Other', mode: 'useExisting' },
      }),
    );
    const relocations = () => calls.filter((call) => call.cmd === 'relocate').length;

    await user.keyboard('m');
    await popup('That folder already has Tabstage data');
    await user.keyboard('{Escape}');
    await user.keyboard('m');
    await popup('That folder already has Tabstage data');
    await user.keyboard('3');

    expect(relocations()).toBe(1);
    expect(screen.queryByRole('dialog', { name: /already has/ })).toBeNull();
  });
});

describe('import in settings', () => {
  it('asks for a data file with Enter, and opens the assistant for it', async () => {
    const { calls, user } = await openSettings(
      () => ({ ...snapshotFixture(), legacyBackup: null }),
      {
        'plugin:dialog|open': () => '/old/workspace.v4-backup.json',
        preview_import: () => preview({}),
      },
    );
    await user.keyboard('6');
    expect(screen.getByText(/Bring in groups, folders and tabs/)).toBeTruthy();
    await user.keyboard('{Enter}');

    expect(
      await screen.findByRole('dialog', { name: 'Bring in your previous data' }),
    ).toBeTruthy();
    expect(screen.queryByRole('dialog', { name: 'settings' })).toBeNull();
    expect(calls.some((call) => call.cmd === 'preview_import')).toBe(true);
  });

  it('does nothing when no file is chosen', async () => {
    const { user } = await openSettings();
    await user.keyboard('6{Enter}');

    expect(screen.getByRole('dialog', { name: 'settings' })).toBeTruthy();
    expect(screen.queryByRole('dialog', { name: 'Bring in your previous data' })).toBeNull();
  });
});

const preview = (roles: Record<string, string>): ImportPreview => {
  const workspace = snapshotFixture().workspace;
  return {
    path: '/Users/me/Library/Application Support/io.github.de-hv.tabstage/workspace.v4-backup.json',
    tree: {
      version: 4,
      profiles: [
        {
          id: 'p',
          name: 'Arrive Logistics',
          color: 12,
          items: [
            {
              id: 'g-stg',
              kind: 'group',
              name: 'In STG',
              children: [
                {
                  id: 't-1',
                  kind: 'tab',
                  name: 'CSUI Federated',
                  key: 'CAR-6124',
                  url: 'https://x.dev',
                  children: [],
                },
              ],
            },
          ],
        },
      ],
    },
    summary: {
      roles: { 'g-stg': 'status', 't-1': 'ticket', ...roles } as never,
      statuses: 1,
      tickets: 1,
      notes: 0,
      links: 0,
    },
    preview: { ...workspace, profiles: [workspace.profiles[0]!] },
  };
};

describe('import assistant', () => {
  const withBackup = (): Snapshot => ({
    ...snapshotFixture(),
    legacyBackup: '/old/workspace.v4-backup.json',
  });

  it('opens by itself for data set aside at startup, previews choices and imports them', async () => {
    const { calls, user } = renderRaw({
      snapshot: withBackup,
      preview_import: (args) => preview(args.roles as Record<string, string>),
      import_legacy: () => snapshotFixture(),
    });

    const dialog = await screen.findByRole('dialog', {
      name: 'Bring in your previous data',
    });
    expect(await within(dialog).findByText('CSUI Federated')).toBeTruthy();
    expect(within(dialog).getByRole('combobox', { name: 'What In STG becomes' }).textContent).toBe(
      'Status',
    );

    await chooseOption(
      within(dialog).getByRole('combobox', { name: 'What In STG becomes' }),
      'Note',
    );
    await waitFor(() =>
      expect(calls.filter((call) => call.cmd === 'preview_import').at(-1)?.args).toEqual({
        path: null,
        roles: { 'g-stg': 'note' },
      }),
    );
    await user.click(within(dialog).getByRole('button', { name: /Import/ }));

    expect(calls).toContainEqual({
      cmd: 'import_legacy',
      args: { path: null, roles: { 'g-stg': 'note' } },
    });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  });

  it('explains that a current data file opens instead of being imported', async () => {
    renderRaw({
      snapshot: withBackup,
      preview_import: () => {
        throw appError('currentFile');
      },
    });

    const dialog = await screen.findByRole('dialog', {
      name: 'Bring in your previous data',
    });
    expect((await within(dialog).findByRole('alert')).textContent).toBe(
      'This is a current Tabstage data file, so it opens instead of being imported. In Settings, choose Move to another folder… and pick the folder that holds it.',
    );
  });

  it('can wait: the banner offers it again, and "Not now" stops offering', async () => {
    const { calls, user } = renderRaw({
      snapshot: withBackup,
      preview_import: () => preview({}),
    });

    const dialog = await screen.findByRole('dialog', {
      name: 'Bring in your previous data',
    });
    await user.click(within(dialog).getByRole('button', { name: /Later/ }));
    await user.click(screen.getByRole('button', { name: /Import them/ }));
    expect(
      await screen.findByRole('dialog', {
        name: 'Bring in your previous data',
      }),
    ).toBeTruthy();
    await user.keyboard('{Escape}');
    await user.click(screen.getByRole('button', { name: /Not now/ }));

    expect(calls.map((call) => call.cmd)).toContain('dismiss_import');
  });
});
