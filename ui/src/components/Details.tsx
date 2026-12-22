import { useMemo, useState } from 'react';

import type { AppError, Command, Profile, TextOwner, Workspace } from '../api/types';
import { ticketsByKey } from '../lib/workspace';
import type { ItemActions } from '../state/selection';
import { NoteEditor } from './NoteEditor';

interface Options {
  workspace: Workspace;
  owner: TextOwner;
  text: string | undefined;
  profile: Profile | undefined;
  apply: (command: Command) => Promise<AppError | null>;
  actions: ItemActions;
  /** Bumped by the app (e.g. "Edit note" in a menu) to start editing the text. */
  noteRequest?: number;
  /** Creates a ticket from a line of a note. */
  onCreateTicket?: (text: string) => void;
  onEditingChange: (editing: boolean) => void;
}

/**
 * The Markdown editor for the body of a ticket or note, edited in place.
 * Keys of known tickets in the text show as links to them. `editNote`
 * starts editing, for the E shortcut and the "edit note" button.
 */
export function useDetails(options: Options) {
  const { workspace, owner, text, profile, apply, actions, noteRequest = 0 } = options;
  const [ownNoteRequest, setOwnNoteRequest] = useState(0);
  const keys = useMemo(
    () => new Map([...ticketsByKey(workspace)].map(([key, ticket]) => [key, ticket.id])),
    [workspace],
  );

  const textEditor = (
    <NoteEditor
      note={text}
      onSave={async (next) => !(await apply({ type: 'setText', owner, text: next }))}
      onOpenLink={(url) => profile && actions.openUrl(profile.id, url)}
      ticketKeys={keys}
      onOpenTicket={(ticket) => actions.select({ kind: 'ticket', id: ticket })}
      onCreateTicket={options.onCreateTicket}
      onEditingChange={options.onEditingChange}
      // Either request starts editing; both only grow, so their sum changes with each.
      editRequest={noteRequest + ownNoteRequest}
    />
  );
  return { textEditor, editNote: () => setOwnNoteRequest((count) => count + 1) };
}
