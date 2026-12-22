import { ExternalLink } from 'lucide-react';
import { type KeyboardEvent, useRef, useState } from 'react';

import { idFromUrl } from '../lib/urls';

interface Props {
  ticketKey: string | undefined;
  link: string | undefined;
  /** Opens the ticket's own address; `undefined` while it has none. */
  onOpen: (() => void) | undefined;
  onCopyId: () => void;
  /** Resolve to an error message to show, or `null` once saved; blank removes the value. */
  onSaveKey: (key: string) => Promise<string | null>;
  onSaveUrl: (url: string) => Promise<string | null>;
  /** Starts editing the id whenever this changes to a new non-zero value. */
}

type Field = 'key' | 'url';

/**
 * The `id` and `link` rows of a ticket's properties, each edited in place.
 * Typing a link into a ticket without an id suggests the id the address ends
 * with; Tab accepts it.
 */
export function IdentityFields({ ticketKey, link, onOpen, onCopyId, onSaveKey, onSaveUrl }: Props) {
  const [editing, setEditing] = useState<Field | null>(null);
  const [draft, setDraft] = useState('');
  const [error, setError] = useState('');
  const saving = useRef(false);

  const start = (field: Field) => {
    setDraft(field === 'key' ? (ticketKey ?? '') : (link ?? ''));
    setError('');
    setEditing(field);
  };

  const suggestion = editing === 'url' && !ticketKey ? idFromUrl(draft) : null;

  const commit = async (alsoSetKey: string | null = null) => {
    if (saving.current || editing === null) return;
    const field = editing;
    const next = draft.trim();
    const unchanged = next === ((field === 'key' ? ticketKey : link) ?? '');
    if (unchanged && alsoSetKey === null) {
      setEditing(null);
      return;
    }
    saving.current = true;
    let failure: string | null = null;
    if (!unchanged) failure = await (field === 'key' ? onSaveKey : onSaveUrl)(next);
    if (!failure && alsoSetKey !== null) failure = await onSaveKey(alsoSetKey);
    saving.current = false;
    if (failure) setError(failure);
    else setEditing(null);
  };

  const keys = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      setEditing(null);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      void commit();
    } else if (event.key === 'Tab' && !event.shiftKey && suggestion) {
      event.preventDefault();
      void commit(suggestion);
    }
  };

  const input = (label: string, placeholder: string) => (
    <input
      className="field-input"
      aria-label={label}
      value={draft}
      placeholder={placeholder}
      maxLength={label === 'Ticket ID' ? 64 : undefined}
      spellCheck={false}
      autoComplete="off"
      autoFocus
      aria-invalid={error ? true : undefined}
      onFocus={(event) => event.target.select()}
      onChange={(event) => {
        setDraft(event.target.value);
        setError('');
      }}
      onKeyDown={keys}
      onBlur={() => void commit()}
    />
  );

  const label = ticketKey || (link ? hostOf(link) : '');
  const errorText = error && (
    <span className="field-error" role="alert">
      {error}
    </span>
  );

  return (
    <>
      <div className="pn">id</div>
      <div className="pv">
        {editing === 'key' ? (
          <>
            {input('Ticket ID', 'PROJ-123')}
            {errorText}
          </>
        ) : ticketKey ? (
          <>
            <button type="button" className="field field--editable field--text" aria-label={`Edit ticket ID ${ticketKey}`} onClick={() => start('key')}>
              {ticketKey}
            </button>
            <button type="button" className="hint" aria-label="Copy ticket ID" onClick={onCopyId}>
              y copy
            </button>
          </>
        ) : suggestion ? (
          <>
            <span className="field field--suggestion">{suggestion}</span>
            <button
              type="button"
              className="hint"
              tabIndex={-1}
              // Keeps the focus in the link field, so the click is not a blur.
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => void commit(suggestion)}
            >
              from link · <kbd>Tab</kbd> to accept
            </button>
          </>
        ) : (
          <button type="button" className="field field--editable field--empty" aria-label="Add ticket ID" onClick={() => start('key')}>
            add id
          </button>
        )}
      </div>
      <div className="pn">link</div>
      <div className="pv">
        {editing === 'url' ? (
          <>
            {input('Ticket link', 'https://… (its page in Jira, Linear…)')}
            {errorText}
          </>
        ) : link ? (
          <>
            <button type="button" className="field field--editable field--text field--link" aria-label="Edit ticket link" title={link} onClick={() => start('url')}>
              {link}
            </button>
            {onOpen && (
              <button type="button" className="icon-button" aria-label={`Open ticket ${label}`} title="Open in the browser" onClick={onOpen}>
                <ExternalLink className="icon" aria-hidden="true" />
              </button>
            )}
          </>
        ) : (
          <button type="button" className="field field--editable field--empty" aria-label="Add ticket link" onClick={() => start('url')}>
            add link
          </button>
        )}
      </div>
    </>
  );
}

/** The host of an address, for a ticket without an id. */
function hostOf(url: string): string {
  try {
    return new URL(url).host || url;
  } catch {
    return url;
  }
}
