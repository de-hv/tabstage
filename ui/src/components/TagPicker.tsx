import * as Popover from '@radix-ui/react-popover';
import { Command } from 'cmdk';
import { Check, Tag as TagIcon } from 'lucide-react';
import { useState } from 'react';

import type { AppError, Command as AppCommand, Ticket, Workspace } from '../api/types';
import { nextTagColor, sortedTags } from '../lib/workspace';
import { TagMark } from './TagChip';

interface Props {
  workspace: Workspace;
  ticket: Ticket;
  apply: (command: AppCommand) => Promise<AppError | null>;
  /** Opens Settings at the tags. */
  onEditTags: () => void;
}

const CREATE = '__create__';
const EDIT = '__edit__';

/**
 * Matches by the tag name only (items are valued by id). The rows that are
 * always there score lower than a matching tag, so Enter picks a tag first.
 */
function filter(value: string, search: string, keywords: string[] = []): number {
  if (value === CREATE) return 2;
  if (value === EDIT) return 1;
  return keywords.join(' ').toLowerCase().includes(search.trim().toLowerCase()) ? 3 : 0;
}

/**
 * The "Add tags" button of a ticket: a popover to find a tag, tick several
 * without it closing, or create one from what was typed.
 */
export function TagPicker({ workspace, ticket, apply, onEditTags }: Props) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const tags = sortedTags(workspace);
  const has = new Set(ticket.tags ?? []);
  const name = query.trim();
  const canCreate = name !== '' && !tags.some((tag) => tag.name.toLowerCase() === name.toLowerCase());

  const create = async () => {
    const failure = await apply({ type: 'addTag', id: crypto.randomUUID(), name, color: nextTagColor(workspace), ticket: ticket.id });
    if (!failure) setQuery('');
  };

  return (
    <Popover.Root
      open={open}
      onOpenChange={(next) => {
        setOpen(next);
        if (!next) setQuery('');
      }}
    >
      <Popover.Trigger asChild>
        <button type="button" className="tag-add" aria-label="Add tags">
          <TagIcon className="icon" aria-hidden="true" />
          {has.size === 0 ? 'Add tags' : 'Add'}
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content className="tag-picker" align="start" sideOffset={6} collisionPadding={8} aria-label="Tags">
          <Command className="tag-picker__command" label="Find or create a tag" filter={filter}>
            <Command.Input
              className="tag-picker__input"
              placeholder="Find or create a tag"
              aria-label="Find or create a tag"
              value={query}
              onValueChange={setQuery}
            />
            <Command.List className="tag-picker__list" label="Tags" aria-multiselectable="true">
              {tags.map((tag) => {
                const on = has.has(tag.id);
                return (
                  <Command.Item
                    key={tag.id}
                    value={tag.id}
                    keywords={[tag.name]}
                    className="tag-picker__item"
                    aria-checked={on}
                    onSelect={() => void apply({ type: 'setTicketTag', ticket: ticket.id, tag: tag.id, on: !on })}
                  >
                    <TagMark color={tag.color} />
                    <span className="tag-picker__name">{tag.name}</span>
                    {on && <Check className="icon tag-picker__check" aria-hidden="true" />}
                  </Command.Item>
                );
              })}
              {canCreate && (
                <Command.Item value={CREATE} forceMount className="tag-picker__item" onSelect={() => void create()}>
                  <span className="tag-picker__name">Create “{name}”</span>
                </Command.Item>
              )}
              {tags.length === 0 && name === '' && <p className="tag-picker__empty">Type a name to create your first tag.</p>}
              <Command.Item
                value={EDIT}
                forceMount
                className="tag-picker__item tag-picker__item--edit"
                onSelect={() => {
                  setOpen(false);
                  setQuery('');
                  onEditTags();
                }}
              >
                <span className="tag-picker__name">Edit tags…</span>
              </Command.Item>
            </Command.List>
          </Command>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
