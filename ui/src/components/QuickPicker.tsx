import { Check } from 'lucide-react';
import { type KeyboardEvent, type ReactNode, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import type { Command, Target, Uuid, Workspace } from '../api/types';
import { actedOn, kindCommand, plural, statusCommand } from '../lib/multiSelect';
import { TICKET_KINDS } from '../lib/ticketKinds';
import { findNote, findTicket, sortedTags } from '../lib/workspace';
import { ItemIcon } from './ItemIcon';
import { StatusDot } from './StatusPill';
import { TagMark } from './TagChip';

export interface PickerItem {
  id: string;
  label: string;
  mark?: ReactNode;
  checked: boolean;
}

interface Props {
  title: string;
  items: PickerItem[];
  /** Items show 1 to 9, which pick them. */
  numbered: boolean;
  /** Picking toggles and the picker stays open. */
  multi: boolean;
  /** A field filters the items, so digits are text. */
  searchable: boolean;
  footer: string;
  /** The element the picker sits next to. */
  anchor: Element | null;
  onPick: (id: string) => void;
  onClose: () => void;
}

const GAP = 8;

/**
 * A small list beside the selected row, driven by the keyboard: arrows move,
 * Enter or a number picks, Esc closes. Focus returns to where it was.
 */
export function QuickPicker({ title, items, numbered, multi, searchable, footer, anchor, onPick, onClose }: Props) {
  const root = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(() =>
    Math.max(
      0,
      items.findIndex((item) => item.checked),
    ),
  );
  const [place, setPlace] = useState<{ left: number; top: number }>({ left: GAP, top: GAP });
  const shown = items.filter((item) => item.label.toLowerCase().includes(query.trim().toLowerCase()));
  const current = Math.min(active, Math.max(0, shown.length - 1));

  useLayoutEffect(() => {
    const before = document.activeElement;
    (field.current ?? root.current)?.focus();
    return () => {
      if (before instanceof HTMLElement && before.isConnected) before.focus();
    };
  }, []);

  useLayoutEffect(() => {
    const box = root.current?.getBoundingClientRect();
    const width = box?.width ?? 0;
    const height = box?.height ?? 0;
    const near = anchor?.getBoundingClientRect();
    const left = near ? near.right + GAP : window.innerWidth / 2 - width / 2;
    const top = near ? near.top : window.innerHeight / 3;
    setPlace({
      left: Math.max(GAP, Math.min(left, window.innerWidth - width - GAP)),
      top: Math.max(GAP, Math.min(top, window.innerHeight - height - GAP)),
    });
  }, [anchor, shown.length]);

  const pick = (item: PickerItem | undefined) => {
    if (!item) return;
    onPick(item.id);
    if (!multi) onClose();
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    const last = shown.length - 1;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onClose();
    } else if (event.key === 'ArrowDown' || (!searchable && event.key === 'j')) {
      event.preventDefault();
      setActive(Math.min(last, current + 1));
    } else if (event.key === 'ArrowUp' || (!searchable && event.key === 'k')) {
      event.preventDefault();
      setActive(Math.max(0, current - 1));
    } else if (event.key === 'Enter') {
      event.preventDefault();
      pick(shown[current]);
    } else if (numbered && !searchable && /^[1-9]$/.test(event.key)) {
      event.preventDefault();
      pick(items[Number(event.key) - 1]);
    }
  };

  return createPortal(
    <>
      <div className="quick-picker__backdrop" onPointerDown={onClose} />
      <div ref={root} className="quick-picker" style={place} tabIndex={-1} aria-label={title} role="group" onKeyDown={onKeyDown}>
        <p className="quick-picker__title">{title}</p>
        {searchable && (
          <input
            ref={field}
            className="quick-picker__search"
            aria-label={`Search ${title.toLowerCase()}`}
            placeholder={`Search ${title.toLowerCase()}…`}
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              setActive(0);
            }}
          />
        )}
        <ul role="listbox" aria-label={title} aria-multiselectable={multi}>
          {shown.length === 0 && <li className="quick-picker__empty">Nothing matches.</li>}
          {shown.map((item, index) => (
            <li
              key={item.id}
              role="option"
              aria-selected={item.checked}
              className="quick-picker__item"
              data-active={index === current || undefined}
              onPointerEnter={() => setActive(index)}
              onClick={() => pick(item)}
            >
              {numbered && !searchable && index < 9 ? (
                <kbd>{index + 1}</kbd>
              ) : multi ? (
                <span className="quick-picker__box" data-on={item.checked} />
              ) : null}
              {item.mark}
              <span className="quick-picker__label">{item.label}</span>
              {!multi && item.checked && <Check className="icon quick-picker__check" aria-hidden="true" />}
            </li>
          ))}
        </ul>
        <p className="quick-picker__footer">{footer}</p>
      </div>
    </>,
    document.body,
  );
}

