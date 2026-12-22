import { describe, expect, it } from 'vitest';

import { snapshotFixture } from '../test/ipc';
import { CARRIER, MONEY, STANDUP } from '../test/render';
import { statusLine } from './statusLine';

const workspace = snapshotFixture().workspace;
const profile = workspace.profiles[0];
const base = {
  workspace,
  profile,
  selection: null,
  settings: null,
  collapsed: false,
  addingTicket: false,
  focus: null,
  picking: false,
  selected: 0,
} as const;

describe('statusLine', () => {
  it('shows the profile alone when nothing is selected', () => {
    const line = statusLine(base);

    expect(line.path).toEqual(['trabajo']);
  });

  it('offers the profile keys only when there is another profile to go to', () => {
    const labels = (profiles: typeof workspace.profiles) => statusLine({ ...base, workspace: { ...workspace, profiles } }).hints.map((hint) => hint.label);

    expect(labels(workspace.profiles.slice(0, 1))).not.toContain('profile');
    expect(labels([...workspace.profiles.slice(0, 1), { ...workspace.profiles[0]!, id: 'other', name: 'Other' }])).toContain('profile');
  });

  it('shows profile, status and ticket for a ticket, and the parent for a sub-ticket', () => {
    expect(statusLine({ ...base, selection: { kind: 'ticket', id: CARRIER } }).path).toEqual(['trabajo', 'in test', 'CAR-5899']);
    expect(statusLine({ ...base, selection: { kind: 'ticket', id: MONEY } }).path).toEqual(['trabajo', 'in test', 'CAR-5899', 'CAR-6020']);
  });

  it('shows notes under "notes"', () => {
    expect(statusLine({ ...base, selection: { kind: 'note', id: STANDUP } }).path).toEqual(['trabajo', 'notes', 'Standup notes']);
  });

  it('shows the keys for typing while a field or the note editor has focus', () => {
    const field = statusLine({ ...base, focus: 'field' });
    const note = statusLine({ ...base, selection: { kind: 'ticket', id: CARRIER }, focus: 'note' });

    expect(field.hints.map((hint) => hint.keys)).toEqual(['↵', 'esc']);
    expect(note.path).toEqual(['trabajo', 'CAR-5899', 'note']);
  });

  it('shows the picker keys while a picker is open', () => {
    expect(statusLine({ ...base, picking: true }).hints.map((hint) => hint.keys)).toEqual(['1–9', '↵', 'esc']);
  });

  it('follows the new ticket form and Settings', () => {
    expect(statusLine({ ...base, addingTicket: true }).path).toEqual(['trabajo', 'new ticket']);
    expect(statusLine({ ...base, settings: 'tags' }).path).toEqual(['settings', 'tags']);
  });
});
