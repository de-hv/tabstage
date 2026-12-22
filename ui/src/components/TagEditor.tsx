import * as AlertDialog from '@radix-ui/react-alert-dialog';
import { Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';

import type { AppError, Command, Tag, Workspace } from '../api/types';
import { allTickets, nextTagColor, sortedTags } from '../lib/workspace';
import { InlineInput } from './InlineInput';
import { ProfileColorButton } from './ProfileDot';

interface Props {
  workspace: Workspace;
  apply: (command: Command) => Promise<AppError | null>;
}

/** Tags in alphabetical order: rename, recolor, delete, and add one. */
export function TagEditor({ workspace, apply }: Props) {
  const [removing, setRemoving] = useState<Tag | null>(null);
  const tags = sortedTags(workspace);
  const tickets = allTickets(workspace);
  const inUse = (tag: Tag) => tickets.filter(({ ticket }) => ticket.tags?.includes(tag.id)).length;

  return (
    <>
      {tags.length > 0 && (
        <ul className="tag-list" aria-label="Tags">
          {tags.map((tag) => (
            <li key={tag.id} className="tag-row">
              <ProfileColorButton
                profile={tag}
                shape="swatch"
                onChange={(color) => void apply({ type: 'setTagColor', tag: tag.id, color })}
              />
              <TagName tag={tag} apply={apply} />
              <span className="tag-row__count">
                {inUse(tag)} {inUse(tag) === 1 ? 'ticket' : 'tickets'}
              </span>
              <button
                type="button"
                className="icon-button"
                aria-label={`Delete tag ${tag.name}`}
                onClick={() => (inUse(tag) > 0 ? setRemoving(tag) : void apply({ type: 'removeTag', tag: tag.id }))}
              >
                <Trash2 className="icon" aria-hidden="true" />
              </button>
            </li>
          ))}
        </ul>
      )}
      <div className="tag-list__add">
        <InlineInput
          label="Tag name"
          placeholder="New tag, for example frontend"
          onCancel={() => undefined}
          onSubmit={async (name) => !(await apply({ type: 'addTag', id: crypto.randomUUID(), name, color: nextTagColor(workspace) }))}
        />
      </div>
      <AlertDialog.Root open={removing !== null} onOpenChange={(open) => !open && setRemoving(null)}>
        <AlertDialog.Portal>
          <AlertDialog.Overlay className="dialog__overlay" />
          <AlertDialog.Content className="dialog">
            <AlertDialog.Title className="dialog__title">Delete the “{removing?.name}” tag?</AlertDialog.Title>
            <AlertDialog.Description className="dialog__text">
              {removing && inUse(removing) === 1 ? '1 ticket has' : `${removing ? inUse(removing) : 0} tickets have`} it. They
              keep everything else; only this tag is removed from them.
            </AlertDialog.Description>
            <div className="dialog__actions">
              <AlertDialog.Cancel className="button">Cancel</AlertDialog.Cancel>
              <AlertDialog.Action
                className="button button--danger"
                onClick={() => removing && void apply({ type: 'removeTag', tag: removing.id })}
              >
                Delete tag
              </AlertDialog.Action>
            </div>
          </AlertDialog.Content>
        </AlertDialog.Portal>
      </AlertDialog.Root>
    </>
  );
}

/** Name field that saves on Enter or when it loses focus. */
function TagName({ tag, apply }: { tag: Tag; apply: Props['apply'] }) {
  const [value, setValue] = useState(tag.name);
  useEffect(() => setValue(tag.name), [tag.name]);
  const commit = () => {
    const name = value.trim();
    if (!name) setValue(tag.name);
    else if (name !== tag.name) void apply({ type: 'renameTag', tag: tag.id, name });
  };
  return (
    <input
      className="input tag-row__name"
      aria-label={`Name of ${tag.name}`}
      value={value}
      onChange={(event) => setValue(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        // Enter saves by leaving the field, so the blur does not save again.
        if (event.key === 'Enter') event.currentTarget.blur();
        if (event.key === 'Escape') setValue(tag.name);
      }}
    />
  );
}
