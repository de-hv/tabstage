import { screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { appliedCommands, snapshotFixture } from './test/ipc';
import { QA, TRABAJO, chooseOption, openSettingsSection, renderApp } from './test/render';

async function openSettings(section = 'Profiles') {
  const rendered = await renderApp();
  await openSettingsSection(rendered.user, section);
  return rendered;
}

describe('settings', () => {
  it('chooses the browser of a profile, or the system browser', async () => {
    const { calls } = await openSettings();

    const select = screen.getByRole('combobox', { name: 'Browser for QA' });
    expect(select.textContent).toMatch(/^System browser/);
    await chooseOption(select, 'Safari');
    await chooseOption(screen.getByRole('combobox', { name: 'Browser for Trabajo' }), /^System browser/);

    expect(appliedCommands(calls)).toEqual([
      { type: 'bindProfile', profile: QA, browser: 'com.apple.Safari' },
      { type: 'bindProfile', profile: TRABAJO, browser: null },
    ]);
  });

  it('has no browser-profile options', async () => {
    await openSettings();

    expect(screen.queryByRole('combobox', { name: /Browser profile/ })).toBeNull();
    expect(screen.queryByText(/new window/i)).toBeNull();
  });

  it('"manage profiles…" in the profile switcher opens Settings at the profiles', async () => {
    const { user } = await renderApp();

    await user.click(screen.getByRole('button', { name: 'Profile: Trabajo' }));
    await user.click(await screen.findByRole('menuitem', { name: /manage profiles/ }));

    expect(await screen.findByRole('article', { name: 'Profile Trabajo' })).toBeTruthy();
  });

  it('describes the local data file and offers to move it', async () => {
    await openSettings('Data');

    const section = screen.getByRole('region', { name: 'Where your data lives' });
    expect(section.textContent).toContain('A local file. Changes save instantly.');
    expect(within(section).getByRole('button', { name: 'Move to another folder…' })).toBeTruthy();
    expect(section.textContent).not.toContain('Synced');
  });

  it('warns when an old config still points at a cloud folder', async () => {
    const { user } = await renderApp({
      snapshot: () => ({
        ...snapshotFixture(),
        dataLocation: { kind: 'dropbox', folder: '/Users/me/Dropbox/Tabstage' },
      }),
    });
    await openSettingsSection(user, 'Data');

    const section = screen.getByRole('region', { name: 'Where your data lives' });
    expect(section.textContent).toContain('Cloud folders are no longer supported');
  });

  it('shows the data file in Finder', async () => {
    const { calls, user } = await openSettings('Data');

    await user.click(screen.getByRole('button', { name: /Show in/ }));

    expect(calls.some((call) => call.cmd === 'reveal_data_file')).toBe(true);
  });
});
