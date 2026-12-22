import { NotebookText } from 'lucide-react';
import { useState } from 'react';

import type { AppError, Command, Snapshot, TicketKind } from '../api/types';
import { profileBrowser, shortBrowserName } from '../lib/browsers';
import { ticketMenu } from '../lib/menus';
import { pressable } from '../lib/pressable';
import { profileColor } from '../lib/profileColors';
import { shortcutText } from '../lib/shortcuts';
import { TICKET_KINDS } from '../lib/ticketKinds';
import { WEB_ADDRESS_MESSAGE } from '../lib/urls';
import { findStatus, findTicket, mentionsOf, profileSlug, tagsOf } from '../lib/workspace';
import type { ItemActions, Selection } from '../state/selection';
import { useRowRequests } from '../state/useRowRequests';
import { ActionMenu } from './ActionMenu';
import { BrowserField } from './BrowserField';
import { useDetails } from './Details';
import { IconPicker } from './IconPicker';
import { IdentityFields } from './IdentityFields';
import { InlineInput } from './InlineInput';
import { ItemIcon } from './ItemIcon';
import { Select } from './Select';
import { StatusPicker } from './StatusPill';
import { TagChip } from './TagChip';
import { TagPicker } from './TagPicker';

interface Props {
  snapshot: Snapshot;
  ticket: string;
  apply: (command: Command) => Promise<AppError | null>;
  actions: ItemActions;
  onSelect: (selection: Selection) => void;
  /** Bumped to start editing the note. */
  noteRequest: number;
}

