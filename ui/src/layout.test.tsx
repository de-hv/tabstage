import { screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { Snapshot } from './api/types';
import { appError, appliedCommands, snapshotFixture } from './test/ipc';
import { footer, renderApp, renderRaw, resizeTo, row } from './test/render';

const pane = (name: string) => document.querySelector<HTMLElement>(`.pane--${name}`);
const hints = () => [...footer().querySelectorAll('.footer__hint')].map((hint) => hint.textContent);

describe('header and footer', () => {
  it('shows the name, a tab per profile with the active one selected, and the file state', async () => {
    await renderApp();

    expect(document.querySelector('.header__name')?.textContent).toBe('tabstage');
    expect(screen.getAllByRole('tab').map((tab) => tab.textContent)).toEqual([
      'Trabajo',
      'Personal',
      'QA',
    ]);
    expect(screen.getByRole('tab', { name: 'Trabajo' }).getAttribute('aria-selected')).toBe('true');
    expect(document.querySelector('.header__file')?.textContent).toBe('workspace.json · saved');
  });

  it('shows the hints of the focused pane, each as a key and a label', async () => {
    const { user } = await renderApp();

    expect(hints()).toContain('a add');
    expect(hints()).toContain('A sub-ticket');
    expect(hints()).toContain('/ filter');
    expect(hints()).not.toContain('e edit note');
    await user.keyboard('3');
    expect(hints()).toContain('e edit note');
    expect(hints()).not.toContain('a add');
    await user.keyboard('1');
    expect(hints()).toContain('p unpin');
    await user.keyboard('2');
    expect(footer().querySelector('.footer__key')?.textContent).toBe('j/k');
  });

  it('runs an action when its hint is clicked', async () => {
    const { user } = await renderApp();

    await user.click(within(footer()).getByRole('button', { name: /sub-ticket/ }));

    expect(screen.getByRole('textbox', { name: 'new sub-ticket' })).toBeTruthy();
  });

  it('says when the file has a conflict', async () => {
    const { user } = await renderApp({
      apply: () => {
        throw appError('conflict');
      },
    });

    await user.keyboard('>');

    await waitFor(() =>
      expect(document.querySelector('.header__file')?.textContent).toBe(
        'workspace.json · conflict',
      ),
    );
    expect(screen.getByRole('button', { name: /Keep mine/ })).toBeTruthy();
  });
});

describe('footer by width', () => {
  it('drops the lowest priority hints first and keeps help last', async () => {
    await renderApp();
    const wide = hints().length;

    resizeTo(700);
    await waitFor(() => expect(hints().length).toBeLessThan(wide));
    expect(hints().at(-1)).toBe('? help');
    expect(hints()).toContain('⏎ open');
    expect(hints()).not.toContain('j/k move');
  });
});

describe('panes by width', () => {
  it('shows three panes from 100 cells', async () => {
    await renderApp();

    expect(pane('pins')).toBeTruthy();
    expect(pane('tree')).toBeTruthy();
    expect(pane('detail')).toBeTruthy();
  });

  it('hides the pinned pane from 80 to 99 cells, and ⌘\\ brings it back', async () => {
    const { user } = await renderApp();

    resizeTo(700);
    await waitFor(() => expect(pane('pins')).toBeNull());
    expect(pane('detail')).toBeTruthy();
    await user.keyboard('{Meta>}\\{/Meta}');
    expect(pane('pins')).toBeTruthy();
    await user.keyboard('{Meta>}\\{/Meta}');
    expect(pane('pins')).toBeNull();
  });

  it('hides the pinned pane with ⌘\\ in a wide window, and remembers it', async () => {
    const { user } = await renderApp();

    await user.keyboard('{Meta>}\\{/Meta}');

    expect(pane('pins')).toBeNull();
    expect(localStorage.getItem('tabstage.pinsToggled')).toBe('true');
  });

  it('shows one pane below 80 cells: Enter opens the detail, Esc returns', async () => {
    const { user } = await renderApp();

    resizeTo(560);
    await waitFor(() => expect(pane('detail')).toBeNull());
    expect(pane('pins')).toBeNull();
    expect(row(/Remove map/)).toBeTruthy();

    await user.keyboard('{Enter}');
    expect(pane('tree')).toBeNull();
    expect(
      within(pane('detail')!).getByRole('heading', {
        name: 'Carrier Commissions',
      }),
    ).toBeTruthy();
    await user.keyboard('{Escape}');
    expect(pane('detail')).toBeNull();
    expect(pane('tree')).toBeTruthy();
  });
});

describe('mouse and panels', () => {
  it('focuses a pane with a click and selects a row with a click', async () => {
    const { user } = await renderApp();

    await user.click(within(pane('detail')!).getByRole('heading'));
    expect(pane('detail')?.getAttribute('data-focused')).toBe('true');
    await user.click(row(/Remove map/));
    expect(pane('tree')?.getAttribute('data-focused')).toBe('true');
    expect(row(/Remove map/).getAttribute('aria-selected')).toBe('true');
  });

  it('opens settings with , and closes them with Esc', async () => {
    const { user } = await renderApp();

    await user.keyboard(',');

    expect(await screen.findByRole('dialog', { name: 'settings' })).toBeTruthy();
    await user.keyboard('{Escape}');
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  });
});

describe('what is gone', () => {
  it('has no board, no sidebar and no floating toasts', async () => {
    const { user } = await renderApp();

    expect(screen.queryByRole('list', { name: 'Status board' })).toBeNull();
    expect(screen.queryByRole('navigation', { name: 'Library' })).toBeNull();
    expect(document.querySelector('.board, .sidebar, .toasts')).toBeNull();
    expect(screen.queryByText(/\bboard\b/i)).toBeNull();
    await user.keyboard('?');
    expect(screen.queryByText(/\bboard\b/i)).toBeNull();
  });
});

describe('first run', () => {
  const firstRun = (): Snapshot => ({
    ...snapshotFixture(),
    needsDataFile: true,
  });

  it('asks where to save, with the default location chosen', async () => {
    const { calls, user } = renderRaw({
      snapshot: firstRun,
      choose_data_file: () => snapshotFixture(),
    });

    const dialog = await screen.findByRole('dialog', {
      name: 'Where should Tabstage save your data?',
    });
    expect(within(dialog).getByRole('radio', { name: /Default location/ })).toHaveProperty(
      'checked',
      true,
    );
    await user.click(within(dialog).getByRole('button', { name: /Continue/ }));

    expect(calls).toContainEqual({
      cmd: 'choose_data_file',
      args: { folder: null },
    });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  });

  it('refuses a cloud folder and explains why', async () => {
    const { user } = renderRaw({
      snapshot: firstRun,
      'plugin:dialog|open': () => '/Users/me/Library/Mobile Documents/com~apple~CloudDocs/Tabstage',
      choose_data_file: () => {
        throw appError('cloudFolder');
      },
    });

    const dialog = await screen.findByRole('dialog');
    await user.click(within(dialog).getByRole('button', { name: /Choose…/ }));
    expect(await within(dialog).findByText(/CloudDocs\/Tabstage/)).toBeTruthy();
    await user.click(within(dialog).getByRole('button', { name: /Continue/ }));

    expect((await within(dialog).findByRole('alert')).textContent).toContain('Pick a local folder');
  });

  it('keeps the keys away from the window behind it', async () => {
    const { calls, user } = renderRaw({ snapshot: firstRun });
    await screen.findByRole('dialog');

    await user.keyboard('>d');

    expect(appliedCommands(calls)).toEqual([]);
  });
});
