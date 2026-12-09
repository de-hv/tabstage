import { screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { appliedCommands, snapshotFixture } from './test/ipc';
import { MONEY, STANDUP, footer, renderApp, row, tree } from './test/render';

const pane = (name: string) => document.querySelector<HTMLElement>(`.pane--${name}`)!;

describe('tree pane', () => {
  it('titles the pane with the profile and its ticket count, sub-tickets included', async () => {
    await renderApp();

    expect(pane('tree').querySelector('legend')?.textContent).toBe('[2] Trabajo · 4');
  });

  it('lists tickets with glyph, key, title, done count and status, then notes after a rule', async () => {
    await renderApp();

    const carrier = row(/Carrier Commissions/);
    expect(carrier.querySelector('.row__glyph')?.textContent).toBe('🧪');
    expect(carrier.querySelector('.row__key')?.textContent).toBe('CAR-5899');
    expect(carrier.querySelector('.row__count')?.textContent).toBe('0/1');
    expect(carrier.querySelector('.row__status')?.textContent).toBe('');
    expect(carrier.querySelector('.row__twisty')?.textContent).toBe('▾');
    expect(row(/Remove map/).querySelector('.row__glyph')?.textContent).toBe('■');
    expect(within(tree()).getByText('── notes')).toBeTruthy();
    expect(row(/Standup notes/).querySelector('.row__glyph')?.textContent).toBe('≡');
  });

  it('indents two cells per level and colors the status by its palette color', async () => {
    await renderApp();

    expect((row(/Money card/).querySelector('.row__indent') as HTMLElement).style.width).toBe(
      '4ch',
    );
    expect(
      (row(/Carrier Commissions/).querySelector('.row__indent') as HTMLElement).style.width,
    ).toBe('2ch');
    expect((row(/In review · 1/).querySelector('.row__lane span') as HTMLElement).style.color).toBe(
      'var(--profile-14)',
    );
  });

  it('sizes the status column to the longest status name, the same in every row', async () => {
    await renderApp();

    const widths = [...tree().querySelectorAll<HTMLElement>('.row__status')].map(
      (cell) => cell.style.width,
    );
    expect(new Set(widths)).toEqual(new Set(['9ch']));
  });

  it('marks the selected row with a band and aria-selected, in the focused pane or not', async () => {
    const { user } = await renderApp();

    const first = row(/Carrier Commissions/);
    expect(first.getAttribute('aria-selected')).toBe('true');
    expect(first.getAttribute('data-focused')).toBe('true');
    await user.keyboard('3');
    expect(first.getAttribute('data-focused')).toBe('false');
    expect(first.getAttribute('data-selected')).toBe('true');
  });

  it('selects with a click, and folds with the twisty', async () => {
    const { user } = await renderApp();

    await user.click(row(/Remove map/));
    expect(row(/Remove map/).getAttribute('aria-selected')).toBe('true');
    await user.click(row(/Carrier Commissions/).querySelector('.row__twisty')!);
    expect(within(tree()).queryByText('Money card')).toBeNull();
  });

  it('says how to start when a profile is empty', async () => {
    const { user } = await renderApp();

    await user.keyboard(']]');

    expect(within(pane('tree')).getByText('No tickets yet · a adds one')).toBeTruthy();
  });

  it('shows an empty profile’s detail as nothing selected', async () => {
    const { user } = await renderApp();

    await user.keyboard(']]');

    expect(within(pane('detail')).getByText('Nothing selected')).toBeTruthy();
  });

  it('switches profiles with a click on their tab', async () => {
    const { user } = await renderApp();

    await user.click(screen.getByRole('tab', { name: 'Personal' }));

    expect(row(/HTTP caching/)).toBeTruthy();
    expect(pane('tree').querySelector('legend')?.textContent).toBe('[2] Personal · 1');
  });
});

describe('pinned pane', () => {
  const pinned = () => {
    const snapshot = snapshotFixture();
    snapshot.workspace.pinned = [{ note: STANDUP }, { ticket: MONEY }];
    return snapshot;
  };

  it('lists pinned items, and Enter jumps to one in its profile', async () => {
    const { user } = await renderApp({ snapshot: pinned });

    const list = within(pane('pins'));
    expect(list.getAllByRole('option').map((item) => item.textContent)).toEqual([
      '≡Standup notes',
      '■CAR-6020Money cardIn TEST',
    ]);
    await user.keyboard('1jk');
    expect(within(pane('detail')).getByRole('heading', { name: 'Standup notes' })).toBeTruthy();
    await user.keyboard('j{Enter}');

    expect(row(/Money card/).getAttribute('aria-selected')).toBe('true');
    expect(pane('tree').getAttribute('data-focused')).toBe('true');
  });

  it('unpins with p while it has focus', async () => {
    const { calls, user } = await renderApp({ snapshot: pinned });

    await user.keyboard('1p');

    expect(appliedCommands(calls)).toEqual([{ type: 'unpin', target: { note: STANDUP } }]);
  });

  it('says how to pin when there is nothing pinned', async () => {
    await renderApp();

    expect(within(pane('pins')).getByText('No pinned items · p pins one')).toBeTruthy();
    expect(footer()).toBeTruthy();
  });
});
