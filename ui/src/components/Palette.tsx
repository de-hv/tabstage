import { listen } from '@tauri-apps/api/event';
import { useEffect, useMemo, useRef, useState } from 'react';

import type { Snapshot } from '../api/types';
import { KEYMAP, showKeys } from '../lib/keymap';
import { allTickets, findStatus, pinnedItems, sameTarget, tagsOf } from '../lib/workspace';
import { Glyph } from './ItemRow';
import { Popup } from './Popup';

/** Emitted by the shell for the global shortcut. */
export const OPEN_PALETTE_EVENT = 'open-palette';

/** Calls `onOpen` when the shell's global shortcut is pressed. */
export function useGlobalPaletteShortcut(onOpen: () => void) {
  const latest = useRef(onOpen);
  latest.current = onOpen;
  useEffect(() => {
    const unlisten = listen(OPEN_PALETTE_EVENT, () => latest.current());
    return () => void unlisten.then((stop) => stop());
  }, []);
}

/** How many results show at once; the rest scroll. */
export const PALETTE_ROWS = 9;

type Result =
  | { type: 'command'; id: string; text: string; label: string; keys: string }
  | {
      type: 'ticket';
      id: string;
      text: string;
      rank: number;
      ref: ReturnType<typeof allTickets>[number];
    }
  | {
      type: 'note';
      id: string;
      text: string;
      rank: number;
      title: string;
      profile: string;
    };

interface Props {
  snapshot: Snapshot;
  /** The profile on screen: its items come before those of other profiles. */
  profileId: string;
  onClose: () => void;
  onCommand: (id: string) => void;
  /** Shows a ticket or note in its profile. */
  onJump: (id: string) => void;
}

/** Commands with their keys, tickets and notes of every profile, in one search. */
export function Palette({ snapshot, profileId, onClose, onCommand, onJump }: Props) {
  const { workspace } = snapshot;
  const [query, setQuery] = useState('');
  const [index, setIndex] = useState(0);
  const needle = query.trim().toLowerCase();

  const all = useMemo<Result[]>(() => {
    const pinned = pinnedItems(workspace);
    const rankOf = (target: { ticket: string } | { note: string }, owner: string) => {
      const at = pinned.findIndex((item) => sameTarget(item.target, target));
      return at >= 0 ? at : owner === profileId ? pinned.length : pinned.length + 1;
    };
    const tickets = allTickets(workspace).map((ref): Result => {
      const { ticket, parent, profile } = ref;
      const tags = tagsOf(workspace, ticket)
        .map((tag) => tag.name)
        .join(' ');
      const text = [
        ticket.key,
        ticket.title,
        findStatus(workspace, ticket.status)?.name,
        tags,
        parent?.title,
        profile.name,
      ]
        .filter(Boolean)
        .join(' ');
      return {
        type: 'ticket',
        id: ticket.id,
        text,
        rank: rankOf({ ticket: ticket.id }, profile.id),
        ref,
      };
    });
    const notes = workspace.profiles.flatMap((profile) =>
      profile.notes.map((note): Result => ({
        type: 'note',
        id: note.id,
        text: `${note.title} ${profile.name}`,
        rank: rankOf({ note: note.id }, profile.id),
        title: note.title,
        profile: profile.name,
      })),
    );
    // Tickets come before notes within a profile, as in the tree; the rank puts pinned first, then the current profile.
    const items = [...tickets, ...notes].map((result, at) => ({ result, at }));
    items.sort(
      (a, b) =>
        (a.result as { rank: number }).rank - (b.result as { rank: number }).rank || a.at - b.at,
    );
    const commands = KEYMAP.filter((entry) => entry.palette !== false).map((entry): Result => ({
      type: 'command',
      id: entry.id,
      text: `${entry.label} ${entry.group}`,
      label: entry.label,
      keys: showKeys(entry),
    }));
    return [...items.map((entry) => entry.result), ...commands];
  }, [workspace, profileId]);

  const results = useMemo(() => {
    const matching = all.filter((result) => result.text.toLowerCase().includes(needle));
    if (!needle) return matching;
    const first = (result: Result) =>
      result.type === 'command' && result.label.toLowerCase().startsWith(needle);
    return [...matching.filter(first), ...matching.filter((result) => !first(result))];
  }, [all, needle]);

  const current = Math.min(index, Math.max(results.length - 1, 0));
  const selected = useRef<HTMLLIElement>(null);
  useEffect(() => {
    selected.current?.scrollIntoView?.({ block: 'nearest' });
  }, [current, results]);

  const run = (result: Result | undefined) => {
    if (!result) return;
    onClose();
    if (result.type === 'command') onCommand(result.id);
    else onJump(result.id);
  };

  return (
    <Popup
      title="palette"
      onClose={onClose}
      wide
      onKeyDown={(event) => {
        if (event.key === 'ArrowDown') {
          event.preventDefault();
          setIndex(Math.min(results.length - 1, current + 1));
        } else if (event.key === 'ArrowUp') {
          event.preventDefault();
          setIndex(Math.max(0, current - 1));
        } else if (event.key === 'Enter') {
          event.preventDefault();
          run(results[current]);
        }
      }}
    >
      <div className="popup__prompt">
        <span className="popup__caret" aria-hidden="true">
          ›
        </span>
        <input
          className="popup__input"
          aria-label="Search"
          placeholder="Search tickets, notes and commands"
          value={query}
          autoFocus
          spellCheck={false}
          autoComplete="off"
          onChange={(event) => {
            setQuery(event.target.value);
            setIndex(0);
          }}
        />
      </div>
      <ul
        className="popup__list palette__list"
        role="listbox"
        aria-label="Results"
        style={{ maxHeight: `${PALETTE_ROWS * 1.5}em` }}
      >
        {results.map((result, at) => (
          <li
            key={`${result.type}-${result.id}`}
            ref={at === current ? selected : undefined}
            role="option"
            aria-selected={at === current}
            data-selected={at === current}
            className="popup__item"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => run(result)}
          >
            {result.type === 'command' && (
              <>
                <span className="popup__label">{result.label}</span>
                <kbd className="popup__keys">{result.keys}</kbd>
              </>
            )}
            {result.type === 'ticket' && (
              <>
                <Glyph kind={result.ref.ticket.kind ?? 'story'} icon={result.ref.ticket.icon} />
                {result.ref.ticket.key && <span className="row__key">{result.ref.ticket.key}</span>}
                <span className="popup__label">{result.ref.ticket.title}</span>
                <span className="popup__keys dim">{result.ref.profile.name}</span>
              </>
            )}
            {result.type === 'note' && (
              <>
                <Glyph kind="note" icon={undefined} />
                <span className="popup__label">{result.title}</span>
                <span className="popup__keys dim">{result.profile}</span>
              </>
            )}
          </li>
        ))}
        {results.length === 0 && <li className="popup__empty">Nothing matches</li>}
      </ul>
      <p className="popup__hint">↑↓ move · Enter runs · Esc closes</p>
    </Popup>
  );
}
