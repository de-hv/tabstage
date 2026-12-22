import { screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { appliedCommands } from './test/ipc';
import { PERSONAL, openSettingsSection, renderApp, renderRaw, sidebar } from './test/render';

const switcher = (name: string) => screen.getByRole('button', { name: `Profile: ${name}` });

describe('profile switcher', () => {
  it('shows the active profile with its position, and lists only that profile', async () => {
    await renderApp();

    expect(switcher('Trabajo').textContent).toContain('~/trabajo');
    expect(switcher('Trabajo').textContent).toContain('1/3');
    expect(within(sidebar()).getByText('Remove map')).toBeTruthy();
    expect(within(sidebar()).queryByText('HTTP caching')).toBeNull();
  });

  it('lists every profile with its ticket count and changes the one shown, remembering it', async () => {
    const { user } = await renderApp();

    await user.click(switcher('Trabajo'));
    const menu = await screen.findByRole('menu');
    expect(within(menu).getAllByRole('menuitem').map((item) => item.textContent)).toEqual([
      'TTrabajo3',
      'PPersonal1',
      'QQA0',
      '+ new profile',
      'manage profiles…',
    ]);
    await user.click(within(menu).getByRole('menuitem', { name: /Personal/ }));

    expect(await screen.findByRole('heading', { name: 'Personal' })).toBeTruthy();
    expect(within(sidebar()).getByText('HTTP caching')).toBeTruthy();
    expect(within(sidebar()).queryByText('Remove map')).toBeNull();
    expect(switcher('Personal').textContent).toContain('2/3');
    expect(localStorage.getItem('tabstage.profile')).toBe(PERSONAL);
  });

  it('starts on the remembered profile', async () => {
    localStorage.setItem('tabstage.profile', PERSONAL);
    renderRaw();

    expect(await screen.findByRole('button', { name: 'Profile: Personal' })).toBeTruthy();
    expect(within(sidebar()).getByText('HTTP caching')).toBeTruthy();
  });

  it('adds a profile from "+ new profile"', async () => {
    const { calls, user } = await renderApp();

    await user.click(switcher('Trabajo'));
    await user.click(await screen.findByRole('menuitem', { name: '+ new profile' }));
    await user.type(await screen.findByRole('textbox', { name: 'Profile name' }), 'Client X{Enter}');

    expect(appliedCommands(calls)[0]).toMatchObject({ type: 'addProfile', name: 'Client X' });
  });
});

describe('theme', () => {
  it('is dark by default, changes from Settings and is remembered', async () => {
    const { user } = await renderApp();
    expect(document.documentElement.dataset.theme).toBe('dark');

    await openSettingsSection(user, 'General');
    await user.click(screen.getByRole('radio', { name: 'Light' }));

    expect(document.documentElement.dataset.theme).toBe('light');
    expect(localStorage.getItem('tabstage.theme')).toBe('light');
  });

  it('starts on the remembered theme', async () => {
    localStorage.setItem('tabstage.theme', 'light');
    await renderApp();

    expect(document.documentElement.dataset.theme).toBe('light');
  });
});