/** A ticket: its properties and actions, its note, and the notes that mention it. */
export function TicketView({ snapshot, ticket: id, apply, actions, onSelect, noteRequest }: Props) {
  const [renaming, setRenaming] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const [iconOpen, setIconOpen] = useState(false);
  const [editingNote, setEditingNote] = useState(false);
  const { workspace } = snapshot;
  const found = findTicket(workspace, id);
  const details = useDetails({
    workspace,
    owner: { ticket: id },
    text: found?.ticket.note,
    profile: found?.profile,
    apply,
    actions,
    noteRequest,
    onEditingChange: setEditingNote,
  });
  useRowRequests(id, 'detail', { rename: () => setRenaming(true), icon: () => setIconOpen(true) });
  if (!found) return null;
  const { profile, parent, ticket } = found;
  const hasChildren = (ticket.children?.length ?? 0) > 0;
  const status = findStatus(workspace, ticket.status);
  const browser = profileBrowser(snapshot, profile.id)?.name;
  const mentions = mentionsOf(workspace, ticket.key);
  const tags = tagsOf(workspace, ticket);
  const here = ticket.key ?? ticket.title;

  return (
    <main className="detail" aria-labelledby="view-title" data-editing={editingNote}>
      <nav className="crumbs" aria-label="Path">
        <button type="button" className="crumbs__link" onClick={() => onSelect({ kind: 'profile', id: profile.id })}>
          {profileSlug(profile.name)}
        </button>
        <span aria-hidden="true">/</span>
        {parent && (
          <>
            <button type="button" className="crumbs__link" onClick={() => onSelect({ kind: 'ticket', id: parent.id })}>
              {parent.key ?? parent.title}
            </button>
            <span aria-hidden="true">/</span>
          </>
        )}
        {editingNote ? (
          <>
            <span>{here}</span>
            <span aria-hidden="true">/</span>
            <b>note</b>
          </>
        ) : (
          <b>{here}</b>
        )}
      </nav>
      <div className="ttl">
        <IconPicker
          name={ticket.title}
          icon={ticket.icon}
          open={iconOpen}
          onOpenChange={setIconOpen}
          onChange={(icon) => actions.setIcon({ ticket: id }, icon)}
        >
          <button
            type="button"
            className="ibox"
            aria-label={`Icon of ${ticket.title}`}
            style={status ? { color: profileColor(status.color) } : undefined}
          >
            <ItemIcon icon={ticket.icon} kind={ticket.kind ?? 'ticket'} />
          </button>
        </IconPicker>
        {renaming ? (
          <InlineInput
            label="New name"
            initial={ticket.title}
            onCancel={() => setRenaming(false)}
            onSubmit={async (name) => {
              const saved = !(await apply({ type: 'rename', target: { ticket: id }, name }));
              if (saved) setRenaming(false);
              return saved;
            }}
          />
        ) : (
          <h1 id="view-title" className="ttl__name">
            <span {...pressable(() => setRenaming(true))} className="ttl__edit" title="Click to rename" onClick={() => setRenaming(true)}>
              {ticket.title}
            </span>
          </h1>
        )}
      </div>

      <div className="props">
        {parent && (
          <>
            <div className="pn">parent</div>
            <div className="pv">
              <button type="button" className="field field--editable par" onClick={() => onSelect({ kind: 'ticket', id: parent.id })}>
                {parent.key ? `${parent.key} ${parent.title}` : parent.title}
              </button>
            </div>
          </>
        )}
        <IdentityFields
          ticketKey={ticket.key}
          link={ticket.url}
          onOpen={ticket.url ? () => actions.openTicket(id) : undefined}
          onCopyId={() => ticket.key && actions.copyId(ticket.key)}
          onSaveKey={async (key) => (await apply({ type: 'setTicketKey', ticket: id, key }))?.message ?? null}
          onSaveUrl={async (next) => {
            const failure = await apply({ type: 'setTicketUrl', ticket: id, url: next });
            return failure ? (failure.code === 'invalidUrl' ? WEB_ADDRESS_MESSAGE : failure.message) : null;
          }}
        />
        <div className="pn">type</div>
        <div className="pv">
          <Select
            className="field-select"
            label="Ticket type"
            autoFocus={false}
            value={ticket.kind ?? 'ticket'}
            onChange={(kind) => void apply({ type: 'setTicketKind', ticket: id, kind: kind as TicketKind })}
            options={TICKET_KINDS.map(({ kind, label, icon: Icon }) => ({
              value: kind,
              label,
              kind,
              leading: <Icon className="icon" aria-hidden="true" />,
            }))}
          />
        </div>
        <div className="pn">status</div>
        <div className="pv">
          <StatusPicker
            statuses={workspace.statuses}
            value={status}
            onChange={(next) => void apply({ type: 'setTicketStatus', ticket: id, status: next })}
            onEditStatuses={actions.editStatuses}
          />
        </div>
        <div className="pn">tags</div>
        <div className="pv" role="group" aria-label="Tags">
          {tags.map((tag) => (
            <TagChip
              key={tag.id}
              tag={tag}
              onRemove={() => void apply({ type: 'setTicketTag', ticket: id, tag: tag.id, on: false })}
            />
          ))}
          <TagPicker workspace={workspace} ticket={ticket} apply={apply} onEditTags={actions.editTags} />
        </div>
        <div className="pn">browser</div>
        <div className="pv">
          <BrowserField snapshot={snapshot} profile={profile} note="profile default" onConfigure={() => actions.configureProfile(profile.id)} />
        </div>
      </div>

      <div className="acts">
        {ticket.url && (
          <button type="button" className="ab ab--primary" onClick={() => actions.openTicket(id)}>
            <span className="ab__key" aria-hidden="true">{shortcutText('open')}</span> {browser ? `open in ${shortBrowserName(browser)}` : 'open'}
          </button>
        )}
        {hasChildren && (
          <button type="button" className="ab" onClick={() => actions.openTicketAll(id)}>
            <span className="ab__key" aria-hidden="true">{shortcutText('openAll')}</span> open all
          </button>
        )}
        <button type="button" className="ab" onClick={details.editNote}>
          <span className="ab__key" aria-hidden="true">{shortcutText('editNote')}</span> edit note
        </button>
        {ticket.url && (
          <button type="button" className="ab" onClick={() => actions.copyLink(ticket.url!)}>
            <span className="ab__key" aria-hidden="true">{shortcutText('copyLink')}</span> copy link
          </button>
        )}
        <ActionMenu
          label={`Options for ${ticket.title}`}
          open={menuOpen}
          onOpenChange={setMenuOpen}
          className="ab ab--menu"
          entries={ticketMenu(id, { rename: () => setRenaming(true), openLeading: () => setIconOpen(true) }, {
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

      <div className="dv">
        <span>mentioned in</span>
        <i />
      </div>
      <section className="men" aria-label="Mentioned in">
        {mentions.length === 0 ? (
          <p className="muted">Not mentioned in any note.</p>
        ) : (
          mentions.map(({ note }) => (
            <button key={note.id} type="button" className="mr" onClick={() => onSelect({ kind: 'note', id: note.id })}>
              <NotebookText className="icon" aria-hidden="true" />
              {note.title}
              <span className="muted" aria-hidden="true">
                note
              </span>
            </button>
          ))
        )}
      </section>
    </main>
  );
}
