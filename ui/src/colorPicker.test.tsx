import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { ColorPicker } from './components/ColorPicker';
import { Swatches } from './components/ProfileDot';
import { hexToHsv, hsvToHex } from './lib/color';
import { TRABAJO, renderApp } from './test/render';
import { appliedCommands } from './test/ipc';

describe('color conversion', () => {
  it('round-trips hex through hue, saturation and value', () => {
    for (const hex of ['#ff6a3d', '#000000', '#ffffff', '#3366cc']) expect(hsvToHex(hexToHsv(hex)!)).toBe(hex);
    expect(hexToHsv('nope')).toBeNull();
  });
});

describe('ColorPicker', () => {
  it('applies the typed color, and only when it is a valid hex', async () => {
    const onApply = vi.fn();
    const user = userEvent.setup();
    render(<ColorPicker initial="#112233" onApply={onApply} />);
    const hex = screen.getByRole('textbox', { name: 'Custom color as hex' });
    const apply = screen.getByRole('button', { name: 'apply' });

    await user.clear(hex);
    await user.type(hex, '#12');
    expect(hex.getAttribute('aria-invalid')).toBe('true');
    expect((apply as HTMLButtonElement).disabled).toBe(true);

    await user.clear(hex);
    await user.type(hex, 'FF6A3D');
    expect(hex.getAttribute('aria-invalid')).toBe('false');
    await user.click(apply);
    expect(onApply).toHaveBeenCalledWith('#ff6a3d');
  });

  it('moves with the arrow keys, in larger steps with Shift', () => {
    const onApply = vi.fn();
    render(<ColorPicker initial="#ff0000" onApply={onApply} />);
    const hue = screen.getByRole('slider', { name: 'Hue' });
    const area = screen.getByRole('slider', { name: 'Saturation and brightness' });

    expect(hue.getAttribute('aria-valuenow')).toBe('0');
    fireEvent.keyDown(hue, { key: 'ArrowRight' });
    expect(hue.getAttribute('aria-valuenow')).toBe('1');
    fireEvent.keyDown(hue, { key: 'ArrowRight', shiftKey: true });
    expect(hue.getAttribute('aria-valuenow')).toBe('11');

    fireEvent.keyDown(area, { key: 'ArrowLeft', shiftKey: true });
    expect(area.getAttribute('aria-valuetext')).toBe('saturation 90%, brightness 100%');
    fireEvent.keyDown(area, { key: 'ArrowDown' });
    expect(area.getAttribute('aria-valuetext')).toBe('saturation 90%, brightness 99%');

    fireEvent.click(screen.getByRole('button', { name: 'apply' }));
    expect(onApply).toHaveBeenCalledWith(expect.stringMatching(/^#[0-9a-f]{6}$/));
  });
});

describe('Swatches', () => {
  it('keeps the last custom colors, newest first, at most six', async () => {
    const user = userEvent.setup();
    const onPick = vi.fn();
    render(<Swatches value={undefined} onPick={onPick} />);

    for (const hex of ['#111111', '#222222', '#333333', '#444444', '#555555', '#666666', '#777777']) {
      if (!screen.queryByRole('textbox', { name: 'Custom color as hex' })) await user.click(screen.getByRole('button', { name: /custom/ }));
      const field = screen.getByRole('textbox', { name: 'Custom color as hex' });
      await user.clear(field);
      await user.type(field, `${hex}{Enter}`);
    }

    const recent = screen.getAllByRole('button', { name: /^Recent color/ }).map((button) => button.getAttribute('aria-label'));
    expect(recent).toEqual(['#777777', '#666666', '#555555', '#444444', '#333333', '#222222'].map((hex) => `Recent color ${hex}`));
    expect(onPick).toHaveBeenLastCalledWith('#777777');
    expect(localStorage.getItem('tabstage.recentColors')).toBe('#777777,#666666,#555555,#444444,#333333,#222222');
  });

  it('saves a custom profile color through the app', async () => {
    const { calls, user } = await renderApp();
    await user.click(screen.getByRole('button', { name: 'Color of Trabajo' }));
    await user.click(await screen.findByRole('button', { name: 'custom…' }));
    const field = screen.getByRole('textbox', { name: 'Custom color as hex' });
    await user.clear(field);
    await user.type(field, '#00aa55');
    await user.click(screen.getByRole('button', { name: 'apply' }));

    expect(appliedCommands(calls)).toEqual([{ type: 'setProfileColor', profile: TRABAJO, color: '#00aa55' }]);
  });
});