/** The pickers the keyboard opens for the selected item. */
export type PickerKind = 'status' | 'type' | 'tags' | 'profile';

export interface OpenPicker {
  kind: PickerKind;
  target: Target;
  /** The selected tickets a status or type pick applies to, as they were on opening; empty for the target alone. */
  marked: Uuid[];
}

interface ItemPickerProps {
  picker: OpenPicker;
  workspace: Workspace;
  apply: (command: Command) => void;
  anchor: Element | null;
  onClose: () => void;
}

const NONE = '__none';

/** Status, type, tags or profile of a ticket (a note has only a profile), as a `QuickPicker`. */
export function ItemPicker({ picker, workspace, apply, anchor, onClose }: ItemPickerProps) {
  const { target } = picker;
  const ticket = 'ticket' in target ? findTicket(workspace, target.ticket) : null;
  const note = 'note' in target ? findNote(workspace, target.note) : null;
  const ids = ticket ? actedOn(picker.marked, ticket.ticket.id) : [];
  const tickets = ids.flatMap((id) => findTicket(workspace, id)?.ticket ?? []);
  const counted = (title: string) => (ids.length > 1 ? `${title} · ${plural(ids.length, 'ticket')}` : title);
  const common = { anchor, onClose, multi: false, searchable: false, numbered: true } as const;

  if (picker.kind === 'status' && ticket) {
    const all = (status: Uuid | null) => tickets.every((candidate) => (candidate.status ?? null) === status);
    const items: PickerItem[] = [
      ...workspace.statuses.map((status) => ({
        id: status.id,
        label: status.name,
        mark: <StatusDot color={status.color} />,
        checked: all(status.id),
      })),
      { id: NONE, label: 'No status', mark: <StatusDot color={undefined} />, checked: all(null) },
    ];
    return (
      <QuickPicker
        {...common}
        title={counted('Status')}
        items={items}
        footer="1–9 set · ↵ pick · esc close"
        onPick={(id) => apply(statusCommand(ids, id === NONE ? null : id))}
      />
    );
  }
  if (picker.kind === 'type' && ticket) {
    const items = TICKET_KINDS.map((option) => ({
      id: option.kind,
      label: option.label.toLowerCase(),
      mark: <ItemIcon kind={option.kind} />,
      checked: tickets.every((candidate) => (candidate.kind ?? 'ticket') === option.kind),
    }));
    return (
      <QuickPicker
        {...common}
        title={counted('Type')}
        items={items}
        footer="1–4 set · ↵ pick · esc close"
        onPick={(id) => {
          const next = TICKET_KINDS.find((option) => option.kind === id);
          if (next) apply(kindCommand(ids, next.kind));
        }}
      />
    );
  }
  if (picker.kind === 'tags' && ticket) {
    const has = new Set(ticket.ticket.tags ?? []);
    const items = sortedTags(workspace).map((tag) => ({
      id: tag.id,
      label: tag.name,
      mark: <TagMark color={tag.color} />,
      checked: has.has(tag.id),
    }));
    return (
      <QuickPicker
        {...common}
        title="Tags"
        multi
        searchable
        numbered={false}
        items={items}
        footer="↵ toggle · esc close"
        onPick={(id) => apply({ type: 'setTicketTag', ticket: ticket.ticket.id, tag: id, on: !has.has(id) })}
      />
    );
  }
  if (picker.kind === 'profile' && (ticket || note)) {
    const from = (ticket ?? note)!.profile.id;
    const items = workspace.profiles
      .filter((profile) => profile.id !== from)
      .map((profile) => ({ id: profile.id, label: profile.name, checked: false }));
    return (
      <QuickPicker
        {...common}
        title="Move to profile"
        items={items}
        footer="1–9 move · ↵ pick · esc close"
        onPick={(id) =>
          apply(
            ticket
              ? { type: 'moveTicket', ticket: ticket.ticket.id, place: { profile: id }, index: Number.MAX_SAFE_INTEGER }
              : { type: 'moveNote', note: note!.note.id, profile: id, index: Number.MAX_SAFE_INTEGER },
          )
        }
      />
    );
  }
  return null;
}
