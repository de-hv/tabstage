import { describe, expect, it } from 'vitest';

import {
  type KeyContext,
  type KeyEventLike,
  SHORTCUTS,
  detectOs,
  matchShortcut,
  shortcutDisplay,
  shortcutText,
  shortcutTextAll,
} from './shortcuts';

const key = (init: Partial<KeyEventLike> & { key: string }): KeyEventLike => ({
  code: '',
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...init,
});
const idle: KeyContext = { typing: false, modal: false, inTree: true };

describe('system detection', () => {
  it('shows macOS keys on a Mac and Linux keys elsewhere', () => {
    expect(detectOs('Mozilla/5.0 (Macintosh; Intel Mac OS X)', 'MacIntel')).toBe('mac');
    expect(detectOs('Mozilla/5.0 (X11; Linux x86_64)', 'Linux x86_64')).toBe('linux');
    expect(detectOs('Mozilla/5.0 (Windows NT 10.0)', 'Win32')).toBe('linux');
  });
});

describe('shortcut text', () => {
  it('uses glyphs on macOS and words on Linux', () => {
    expect(shortcutText('search', 'mac')).toBe('⌘K');
    expect(shortcutText('search', 'linux')).toBe('Ctrl+K');
    expect(shortcutText('newNote', 'mac')).toBe('⌘⌥N');
    expect(shortcutText('newNote', 'linux')).toBe('Ctrl+Alt+N');
    expect(shortcutText('quickSearch', 'linux')).toBe('Alt+Shift+K');
    expect(shortcutTextAll('nextProfile', 'mac')).toBe('⌘⇧J ⌘⇧K');
  });

  it('lists Super+, or Ctrl+, for Settings on Linux', () => {
    expect(shortcutDisplay('settings', 'linux')).toEqual([
      [
        ['Super', ','],
        ['Ctrl', ','],
      ],
    ]);
    expect(shortcutDisplay('settings', 'mac')).toEqual([[['⌘', ',']]]);
  });

  it('shows letters in lower case alone and in upper case with a modifier, and hides accepted extras', () => {
    expect(shortcutDisplay('statusPicker', 'mac')).toEqual([[['s']]]);
    expect(shortcutDisplay('delete', 'mac')).toEqual([[['⌫']]]);
    expect(shortcutDisplay('delete', 'linux')).toEqual([[['Delete']]]);
    expect(shortcutDisplay('nextRow', 'mac')).toEqual([
      [['j'], ['↓']],
      [['k'], ['↑']],
    ]);
  });

  it('has a label and keys for every system for every shortcut', () => {
    for (const shortcut of SHORTCUTS) {
      expect(shortcut.label).not.toBe('');
      expect(shortcutDisplay(shortcut.id, 'mac').length).toBeGreaterThan(0);
      expect(shortcutDisplay(shortcut.id, 'linux').length).toBeGreaterThan(0);
    }
  });
});

describe('matching key presses', () => {
  it('maps ⌘ on macOS and Ctrl on Linux to the same shortcut, and not the other way round', () => {
    expect(matchShortcut(key({ key: 'k', metaKey: true }), 'mac', idle)?.id).toBe('search');
    expect(matchShortcut(key({ key: 'k', ctrlKey: true }), 'mac', idle)).toBeNull();
    expect(matchShortcut(key({ key: 'k', ctrlKey: true }), 'linux', idle)?.id).toBe('search');
    expect(matchShortcut(key({ key: 'k', metaKey: true }), 'linux', idle)).toBeNull();
  });

  it('accepts Super+, and Ctrl+, for Settings on Linux', () => {
    expect(matchShortcut(key({ key: ',', metaKey: true }), 'linux', idle)?.id).toBe('settings');
    expect(matchShortcut(key({ key: ',', ctrlKey: true }), 'linux', idle)?.id).toBe('settings');
    expect(matchShortcut(key({ key: ',', metaKey: true }), 'mac', idle)?.id).toBe('settings');
  });

  it('tells the two directions of a pair apart', () => {
    expect(matchShortcut(key({ key: 'j' }), 'mac', idle)).toMatchObject({ id: 'nextRow', variant: 0 });
    expect(matchShortcut(key({ key: 'ArrowUp' }), 'mac', idle)).toMatchObject({ id: 'nextRow', variant: 1 });
    expect(matchShortcut(key({ key: 'J', metaKey: true, shiftKey: true }), 'mac', idle)).toMatchObject({ id: 'nextProfile', variant: 0 });
    expect(matchShortcut(key({ key: 'ArrowRight', shiftKey: true }), 'mac', idle)).toMatchObject({ id: 'stepStatus', variant: 0 });
  });

  it('reads the physical key when ⌥ changes the character', () => {
    expect(matchShortcut(key({ key: '˜', code: 'KeyN', metaKey: true, altKey: true }), 'mac', idle)?.id).toBe('newNote');
    expect(matchShortcut(key({ key: 'n', code: 'KeyN', metaKey: true, shiftKey: true }), 'mac', idle)?.id).toBe('newSubTicket');
  });

  it('matches the number keys with their digit, and Tab only without Shift for nesting', () => {
    expect(matchShortcut(key({ key: '3' }), 'mac', idle)).toMatchObject({ id: 'setStatus', digit: 3 });
    expect(matchShortcut(key({ key: 'Tab' }), 'mac', idle)).toMatchObject({ id: 'nest', chord: 'tab' });
    expect(matchShortcut(key({ key: 'Tab', shiftKey: true }), 'mac', idle)).toMatchObject({ id: 'unnest', chord: 'shift+tab' });
    expect(matchShortcut(key({ key: 'l' }), 'mac', idle)?.id).toBe('tagPicker');
    expect(matchShortcut(key({ key: 'Backspace' }), 'mac', idle)?.id).toBe('delete');
    expect(matchShortcut(key({ key: 'Delete' }), 'mac', idle)?.id).toBe('delete');
  });

  it('never fires single keys while typing or with a menu or dialog open, but still fires the keys with ⌘', () => {
    const typing: KeyContext = { ...idle, typing: true };
    const modal: KeyContext = { ...idle, modal: true };
    for (const context of [typing, modal]) {
      expect(matchShortcut(key({ key: 's' }), 'mac', context)).toBeNull();
      expect(matchShortcut(key({ key: '1' }), 'mac', context)).toBeNull();
      expect(matchShortcut(key({ key: 'ArrowUp', altKey: true }), 'mac', context)).toBeNull();
      expect(matchShortcut(key({ key: 'k', metaKey: true }), 'mac', context)?.id).toBe('search');
    }
  });

  it('leaves arrows and Enter alone when the focus is outside the tree', () => {
    const away: KeyContext = { ...idle, inTree: false };
    expect(matchShortcut(key({ key: 'ArrowDown' }), 'mac', away)).toBeNull();
    expect(matchShortcut(key({ key: 'Enter' }), 'mac', away)).toBeNull();
    expect(matchShortcut(key({ key: 'j' }), 'mac', away)?.id).toBe('nextRow');
  });
});
