import {
  CircleDot,
  Copy,
  CornerLeftUp,
  ExternalLink,
  FolderInput,
  Layers,
  ListPlus,
  ListTree,
  NotebookPen,
  Pencil,
  Pin,
  PinOff,
  Smile,
  Tag,
  Trash2,
} from 'lucide-react';

import type { Command, Ticket as TicketData, Workspace } from '../api/types';
import { actedOn, kindCommand, plural, statusCommand } from './multiSelect';
import { TICKET_KINDS } from './ticketKinds';
import type { MenuEntry } from '../components/ActionMenu';
import type { ItemActions } from '../state/selection';
import { shortcutText } from './shortcuts';
import { findNote, findTicket, pinnedIndex, sortedTags } from './workspace';

/** What a row's menu can ask the row it belongs to. */
export interface RowControls {
  rename: () => void;
  /** Opens the icon (or color) picker on the row's leading button. */
  openLeading: () => void;
}

interface Context {
  workspace: Workspace;
  actions: ItemActions;
  apply: (command: Command) => void;
  /** The tickets selected together; empty without such a selection. */
  marked: TicketData[];
}

const icon = (row: RowControls): MenuEntry => ({ label: 'Change icon…', icon: Smile, keys: shortcutText('icon'), separated: true, onSelect: row.openLeading });
const rename = (row: RowControls): MenuEntry => ({ label: 'Rename', icon: Pencil, keys: shortcutText('rename'), keepsFocus: true, onSelect: row.rename });
const remove = (onSelect: () => void, label = 'Delete…'): MenuEntry => ({
  label,
  icon: Trash2,
  danger: true,
  keys: shortcutText('delete'),
  separated: true,
  onSelect,
});

function pin(context: Context, target: Parameters<ItemActions['togglePin']>[0]): MenuEntry {
  const pinned = pinnedIndex(context.workspace, target) !== -1;
  return { label: pinned ? 'Unpin' : 'Pin to top', icon: pinned ? PinOff : Pin, keys: shortcutText('pin'), onSelect: () => context.actions.togglePin(target) };
}

function moveToProfile(context: Context, from: string, move: (profile: string) => Command): MenuEntry {
  return {
    label: 'Move to profile',
    icon: FolderInput,
    keys: shortcutText('profilePicker'),
    items: context.workspace.profiles
      .filter((profile) => profile.id !== from)
      .map((profile) => ({ label: profile.name, onSelect: () => context.apply(move(profile.id)) })),
  };
}

