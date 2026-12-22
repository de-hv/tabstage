import { NotebookText } from 'lucide-react';
import { useState } from 'react';

import type { AppError, Command, Snapshot } from '../api/types';
import { parseTicketLine } from '../lib/markdown';
import { noteMenu } from '../lib/menus';
import { pressable } from '../lib/pressable';
import { findNote, findStatus, pinnedIndex, profileSlug, ticketsMentionedIn } from '../lib/workspace';
import type { ItemActions, Selection } from '../state/selection';
import { useRowRequests } from '../state/useRowRequests';
import { ActionMenu } from './ActionMenu';
import { useDetails } from './Details';
import { IconPicker } from './IconPicker';
import { InlineInput } from './InlineInput';
import { ItemIcon } from './ItemIcon';
import { StatusDot } from './StatusPill';
import { shortcutText } from '../lib/shortcuts';

interface Props {
  snapshot: Snapshot;
  note: string;
  apply: (command: Command) => Promise<AppError | null>;
  actions: ItemActions;
  onSelect: (selection: Selection) => void;
  /** Bumped to start editing the text. */
  noteRequest: number;
}

/**
 * A note: Markdown for what is not a ticket (standups, plans).
 * Ticket keys in it link to their tickets, and a line can become a ticket.
 */
export function NoteView({ snapshot, note: id, apply, actions, onSelect, noteRequest }: Props) {
  const [renaming, setRenaming] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const [iconOpen, setIconOpen] = useState(false);
  const [editing, setEditing] = useState(false);
  const { workspace } = snapshot;
  const found = findNote(workspace, id);
  const details = useDetails({
    workspace,
    owner: { note: id },
    text: found?.note.body,
    profile: found?.profile,
    apply,
    actions,
    noteRequest,
    onEditingChange: setEditing,
    onCreateTicket: (text) => {
      if (!found) return;
      const { key, title } = parseTicketLine(text);
      void actions.newTicket({ place: { profile: found.profile.id }, title, ...(key ? { key } : {}), status: null });
    },
  });
  useRowRequests(id, 'detail', { rename: () => setRenaming(true), icon: () => setIconOpen(true) });
  if (!found) return null;
  const { profile, note } = found;
  const pinned = pinnedIndex(workspace, { note: id }) !== -1;
  const mentions = ticketsMentionedIn(workspace, note.body);

  return (
    <main className="detail" aria-labelledby="view-title" data-editing={editing}>
      <nav className="crumbs" aria-label="Path">
        <button type="button" className="crumbs__link" onClick={() => onSelect({ kind: 'profile', id: profile.id })}>
          {profileSlug(profile.name)}
        </button>
        <span aria-hidden="true">/</span>
        <span>notes</span>
        <span aria-hidden="true">/</span>
        <b>{note.title}</b>
      </nav>
      <div className="ttl">
        <IconPicker name={note.title} icon={note.icon} open={iconOpen} onOpenChange={setIconOpen} onChange={(icon) => actions.setIcon({ note: id }, icon)}>
          <button type="button" className="ibox" aria-label={`Icon of ${note.title}`}>
            <ItemIcon icon={note.icon} kind="note" />
          </button>
        </IconPicker>
        {renaming ? (
          <InlineInput
            label="New name"
            initial={note.title}
            onCancel={() => setRenaming(false)}
            onSubmit={async (name) => {
              const saved = !(await apply({ type: 'rename', target: { note: id }, name }));
              if (saved) setRenaming(false);
              return saved;
            }}
          />
        ) : (
          <h1 id="view-title" className="ttl__name">
            <span {...pressable(() => setRenaming(true))} className="ttl__edit" title="Click to rename" onClick={() => setRenaming(true)}>
              {note.title}
            </span>
          </h1>
        )}
      </div>

      <div className="props">
        <div className="pn">type</div>
        <div className="pv">
          <span className="field">
            <NotebookText className="icon" aria-hidden="true" />
            note
          </span>
        </div>
        <div className="pn">pinned</div>
        <div className="pv">
          <span className="field">{pinned ? 'yes' : 'no'}</span>
        </div>
        {mentions.length > 0 && (
          <>
            <div className="pn">mentions</div>
            <div className="pv">
              {mentions.map(({ ticket }) => (
                <button key={ticket.id} type="button" className="mention" onClick={() => onSelect({ kind: 'ticket', id: ticket.id })}>
                  <StatusDot color={findStatus(workspace, ticket.status)?.color} />
                  <b>{ticket.key}</b>
                </button>
              ))}
            </div>
          </>
        )}
      </div>

      <div className="acts">
        <button type="button" className="ab ab--primary" onClick={details.editNote}>
          <span className="ab__key" aria-hidden="true">{shortcutText('editNote')}</span> edit note
        </button>
        <button type="button" className="ab" onClick={() => actions.togglePin({ note: id })}>
          <span className="ab__key" aria-hidden="true">{shortcutText('pin')}</span> {pinned ? 'unpin' : 'pin'}
        </button>
        <button type="button" className="ab" onClick={() => actions.requestDelete({ note: id })}>
          delete
        </button>
        <ActionMenu
          label={`Options for ${note.title}`}
          open={menuOpen}
          onOpenChange={setMenuOpen}
          className="ab ab--menu"
          entries={noteMenu(id, { rename: () => setRenaming(true), openLeading: () => setIconOpen(true) }, {
            workspace,
            actions,
            apply: (command) => void apply(command),
            marked: [],
          })}
        />
      </div>

      <div className="dv">
        <span>note</span>
        <i />
      </div>
      {details.textEditor}

      {mentions.length > 0 && (
        <>
          <div className="dv">
            <span>mentions</span>
            <i />
          </div>
          <section className="men" aria-label="Mentions">
            {mentions.map(({ ticket }) => {
              const status = findStatus(workspace, ticket.status);
              return (
                <button key={ticket.id} type="button" className="mr" onClick={() => onSelect({ kind: 'ticket', id: ticket.id })}>
                  <StatusDot color={status?.color} />
                  <span className="muted ticket-key">{ticket.key}</span>
                  {ticket.title}
                  <span className="muted" aria-hidden="true">
                    {status?.name.toLowerCase() ?? 'no status'}
                  </span>
                </button>
              );
            })}
          </section>
        </>
      )}
    </main>
  );
}
