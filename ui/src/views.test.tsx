import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { appliedCommands, snapshotFixture } from './test/ipc';
import { CARRIER, ONBOARDING, REMOVE_MAP, STANDUP, renderApp, row } from './test/render';

const detail = () => document.querySelector<HTMLElement>('.pane--detail')!;
const field = (label: string) =>
  within(detail()).getByText(label).closest('.field')!.querySelector<HTMLElement>('.field__body')!;

describe('detail pane', () => {
  it('shows the title, a meta line, the fields, sub-tickets and note of a ticket', async () => {
    await renderApp();

    expect(within(detail()).getByRole('heading', { name: 'Carrier Commissions' })).toBeTruthy();
    expect(detail().querySelector('.detail__meta')?.textContent).toBe(
      '◆ epic · CAR-5899 · in Trabajo',
    );
    expect(field('status').textContent).toContain('In TEST');
    expect(field('tags').textContent).toContain('#frontend');
    expect(field('tags').textContent).toContain('#urgent');
    expect(field('link').textContent).toContain('https://');
    expect(field('opens in').textContent).toBe('Google Chrome · Trabajo');
    const subs = within(detail()).getByRole('region', { name: 'Sub-tickets' });
    expect(subs.textContent).toContain('0/1');
    expect(subs.textContent).toContain('Money card');
    expect(within(detail()).getByRole('region', { name: 'note' })).toBeTruthy();
  });

  it('titles the pane with the key of the selected ticket', async () => {
    const { user } = await renderApp();

    expect(detail().querySelector('legend')?.textContent).toBe('[3] CAR-5899');
    await user.click(row(/Onboarding wiki/));
    expect(detail().querySelector('legend')?.textContent).toBe('[3] ticket');
  });

  it('says what is missing and which key adds it', async () => {
    const { user } = await renderApp();

    await user.click(row(/Onboarding wiki/));

    expect(field('status').textContent).toBe('none');
    expect(field('tags').textContent).toBe('none');
    expect(field('link').textContent).toBe('none');
    expect(within(detail()).getByText('No sub-tickets · A adds one')).toBeTruthy();
    expect(within(detail()).getByText('No note · e writes one')).toBeTruthy();
  });

  it('shows no sub-ticket section for a kind that cannot hold them', async () => {
    const snapshot = snapshotFixture();
    const { user } = await renderApp({
      apply: () => {
        snapshot.workspace.profiles[0]!.tickets[0]!.children![0]!.kind = 'task';
        return snapshot;
      },
    });

    await user.click(row(/Money card/));
    await user.keyboard('T');
    await user.keyboard('2');

    await waitFor(() =>
      expect(within(detail()).queryByRole('region', { name: 'Sub-tickets' })).toBeNull(),
    );
  });

  it('opens the status and tag popups from their values, and the link from its value', async () => {
    const { calls, user } = await renderApp();

    await user.click(within(field('status')).getByRole('button'));
    expect(screen.getByRole('dialog', { name: 'status' })).toBeTruthy();
    await user.keyboard('{Escape}');
    await user.click(within(field('tags')).getByRole('button'));
    expect(screen.getByRole('dialog', { name: 'tags' })).toBeTruthy();
    await user.keyboard('{Escape}');
    await user.click(within(field('link')).getByRole('button'));

    expect(calls.some((call) => call.cmd === 'open_ticket' && call.args.ticket === CARRIER)).toBe(
      true,
    );
  });

  it('selects a sub-ticket in the tree from the detail, and goes up to the parent', async () => {
    const { user } = await renderApp();

    await user.click(
      within(within(detail()).getByRole('region', { name: 'Sub-tickets' })).getByText('Money card'),
    );
    expect(row(/Money card/).getAttribute('aria-selected')).toBe('true');
    expect(detail().querySelector('.detail__meta')?.textContent).toBe(
      '■ story · CAR-6020 · in CAR-5899',
    );

    await user.click(within(detail()).getByRole('button', { name: 'CAR-5899' }));
    expect(row(/Carrier Commissions/).getAttribute('aria-selected')).toBe('true');
  });

  it('lists the notes that mention a ticket, and links keys in notes to their tickets', async () => {
    const { user } = await renderApp();

    await user.click(row(/Remove map/));
    await user.click(
      within(within(detail()).getByRole('region', { name: 'Mentioned in' })).getByText(
        'Standup notes',
      ),
    );

    expect(row(/Standup notes/).getAttribute('aria-selected')).toBe('true');
    await user.click(within(detail()).getByRole('link', { name: 'CAR-6163' }));
    expect(row(/Remove map/).getAttribute('aria-selected')).toBe('true');
  });

  it('shows a note with its profile and body, and its checkboxes toggle', async () => {
    const { calls, user } = await renderApp();

    await user.click(row(/Standup notes/));

    expect(detail().querySelector('legend')?.textContent).toBe('[3] note');
    expect(detail().querySelector('.detail__meta')?.textContent).toBe('≡ note · Trabajo');
    await user.click(within(detail()).getByRole('button', { name: 'Mark as done' }));
    await waitFor(() =>
      expect(appliedCommands(calls)).toEqual([
        {
          type: 'setText',
          owner: { note: STANDUP },
          text: 'Yesterday: CAR-6163\n- [x] Ask QA',
        },
      ]),
    );
  });
});

