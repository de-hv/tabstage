import * as ToggleGroup from '@radix-ui/react-toggle-group';
import { type CSSProperties, type KeyboardEvent, useRef, useState } from 'react';

import type { TicketKind, Uuid, Workspace } from '../api/types';
import { parseTicketLine } from '../lib/markdown';
import { profileColor } from '../lib/profileColors';
import { TICKET_KINDS } from '../lib/ticketKinds';
import { idFromUrl } from '../lib/urls';
import { Select } from './Select';
import { shortcutText } from '../lib/shortcuts';

interface Props {
  workspace: Workspace;
  profileName: string;
  /** The status the form starts with: the group it was opened from. */
  initialStatus: Uuid | null;
  /** Resolves to the error to show, or `null` once the ticket is added. */
  onCreate: (ticket: { title: string; key?: string; url?: string; status: Uuid | null; kind: TicketKind }) => Promise<string | null>;
  onCancel: () => void;
}

const NO_STATUS = '__none';

/** The inline card at the top of the sidebar to add a ticket: link, id, title, type and status. */
export function NewTicketForm({ workspace, profileName, initialStatus, onCreate, onCancel }: Props) {
  const [link, setLink] = useState('');
  const [key, setKey] = useState('');
  /** Once the id was typed in, a suggestion from the link never replaces it. */
  const [keyTouched, setKeyTouched] = useState(false);
  const [title, setTitle] = useState('');
  const [kind, setKind] = useState<TicketKind>('ticket');
  const [status, setStatus] = useState<Uuid | null>(initialStatus);
  const [error, setError] = useState('');
  const saving = useRef(false);

  const suggestion = keyTouched ? null : idFromUrl(link);

  const acceptSuggestion = () => {
    if (!suggestion) return;
    setKey(suggestion);
    setKeyTouched(true);
  };

  const create = async () => {
    if (saving.current) return;
    const parsed = parseTicketLine(title);
    const useParsed = key.trim() === '' && parsed.key !== undefined;
    const finalTitle = (useParsed ? parsed.title : title).trim();
    if (!finalTitle) {
      setError('Give the ticket a title.');
      return;
    }
    const finalKey = key.trim() || parsed.key;
    saving.current = true;
    const failure = await onCreate({
      title: finalTitle,
      ...(finalKey ? { key: finalKey } : {}),
      ...(link.trim() ? { url: link.trim() } : {}),
      status,
      kind,
    });
    saving.current = false;
    if (failure) setError(failure);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLFormElement>) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onCancel();
    } else if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      void create();
    }
  };

  return (
    <form
      className="new-ticket"
      aria-label="New ticket"
      onKeyDown={onKeyDown}
      onSubmit={(event) => {
        event.preventDefault();
        void create();
      }}
    >
      <div className="new-ticket__head">
        <span>NEW TICKET</span>
        <span className="muted">{profileName}</span>
      </div>
      <label className="new-ticket__field">
        <span className="new-ticket__label">link</span>
        <input
          className="new-ticket__input"
          aria-label="Ticket link"
          value={link}
          placeholder="https://… (its page in Jira, Linear…)"
          spellCheck={false}
          autoComplete="off"
          autoFocus
          onChange={(event) => {
            setLink(event.target.value);
            setError('');
          }}
        />
      </label>
      <label className="new-ticket__field">
        <span className="new-ticket__label">id</span>
        <span className="new-ticket__input new-ticket__id" data-suggesting={suggestion !== null && key === ''}>
          <input
            aria-label="Ticket ID"
            value={key}
            maxLength={64}
            placeholder={suggestion ?? 'PROJ-123'}
            spellCheck={false}
            autoComplete="off"
            onChange={(event) => {
              setKey(event.target.value);
              setKeyTouched(true);
            }}
            onKeyDown={(event) => {
              if (event.key === 'Tab' && !event.shiftKey && suggestion && key === '') {
                event.preventDefault();
                acceptSuggestion();
              }
            }}
          />
          {suggestion && key === '' && (
            <button
              type="button"
              className="new-ticket__hint"
              tabIndex={-1}
              // Keeps the focus in the field, so the click is not a blur.
              onMouseDown={(event) => event.preventDefault()}
              onClick={acceptSuggestion}
            >
              from link · <kbd>Tab</kbd> to accept
            </button>
          )}
        </span>
      </label>
      <label className="new-ticket__field">
        <span className="new-ticket__label">title</span>
        <input
          className="new-ticket__input"
          aria-label="Ticket title"
          value={title}
          placeholder="What needs doing?"
          autoComplete="off"
          onChange={(event) => {
            setTitle(event.target.value);
            setError('');
          }}
        />
      </label>
      <div className="new-ticket__row">
        <div className="new-ticket__field">
          <span className="new-ticket__label">type</span>
          <ToggleGroup.Root
            type="single"
            className="new-ticket__kinds"
            aria-label="Ticket type"
            value={kind}
            onValueChange={(next) => next && setKind(next as TicketKind)}
          >
            {TICKET_KINDS.map(({ kind: option, label, icon: Icon }) => (
              <ToggleGroup.Item key={option} value={option} className="new-ticket__kind" aria-label={label} title={label}>
                <Icon className="icon" aria-hidden="true" />
              </ToggleGroup.Item>
            ))}
          </ToggleGroup.Root>
        </div>
        <div className="new-ticket__field">
          <span className="new-ticket__label">status</span>
          <Select
            className="new-ticket__status"
            label="Status"
            autoFocus={false}
            value={status ?? NO_STATUS}
            onChange={(next) => setStatus(next === NO_STATUS ? null : next)}
            options={[
              ...workspace.statuses.map((option) => ({
                value: option.id,
                label: option.name,
                leading: <span className="status-dot" style={{ '--lane': profileColor(option.color) } as CSSProperties} />,
              })),
              { value: NO_STATUS, label: 'No status', leading: <span className="status-dot" data-none="true" /> },
            ]}
          />
        </div>
      </div>
      {error && (
        <p className="add-form__error" role="alert">
          {error}
        </p>
      )}
      <div className="new-ticket__actions">
        <button type="submit" className="ab ab--primary">
          <span className="ab__key" aria-hidden="true">{shortcutText('saveNote')}</span> create
        </button>
        <button type="button" className="ab" onClick={onCancel}>
          <span className="ab__key" aria-hidden="true">esc</span> cancel
        </button>
      </div>
    </form>
  );
}
