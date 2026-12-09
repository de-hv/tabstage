import type { AppError, Command, Snapshot, Ticket } from '../api/types';
import { needsSetup, profileBrowser } from '../lib/browsers';
import { profileColor } from '../lib/profileColors';
import { KIND_GLYPH, allowedChildren, kindInfo } from '../lib/ticketKinds';
import { doneCount } from '../lib/tree';
import { type Current } from '../lib/target';
import { findStatus, mentionsOf, statusWidth, tagsOf, ticketsByKey } from '../lib/workspace';
import { Glyph, StatusWord } from './ItemRow';
import { NoteBody } from './NoteBody';

interface Props {
  snapshot: Snapshot;
  current: Current;
  editing: boolean;
  apply: (command: Command) => Promise<AppError | null>;
  onEdit: () => void;
  onStopEditing: () => void;
  /** Shows a ticket or note in the tree. */
  onSelect: (id: string) => void;
  onStatus: () => void;
  onTags: () => void;
  onOpenLink: () => void;
  onOpenUrl: (profile: string, url: string) => void;
  onConfigureProfile: (profile: string) => void;
}

/** The selected ticket or note: its fields, sub-tickets and Markdown text. */
export function DetailPane({
  snapshot,
  current,
  editing,
  apply,
  onEdit,
  onStopEditing,
  onSelect,
  onStatus,
  onTags,
  onOpenLink,
  onOpenUrl,
  onConfigureProfile,
}: Props) {
  const { workspace } = snapshot;
  const keys = new Map([...ticketsByKey(workspace)].map(([key, ticket]) => [key, ticket.id]));
  const profile = current.profile;
  const common = {
    editing,
    onEdit,
    onStopEditing,
    ticketKeys: keys,
    onOpenTicket: onSelect,
    onOpenLink: (url: string) => onOpenUrl(profile.id, url),
  };

  if (current.kind === 'note') {
    const { note } = current;
    return (
      <div className="detail">
        <h2 className="detail__title">{note.title}</h2>
        <p className="detail__meta">≡ note · {profile.name}</p>
        <NoteBody
          {...common}
          label="note"
          text={note.body ?? ''}
          onSave={async (text) =>
            !(await apply({ type: 'setText', owner: { note: note.id }, text }))
          }
        />
      </div>
    );
  }

  const { ticket, parent } = current.ref;
  const status = findStatus(workspace, ticket.status);
  const tags = tagsOf(workspace, ticket);
  const kind = kindInfo(ticket.kind);
  const children = ticket.children ?? [];
  const canHoldChildren = allowedChildren(ticket.kind).length > 0;
  const browser = profileBrowser(snapshot, profile.id)?.name;
  const mentions = mentionsOf(workspace, ticket.key);
  const { glyph, color } = KIND_GLYPH[ticket.kind ?? 'story'];
  const done = doneCount(workspace, ticket);
  const filled = children.length ? Math.round((done / children.length) * 10) : 0;

  return (
    <div className="detail">
      <h2 className="detail__title">{ticket.title}</h2>
      <p className="detail__meta">
        <span style={{ color }}>{glyph}</span> {kind.kind}
        {ticket.key && <> · {ticket.key}</>}
        {' · in '}
        {parent ? (
          <button
            type="button"
            className="link"
            tabIndex={-1}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onSelect(parent.id)}
          >
            {parent.key ?? parent.title}
          </button>
        ) : (
          profile.name
        )}
      </p>

      <dl className="fields">
        <Field label="status">
          <button
            type="button"
            className="field__value"
            tabIndex={-1}
            onMouseDown={(event) => event.preventDefault()}
            onClick={onStatus}
          >
            {status ? (
              <span style={{ color: profileColor(status.color) }}>{status.name}</span>
            ) : (
              <span className="dim">none</span>
            )}
          </button>
        </Field>
        <Field label="tags">
          <button
            type="button"
            className="field__value"
            tabIndex={-1}
            onMouseDown={(event) => event.preventDefault()}
            onClick={onTags}
          >
            {tags.length > 0 ? (
              tags.map((tag) => (
                <span key={tag.id} className="tag" style={{ color: profileColor(tag.color) }}>
                  #{tag.name}
                </span>
              ))
            ) : (
              <span className="dim">none</span>
            )}
          </button>
        </Field>
        <Field label="link">
          {ticket.url ? (
            <button
              type="button"
              className="field__value field__value--link"
              tabIndex={-1}
              onMouseDown={(event) => event.preventDefault()}
              onClick={onOpenLink}
              title={ticket.url}
            >
              {ticket.url}
            </button>
          ) : (
            <span className="dim">none</span>
          )}
        </Field>
        <Field label="opens in">
          <span>
            {browser ?? 'no browser'} · {profile.name}
          </span>
          {needsSetup(snapshot, profile.id) && (
            <button
              type="button"
              className="link link--acc"
              tabIndex={-1}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => onConfigureProfile(profile.id)}
            >
              not chosen · choose
            </button>
          )}
        </Field>
      </dl>

      {canHoldChildren && (
        <section className="subs" aria-label="Sub-tickets">
          <div className="rule">
            <span>
              ── sub-tickets {children.length > 0 && `${done}/${children.length} `}
              {children.length > 0 && (
                <span className="bar" aria-hidden="true">
                  {'▰'.repeat(filled)}
                  {'▱'.repeat(10 - filled)}
                </span>
              )}
            </span>
          </div>
          {children.length === 0 ? (
            <p className="note__empty">No sub-tickets · A adds one</p>
          ) : (
            children.map((child) => (
              <SubRow key={child.id} child={child} snapshot={snapshot} onSelect={onSelect} />
            ))
          )}
        </section>
      )}

      <NoteBody
        {...common}
        label="note"
        text={ticket.note ?? ''}
        onSave={async (text) =>
          !(await apply({
            type: 'setText',
            owner: { ticket: ticket.id },
            text,
          }))
        }
      />

      {mentions.length > 0 && (
        <section className="subs" aria-label="Mentioned in">
          <div className="rule">
            <span>── mentioned in</span>
          </div>
          {mentions.map(({ note }) => (
            <div
              key={note.id}
              role="button"
              tabIndex={-1}
              className="row row--link"
              onClick={() => onSelect(note.id)}
            >
              <Glyph kind="note" icon={note.icon} />
              <span className="row__title">{note.title}</span>
            </div>
          ))}
        </section>
      )}
    </div>
  );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="field">
      <dt className="field__label">{label}</dt>
      <dd className="field__body">{children}</dd>
    </div>
  );
}

function SubRow({
  child,
  snapshot,
  onSelect,
}: {
  child: Ticket;
  snapshot: Snapshot;
  onSelect: (id: string) => void;
}) {
  return (
    <div role="button" tabIndex={-1} className="row row--link" onClick={() => onSelect(child.id)}>
      <Glyph kind={child.kind ?? 'story'} icon={child.icon} />
      {child.key && <span className="row__key">{child.key}</span>}
      <span className="row__title">{child.title}</span>
      <StatusWord
        status={findStatus(snapshot.workspace, child.status)}
        width={statusWidth(snapshot.workspace)}
      />
    </div>
  );
}