describe('editing the note', () => {
  it('edits in place with e and saves with Esc', async () => {
    const { calls, user } = await renderApp();

    await user.keyboard('e');
    const area = screen.getByRole('textbox', { name: 'Note in Markdown' });
    expect(document.activeElement).toBe(area);
    expect(within(detail()).getByText('Esc or ⌘⏎ saves · Markdown')).toBeTruthy();
    await user.type(area, ' more');
    await user.keyboard('{Escape}');

    const [command] = appliedCommands(calls);
    expect(command).toMatchObject({
      type: 'setText',
      owner: { ticket: CARRIER },
    });
    expect((command as { text: string }).text).toMatch(/ more$/);
    expect(screen.queryByRole('textbox', { name: 'Note in Markdown' })).toBeNull();
  });

  it('saves with ⌘Enter, and leaves the keys to the editor while typing', async () => {
    const { calls, user } = await renderApp();

    await user.click(row(/Onboarding wiki/));
    await user.keyboard('e');
    await user.type(screen.getByRole('textbox', { name: 'Note in Markdown' }), 'jjj sa');
    await user.keyboard('{Meta>}{Enter}{/Meta}');

    expect(appliedCommands(calls)).toEqual([
      { type: 'setText', owner: { ticket: ONBOARDING }, text: 'jjj sa' },
    ]);
  });

  it('applies Markdown shortcuts to the selection', async () => {
    const { user } = await renderApp();

    await user.click(row(/Onboarding wiki/));
    await user.keyboard('e');
    const area = screen.getByRole('textbox', {
      name: 'Note in Markdown',
    }) as HTMLTextAreaElement;
    await user.type(area, 'bold');
    area.setSelectionRange(0, 4);
    fireEvent.keyDown(area, { key: 'b', metaKey: true });

    expect(area.value).toBe('**bold**');
  });

  it('starts from Enter in the detail pane', async () => {
    const { user } = await renderApp();

    await user.keyboard('3{Enter}');

    expect(screen.getByRole('textbox', { name: 'Note in Markdown' })).toBeTruthy();
  });

  it('edits the text of a note', async () => {
    const { calls, user } = await renderApp();

    await user.click(row(/Standup notes/));
    await user.keyboard('e');
    await user.type(screen.getByRole('textbox', { name: 'Note in Markdown' }), '!');
    await user.keyboard('{Escape}');

    expect(appliedCommands(calls)).toEqual([
      {
        type: 'setText',
        owner: { note: STANDUP },
        text: 'Yesterday: CAR-6163\n- [ ] Ask QA!',
      },
    ]);
    expect(REMOVE_MAP).toBeTruthy();
  });
});