export function ticketMenu(id: string, row: RowControls, context: Context): MenuEntry[] {
  const found = findTicket(context.workspace, id);
  if (!found) return [];
  const { profile, parent, ticket } = found;
  const { actions, apply, workspace } = context;
  const entries: MenuEntry[] = [];
  const url = ticket.url;
  const marked = context.marked.some((candidate) => candidate.id === id) ? context.marked : [];
  const ids = actedOn(
    marked.map((candidate) => candidate.id),
    id,
  );
  const targets = marked.length > 0 ? marked : [ticket];
  const counted = (label: string) => (marked.length > 0 ? `${label} (${plural(marked.length, 'ticket')})` : label);
  const applyToAll = marked.length > 0 ? actions.organize : apply;
  const allHave = (status: string | null) => targets.every((candidate) => (candidate.status ?? null) === status);
  const links = marked.filter((candidate) => candidate.url).length;
  if (url) entries.push({ label: 'Open', icon: ExternalLink, keys: shortcutText('open'), onSelect: () => actions.openTicket(id) });
  if (marked.length > 0) {
    if (links > 0) {
      const label = `Copy ${plural(links, 'link')}`;
      entries.push({ label, icon: Copy, keys: shortcutText('copyLink'), onSelect: () => actions.copyLinks(marked) });
    }
  } else if (url) {
    entries.push({ label: 'Copy link', icon: Copy, keys: shortcutText('copyLink'), onSelect: () => actions.copyLink(url) });
  }
  if (ticket.key) {
    const key = ticket.key;
    entries.push({ label: 'Copy ID', icon: Copy, keys: shortcutText('copyId'), onSelect: () => actions.copyId(key) });
  }
  entries.push(
    { label: 'Open all', icon: ExternalLink, keys: shortcutText('openAll'), onSelect: () => actions.openTicketAll(id) },
    pin(context, { ticket: id }),
    ...(parent
      ? []
      : [
          {
            label: 'Add sub-ticket',
            icon: ListPlus,
            items: TICKET_KINDS.map((option) => ({
              label: option.kind === 'ticket' ? 'Sub-ticket' : option.label,
              onSelect: () => actions.startAdding({ kind: 'subTicket', parent: id, ticketKind: option.kind }),
            })),
          },
        ]),
    {
      label: counted('Status'),
      icon: CircleDot,
      keys: shortcutText('statusPicker'),
      separated: true,
      items: [
        ...workspace.statuses.map((status, index) => ({
          label: `${allHave(status.id) ? '✓ ' : ''}${status.name}`,
          ...(index < 9 ? { keys: String(index + 1) } : {}),
          onSelect: () => applyToAll(statusCommand(ids, status.id)),
        })),
        { label: `${allHave(null) ? '✓ ' : ''}No status`, onSelect: () => applyToAll(statusCommand(ids, null)) },
        { label: 'Edit statuses…', onSelect: actions.editStatuses },
      ],
    },
    {
      label: 'Tags',
      icon: Tag,
      keys: shortcutText('tagPicker'),
      items: [
        ...sortedTags(workspace).map((tag) => {
          const on = ticket.tags?.includes(tag.id) ?? false;
          return {
            label: `${on ? '✓ ' : ''}${tag.name}`,
            onSelect: () => apply({ type: 'setTicketTag', ticket: id, tag: tag.id, on: !on }),
          };
        }),
        { label: 'Edit tags…', onSelect: actions.editTags },
      ],
    },
    {
      label: counted('Type'),
      icon: Layers,
      keys: shortcutText('typePicker'),
      items: TICKET_KINDS.map((option, index) => ({
        label: `${targets.every((candidate) => (candidate.kind ?? 'ticket') === option.kind) ? '✓ ' : ''}${option.label}`,
        keys: String(index + 1),
        onSelect: () => applyToAll(kindCommand(ids, option.kind)),
      })),
    },
  );
  if (parent) {
    entries.push({
      label: `Move out of “${parent.title}”`,
      icon: CornerLeftUp,
      onSelect: () =>
        apply({
          type: 'moveTicket',
          ticket: id,
          place: { profile: profile.id },
          index: profile.tickets.findIndex((candidate) => candidate.id === parent.id) + 1,
        }),
    });
  } else if (!(ticket.children?.length ?? 0)) {
    entries.push({
      label: 'Make sub-ticket of',
      icon: ListTree,
      items: profile.tickets
        .filter((candidate: TicketData) => candidate.id !== id)
        .map((candidate) => ({
          label: candidate.key ? `${candidate.key} ${candidate.title}` : candidate.title,
          onSelect: () =>
            apply({
              type: 'moveTicket',
              ticket: id,
              place: { ticket: candidate.id },
              index: candidate.children?.length ?? 0,
              // Like a dropped one, it takes its new parent's status (and color).
              ...((ticket.status ?? null) === (candidate.status ?? null) ? {} : { lane: { status: candidate.status ?? null } }),
            }),
        })),
    });
  }
  if (!parent) {
    entries.push(moveToProfile(context, profile.id, (to) => ({ type: 'moveTicket', ticket: id, place: { profile: to }, index: Number.MAX_SAFE_INTEGER })));
  }
  entries.push(
    icon(row),
    rename(row),
    { label: 'Edit note', icon: NotebookPen, keys: shortcutText('editNote'), onSelect: () => actions.editText({ ticket: id }) },
    remove(() => actions.requestDelete({ ticket: id })),
  );
  return entries;
}

export function noteMenu(id: string, row: RowControls, context: Context): MenuEntry[] {
  const found = findNote(context.workspace, id);
  if (!found) return [];
  const { actions } = context;
  return [
    pin(context, { note: id }),
    icon(row),
    rename(row),
    { label: 'Edit note', icon: NotebookPen, keys: shortcutText('editNote'), onSelect: () => actions.editText({ note: id }) },
    moveToProfile(context, found.profile.id, (to) => ({ type: 'moveNote', note: id, profile: to, index: Number.MAX_SAFE_INTEGER })),
    remove(() => actions.requestDelete({ note: id })),
  ];
}
