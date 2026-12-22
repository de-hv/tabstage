import type { Profile, Workspace } from '../api/types';
import type { Selection, SettingsSection } from '../state/selection';
import type { FocusKind } from '../state/useFocusKind';
import { shortcutText, shortcutTextAll } from './shortcuts';
import { findNote, findStatus, findTicket, profileSlug } from './workspace';

/** A key and what it does, as the status line shows it. */
export interface Hint {
  keys: string;
  label: string;
}

export interface StatusLineContent {
  path: string[];
  hints: Hint[];
}

interface Input {
  workspace: Workspace;
  /** The profile the sidebar shows, which the selection belongs to. */
  profile: Profile | undefined;
  selection: Selection | null;
  /** The open section of Settings, `null` while it is closed. */
  settings: SettingsSection | null;
  collapsed: boolean;
  /** The new ticket form is open. */
  addingTicket: boolean;
  focus: FocusKind;
  /** A status, type, tag or profile picker is open. */
  picking: boolean;
  /** How many tickets are selected together; 0 without such a selection. */
  selected: number;
}

const hint = (keys: string, label: string): Hint => ({ keys, label });

const keys = (id: Parameters<typeof shortcutText>[0]) => shortcutText(id);
/** "⌥↑↓": the up and down keys of one shortcut shown together. */
const upDown = () => keys('move').replace(/↑$/, '↑↓');

const inItem = (): Hint[] => [hint('j/k ↑↓', ''), hint(upDown(), 'move'), hint('s', 'status'), hint(keys('shortcuts'), 'keys')];
const inProfile = (profiles: number): Hint[] => [
  hint(keys('newTicket'), 'new ticket'),
  ...(profiles > 1 ? [hint(shortcutTextAll('nextProfile'), 'profile')] : []),
  hint(keys('shortcuts'), 'keys'),
];
const inRail = (): Hint[] => [hint(keys('sidebar'), 'expand sidebar'), hint(keys('search'), 'search'), hint(keys('shortcuts'), 'keys')];
const whilePicking = (): Hint[] => [hint('1–9', 'pick'), hint('↵', 'pick'), hint('esc', 'close')];

const named = (item: { key?: string; title: string }) => item.key ?? item.title;

/** What the line at the bottom of the window says: where you are and which keys apply. */
export function statusLine({ workspace, profile, selection, settings, collapsed, addingTicket, focus, picking, selected }: Input): StatusLineContent {
  if (settings) {
    return { path: ['settings', settings], hints: [hint('esc', 'close'), hint(keys('shortcuts'), 'keys')] };
  }

  const root = profile ? [profileSlug(profile.name)] : [];
  let path = root;
  let hints = collapsed ? inRail() : inItem();

  if (selection?.kind === 'ticket') {
    const found = findTicket(workspace, selection.id);
    if (found) {
      const status = findStatus(workspace, (found.parent ?? found.ticket).status);
      path =
        focus === 'note'
          ? [...root, named(found.ticket), 'note']
          : [...root, ...(status ? [status.name.toLowerCase()] : []), ...(found.parent ? [named(found.parent)] : []), named(found.ticket)];
    }
  } else if (selection?.kind === 'note') {
    const found = findNote(workspace, selection.id);
    if (found) path = [...root, 'notes', found.note.title];
  } else if (!collapsed) {
    hints = inProfile(workspace.profiles.length);
  }

  if (addingTicket) {
    return {
      path: [...root, 'new ticket'],
      hints: [hint('Tab', 'accept id'), hint(shortcutText('saveNote'), 'create'), hint('esc', 'cancel')],
    };
  }
  if (selected > 0) {
    path = [...path, `${selected} selected`];
    hints = [hint(keys('copyLink'), 'copy links'), hint(keys('statusPicker'), 'status'), hint(keys('typePicker'), 'type'), hint('esc', 'clear')];
  }
  if (focus === 'note') hints = [hint(shortcutText('saveNote'), 'save'), hint('esc', 'done'), hint(shortcutTextAll('textSize'), 'size')];
  else if (picking) hints = whilePicking();
  else if (focus === 'field') hints = [hint('↵', 'save'), hint('esc', 'cancel')];
  return { path, hints };
}
