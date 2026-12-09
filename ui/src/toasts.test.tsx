import { act, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { footer, renderApp } from './test/render';

describe('footer notices', () => {
  afterEach(() => vi.useRealTimers());

  it('shows a message right-aligned in the footer', async () => {
    const { user } = await renderApp();

    await user.keyboard('u');
    const notice = await within(footer()).findByRole('status');
    expect(notice.textContent).toBe('Nothing to undo');
    expect(notice.className).toBe('footer__notice');
  });

  it('closes by itself after 2.8 seconds', async () => {
    const { user } = await renderApp();
    await user.keyboard('u');
    expect(await within(footer()).findByText('Nothing to undo')).toBeTruthy();

    vi.useFakeTimers();
    // A new notice starts its own timer under fake time.
    await act(async () => {
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'u' }));
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(2900);
    });

    expect(screen.queryByText('Nothing to undo')).toBeNull();
  });

  it('names the browser when a link is already open there', async () => {
    const { user } = await renderApp({ open_ticket: () => 'focusedExisting' });

    await user.keyboard('o');

    expect(await within(footer()).findByText('Already open in Google Chrome')).toBeTruthy();
  });
});
