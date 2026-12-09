import { describe, expect, it } from 'vitest';

import {
  type Context,
  KEYMAP,
  SETTINGS_KEYMAP,
  SETTINGS_SECTIONS,
  entryFor,
  eventKey,
  footerFor,
  settingsEntryFor,
  settingsFooterFor,
  showKey,
} from './lib/keymap';

const PANES = ['tree', 'pins', 'detail'] as const;
const press = (key: string, extra: Partial<KeyboardEvent> = {}) =>
  eventKey({
    key,
    metaKey: false,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    ...extra,
  });

describe('keymap', () => {
  it('gives every action an id, a label and at least one key', () => {
    expect(new Set(KEYMAP.map((entry) => entry.id)).size).toBe(KEYMAP.length);
    for (const entry of KEYMAP) {
      expect(entry.keys.length, entry.id).toBeGreaterThan(0);
      expect(entry.label, entry.id).not.toBe('');
      expect(entry.contexts.length, entry.id).toBeGreaterThan(0);
    }
  });

  it('never uses a key twice in the same pane, global keys included', () => {
    for (const pane of PANES) {
      const seen = new Map<string, string>();
      for (const entry of KEYMAP.filter((candidate) =>
        candidate.contexts.some((context: Context) => context === pane || context === 'global'),
      )) {
        for (const key of entry.keys) {
          expect(
            seen.get(key),
            `${key} in ${pane}: ${seen.get(key)} and ${entry.id}`,
          ).toBeUndefined();
          seen.set(key, entry.id);
        }
      }
    }
  });

  it('keeps Alt combinations free for the global shortcut', () => {
    expect(press('K', { altKey: true, shiftKey: true })).toBeNull();
    expect(KEYMAP.flatMap((entry) => entry.keys).some((key) => key.startsWith('alt'))).toBe(false);
  });

  it('names key presses', () => {
    expect(press('j')).toBe('j');
    expect(press('T', { shiftKey: true })).toBe('T');
    expect(press('k', { metaKey: true })).toBe('mod+k');
    expect(press('K', { ctrlKey: true })).toBe('mod+k');
    expect(press('Enter')).toBe('Enter');
    expect(press('Shift', { shiftKey: true })).toBeNull();
    expect(showKey('mod+k')).toBe('⌘K');
    expect(showKey('ArrowDown')).toBe('↓');
  });

  it('finds the action of a key for a pane', () => {
    expect(entryFor('j', 'tree')?.id).toBe('down');
    expect(entryFor('A', 'tree')?.id).toBe('addChild');
    expect(entryFor('A', 'pins')).toBeUndefined();
    expect(entryFor('mod+k', 'pins')?.id).toBe('palette');
    expect(entryFor(':', 'detail')?.id).toBe('palette');
  });

  it('derives different footer hints for each pane', () => {
    const labels = (pane: (typeof PANES)[number]) =>
      footerFor(pane, false).map(({ keys, label }) => `${keys} ${label}`);
    expect(labels('tree')).toContain('a add');
    expect(labels('tree')).toContain('/ filter');
    expect(labels('tree')).not.toContain('e edit note');
    expect(labels('detail')).toContain('e edit note');
    expect(labels('pins')).toContain('p unpin');
    for (const pane of PANES) expect(labels(pane)).toContain('? help');
  });
});

describe('settings keymap', () => {
  const SCOPES = ['sections', ...SETTINGS_SECTIONS.map((section) => section.id)] as const;

  it('gives every action an id, a label and at least one key', () => {
    expect(new Set(SETTINGS_KEYMAP.map((entry) => entry.id)).size).toBe(SETTINGS_KEYMAP.length);
    for (const entry of SETTINGS_KEYMAP) {
      expect(entry.keys.length, entry.id).toBeGreaterThan(0);
      expect(entry.label, entry.id).not.toBe('');
      expect(entry.scopes.length, entry.id).toBeGreaterThan(0);
    }
  });

  it('never uses a key twice in the same scope', () => {
    for (const scope of SCOPES) {
      const seen = new Map<string, string>();
      for (const entry of SETTINGS_KEYMAP.filter((candidate) => candidate.scopes.includes(scope))) {
        for (const key of entry.keys) {
          expect(
            seen.get(key),
            `${key} in ${scope}: ${seen.get(key)} and ${entry.id}`,
          ).toBeUndefined();
          seen.set(key, entry.id);
        }
      }
    }
  });

  it('does not use Tab, which stays where it is', () => {
    expect(SETTINGS_KEYMAP.flatMap((entry) => entry.keys)).not.toContain('Tab');
  });

  it('finds the action of a key for a scope', () => {
    expect(settingsEntryFor('Escape', 'sections')?.id).toBe('close');
    expect(settingsEntryFor('Escape', 'tags')?.id).toBe('back');
    expect(settingsEntryFor('Enter', 'theme')?.id).toBe('apply');
    expect(settingsEntryFor('J', 'tags')).toBeUndefined();
    expect(settingsEntryFor('b', 'profiles')?.id).toBe('browser');
  });

  it('derives different footer hints for each scope', () => {
    const labels = (scope: (typeof SCOPES)[number]) =>
      settingsFooterFor(scope).map(({ keys, label }) => `${keys} ${label}`);
    expect(labels('sections')).toContain('1–6 section');
    expect(labels('statuses')).toContain('J/K reorder');
    expect(labels('tags')).not.toContain('J/K reorder');
    expect(labels('profiles')).toContain('b browser');
    for (const scope of SCOPES) expect(labels(scope).at(-1)).toBe('? help');
  });
});
