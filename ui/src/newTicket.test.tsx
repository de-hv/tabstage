import { screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { appliedCommands } from './test/ipc';
import { REVIEW, TRABAJO, renderApp, sidebar } from './test/render';

async function openForm() {
  const rendered = await renderApp();
  await rendered.user.click(within(sidebar()).getByRole('button', { name: 'New ticket in In review' }));
  const form = screen.getByRole('form', { name: 'New ticket' });
  return { ...rendered, form, id: within(form).getByRole('textbox', { name: 'Ticket ID' }) as HTMLInputElement };
}

describe('new ticket form', () => {
  it('starts in the status of the group it was opened from', async () => {
    const { form } = await openForm();

    expect(within(form).getByRole('combobox', { name: 'Status' }).textContent).toContain('In review');
  });

  it('suggests the id from the link, and Tab accepts it', async () => {
    const { calls, form, id, user } = await openForm();

    await user.type(within(form).getByRole('textbox', { name: 'Ticket link' }), 'https://jira.northwind.io/browse/NW-431');
    expect(id.placeholder).toBe('NW-431');
    expect(within(form).getByText(/from link/)).toBeTruthy();
    await user.click(id);
    await user.keyboard('{Tab}');
    expect(id.value).toBe('NW-431');
    expect(within(form).queryByText(/from link/)).toBeNull();

    await user.type(within(form).getByRole('textbox', { name: 'Ticket title' }), 'Retry webhooks{Meta>}{Enter}{/Meta}');

    expect(appliedCommands(calls)[0]).toMatchObject({
      type: 'addTicket',
      place: { profile: TRABAJO },
      title: 'Retry webhooks',
      key: 'NW-431',
      status: REVIEW,
    });
    expect(appliedCommands(calls)[1]).toEqual({
      type: 'setTicketUrl',
      ticket: expect.anything(),
      url: 'https://jira.northwind.io/browse/NW-431',
    });
  });

  it('accepts the suggestion with a click on its hint', async () => {
    const { form, id, user } = await openForm();

    await user.type(within(form).getByRole('textbox', { name: 'Ticket link' }), 'https://x.com/a/ABC-123/?q=1');
    await user.click(within(form).getByText(/from link/));

    expect(id.value).toBe('ABC-123');
  });

  it('never replaces an id that was typed', async () => {
    const { form, id, user } = await openForm();

    await user.type(id, 'MINE-1');
    await user.type(within(form).getByRole('textbox', { name: 'Ticket link' }), 'https://x.com/browse/OTHER-9');

    expect(id.value).toBe('MINE-1');
    expect(within(form).queryByText(/from link/)).toBeNull();
  });

  it('keeps an erased id empty once it was typed', async () => {
    const { form, id, user } = await openForm();

    await user.type(id, 'A');
    await user.clear(id);
    await user.type(within(form).getByRole('textbox', { name: 'Ticket link' }), 'https://x.com/browse/OTHER-9');

    expect(id.value).toBe('');
    expect(id.placeholder).toBe('PROJ-123');
  });

  it('closes with Escape without adding anything', async () => {
    const { calls, form, user } = await openForm();

    await user.type(within(form).getByRole('textbox', { name: 'Ticket title' }), 'Draft');
    await user.keyboard('{Escape}');

    expect(screen.queryByRole('form', { name: 'New ticket' })).toBeNull();
    expect(appliedCommands(calls)).toEqual([]);
  });

  it('opens with ⌘N and, once closed with Escape, the status line drops the form keys', async () => {
    const { user } = await renderApp();
    const status = () => screen.getByRole('contentinfo', { name: 'Status' }).textContent ?? '';

    await user.keyboard('{Meta>}n{/Meta}');
    expect(await screen.findByRole('form', { name: 'New ticket' })).toBeTruthy();
    expect(status()).toContain('cancel');
    await user.keyboard('{Escape}');

    expect(screen.queryByRole('form', { name: 'New ticket' })).toBeNull();
    await waitFor(() => expect(status()).not.toContain('cancel'));
  });

  it('asks for a title', async () => {
    const { form, user } = await openForm();

    await user.click(within(form).getByRole('button', { name: /create/ }));

    expect((await screen.findByRole('alert')).textContent).toBe('Give the ticket a title.');
  });
});
