import { listen } from '@tauri-apps/api/event';
import { Command } from 'cmdk';
import { Search } from 'lucide-react';
import { useEffect, useState } from 'react';

import type { Profile, Snapshot } from '../api/types';
import { allTickets, findStatus, profileSlug, tagsOf } from '../lib/workspace';
import type { Selection } from '../state/selection';
import { ItemIcon } from './ItemIcon';
import { StatusPill } from './StatusPill';
import { TagChips } from './TagChip';

/** Emitted by the shell for the global shortcut. */
export const OPEN_PALETTE_EVENT = 'open-palette';

/** Window event the app's own buttons send to open the search. */
const OPEN_PALETTE_WINDOW_EVENT = 'tabstage:open-palette';

export function openPalette() {
  window.dispatchEvent(new Event(OPEN_PALETTE_WINDOW_EVENT));
}

interface Props {
  snapshot: Snapshot;
  /** Shows a ticket or note. */
  onSelect: (selection: Selection) => void;
}

/** Search across every profile: tickets (also by key and status) and notes. */
export function Palette({ snapshot, onSelect }: Props) {
  const [isOpen, setIsOpen] = useState(false);
  const [search, setSearch] = useState('');
  const needle = search.trim().toLowerCase();

  useEffect(() => {
    const unlisten = listen(OPEN_PALETTE_EVENT, () => setIsOpen(true));
    const onOpen = () => setIsOpen(true);
    window.addEventListener(OPEN_PALETTE_WINDOW_EVENT, onOpen);
    return () => {
      window.removeEventListener(OPEN_PALETTE_WINDOW_EVENT, onOpen);
      void unlisten.then((stop) => stop());
    };
  }, []);

  useEffect(() => {
    if (!isOpen) setSearch('');
  }, [isOpen]);

  const run = (action: () => void) => {
    setIsOpen(false);
    action();
  };

  const meta = (profile: Profile, ...path: (string | undefined)[]) => (
    <span className="palette__meta">{[profileSlug(profile.name), ...path].filter(Boolean).join(' · ')}</span>
  );
  const tickets = allTickets(snapshot.workspace);
  const notes = snapshot.workspace.profiles.flatMap((profile) => profile.notes.map((note) => ({ profile, note })));

  return (
    <Command.Dialog
      open={isOpen}
      onOpenChange={setIsOpen}
      label="Search"
      className="palette"
      overlayClassName="dialog__overlay"
      contentClassName="palette__content"
    >
      <div className="palette__bar">
        <Search className="icon" aria-hidden="true" />
        <Command.Input
          className="palette__input"
          placeholder="Search tickets and notes"
          aria-label="Search"
          value={search}
          onValueChange={setSearch}
        />
        <kbd>esc</kbd>
      </div>
      <Command.List className="palette__list">
        <Command.Empty className="palette__empty">Nothing matches.</Command.Empty>
        <Command.Group heading="Tickets" className="palette__group">
          {tickets.map(({ ticket, parent, profile }) => {
            const status = findStatus(snapshot.workspace, ticket.status);
            const tags = tagsOf(snapshot.workspace, ticket);
            // The tags that match the search come first, so they are the ones shown.
            const shownTags = needle
              ? [...tags].sort((a, b) => Number(b.name.toLowerCase().includes(needle)) - Number(a.name.toLowerCase().includes(needle)))
              : tags;
            return (
              <Command.Item
                key={ticket.id}
                value={`${ticket.key ?? ''} ${ticket.title} ${status?.name ?? ''} ${tags.map((tag) => tag.name).join(' ')} ${parent?.title ?? ''} ${profile.name} ${ticket.id}`}
                className="palette__item"
                onSelect={() => run(() => onSelect({ kind: 'ticket', id: ticket.id }))}
              >
                <ItemIcon icon={ticket.icon} kind={ticket.kind ?? 'ticket'} />
                <span className="palette__key">{ticket.key}</span>
                <span className="palette__title">{ticket.title}</span>
                {tags.length > 0 && (
                  <span className="palette__tags">
                    <TagChips tags={shownTags} limit={2} />
                  </span>
                )}
                {meta(profile, parent?.title)}
                {status && <StatusPill name={status.name} color={status.color} />}
              </Command.Item>
            );
          })}
        </Command.Group>
        <Command.Group heading="Notes" className="palette__group">
          {notes.map(({ profile, note }) => (
            <Command.Item
              key={note.id}
              value={`note ${note.title} ${profile.name} ${note.id}`}
              className="palette__item"
              onSelect={() => run(() => onSelect({ kind: 'note', id: note.id }))}
            >
              <ItemIcon icon={note.icon} kind="note" />
              <span className="palette__key">note</span>
              <span className="palette__title">{note.title}</span>
              {meta(profile)}
            </Command.Item>
          ))}
        </Command.Group>
      </Command.List>
      <div className="palette__foot">
        <span>
          <kbd>↑</kbd>
          <kbd>↓</kbd> navigate
        </span>
        <span>
          <kbd>↵</kbd> open
        </span>
        <span className="palette__foot-end">
          <kbd>esc</kbd> close
        </span>
      </div>
    </Command.Dialog>
  );
}
