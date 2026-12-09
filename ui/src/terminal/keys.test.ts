import { describe, expect, it } from 'vitest';

import { type KeyLike, mapKey } from './keys';

const press = (key: string, mods: Partial<KeyLike> = {}): KeyLike => ({
  key,
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});
const meta = (key: string, mods: Partial<KeyLike> = {}) => mapKey(press(key, { metaKey: true, ...mods }));

describe('mapKey', () => {
  it('sends the TUI sequences for the ⌘ shortcuts', () => {
    expect(meta('k')).toEqual({ kind: 'send', data: '\x0b' });
    expect(meta('K')).toEqual({ kind: 'send', data: '\x0b' });
    expect(meta(',')).toEqual({ kind: 'send', data: ',' });
    expect(meta('Enter')).toEqual({ kind: 'send', data: '\x1b\r' });
    expect(meta('s')).toEqual({ kind: 'send', data: '\x13' });
  });

  it('leaves ⌘Q and ⌘W to the app menu', () => {
    expect(meta('q')).toEqual({ kind: 'native' });
    expect(meta('w')).toEqual({ kind: 'native' });
  });

  it('copies on ⌘C and lets xterm paste on ⌘V', () => {
    expect(meta('c')).toEqual({ kind: 'copy' });
    expect(meta('v')).toEqual({ kind: 'pass' });
  });

  it('passes everything without ⌘ to xterm', () => {
    expect(mapKey(press('k'))).toEqual({ kind: 'pass' });
    expect(mapKey(press('k', { ctrlKey: true }))).toEqual({ kind: 'pass' });
    expect(mapKey(press('Enter', { altKey: true }))).toEqual({ kind: 'pass' });
  });

  it('ignores ⌘ combos that also hold ⌃, ⌥ or ⇧', () => {
    expect(meta('k', { ctrlKey: true })).toEqual({ kind: 'pass' });
    expect(meta('Enter', { altKey: true })).toEqual({ kind: 'pass' });
    expect(meta('s', { shiftKey: true })).toEqual({ kind: 'pass' });
  });
});
