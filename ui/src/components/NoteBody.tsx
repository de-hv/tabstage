import { type KeyboardEvent, type MouseEvent, useEffect, useMemo, useRef, useState } from 'react';
import Markdown, { type Components, defaultUrlTransform } from 'react-markdown';
import remarkBreaks from 'remark-breaks';
import remarkGfm from 'remark-gfm';

import {
  type Format,
  TICKET_LINK_PREFIX,
  applyFormat,
  linkTicketKeys,
  toggleTask,
} from '../lib/markdown';

export const MAX_NOTE_LENGTH = 20_000;

const SHORTCUTS: Record<string, Format> = { b: 'bold', i: 'italic', k: 'link' };

interface Props {
  text: string;
  /** What the section is called after the rule: "note". */
  label: string;
  /** Whether the text is shown in the editor. */
  editing: boolean;
  onEdit: () => void;
  onStopEditing: () => void;
  /** Saves the text; resolves to whether it was saved. */
  onSave: (text: string) => Promise<boolean>;
  onOpenLink: (url: string) => void;
  /** Keys of known tickets (upper case) to their ids; they show as links. */
  ticketKeys: Map<string, string>;
  onOpenTicket: (ticket: string) => void;
}

/** The Markdown text of a ticket or note: rendered, or in an inline editor. */
export function NoteBody({
  text,
  label,
  editing,
  onEdit,
  onStopEditing,
  onSave,
  onOpenLink,
  ticketKeys,
  onOpenTicket,
}: Props) {
  return (
    <section className="note" aria-label={label}>
      <div className="rule">
        <span>── {label}</span>
        <button
          type="button"
          className="rule__hint"
          tabIndex={-1}
          onMouseDown={(event) => event.preventDefault()}
          onClick={onEdit}
        >
          <span className="rule__key">e</span> edit
        </button>
      </div>
      {editing ? (
        <Editor text={text} onSave={onSave} onDone={onStopEditing} />
      ) : text ? (
        <Rendered
          text={text}
          ticketKeys={ticketKeys}
          onToggle={(index) => void onSave(toggleTask(text, index))}
          onOpenLink={(url) =>
            url.startsWith(TICKET_LINK_PREFIX)
              ? onOpenTicket(url.slice(TICKET_LINK_PREFIX.length))
              : onOpenLink(url)
          }
        />
      ) : (
        <p className="note__empty">No note · e writes one</p>
      )}
    </section>
  );
}

function Editor({
  text,
  onSave,
  onDone,
}: {
  text: string;
  onSave: Props['onSave'];
  onDone: () => void;
}) {
  const [draft, setDraft] = useState(text);
  const area = useRef<HTMLTextAreaElement>(null);
  const saved = useRef(text);
  const latest = useRef({ draft, onSave });
  latest.current = { draft, onSave };

  const save = async () => {
    const { draft: value, onSave: send } = latest.current;
    if (value === saved.current) return;
    saved.current = value;
    await send(value);
  };

  // Leaving the editor any other way (another item selected) still keeps the text.
  useEffect(
    () => () => {
      void save();
    },
    [],
  );

  useEffect(() => {
    const field = area.current;
    if (!field) return;
    field.focus();
    field.setSelectionRange(field.value.length, field.value.length);
  }, []);

  const format = (kind: Format) => {
    const field = area.current;
    if (!field) return;
    const edit = applyFormat(draft, field.selectionStart, field.selectionEnd, kind);
    setDraft(edit.text);
    requestAnimationFrame(() => {
      field.focus();
      field.setSelectionRange(edit.start, edit.end);
    });
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === 'Escape' || (event.key === 'Enter' && (event.metaKey || event.ctrlKey))) {
      event.preventDefault();
      void save();
      onDone();
      return;
    }
    const shortcut =
      (event.metaKey || event.ctrlKey) && !event.shiftKey
        ? SHORTCUTS[event.key.toLowerCase()]
        : undefined;
    if (shortcut) {
      event.preventDefault();
      format(shortcut);
    }
  };

  return (
    <>
      <textarea
        ref={area}
        className="note__editor"
        aria-label="Note in Markdown"
        value={draft}
        maxLength={MAX_NOTE_LENGTH}
        rows={Math.min(24, Math.max(8, draft.split('\n').length + 1))}
        spellCheck={false}
        onChange={(event) => setDraft(event.target.value)}
        onBlur={() => void save()}
        onKeyDown={onKeyDown}
      />
      <p className="note__hint">Esc or ⌘⏎ saves · Markdown</p>
    </>
  );
}

interface RenderedProps {
  text: string;
  ticketKeys: Map<string, string>;
  onToggle: (index: number) => void;
  onOpenLink: (url: string) => void;
}

function Rendered({ text, ticketKeys, onToggle, onOpenLink }: RenderedProps) {
  const latest = useRef({ onToggle, onOpenLink });
  latest.current = { onToggle, onOpenLink };
  // Task boxes render in reading order, so a counter gives each one its index.
  const task = useRef(0);
  task.current = 0;

  // Stable, so a re-render (such as focusing the pane on mouse down) keeps the
  // elements, and a click that began on one still lands on it.
  const components = useMemo<Components>(
    () => ({
      a: ({ href, children }) => (
        <a
          href={href}
          onClick={(event: MouseEvent) => {
            event.preventDefault();
            if (href) latest.current.onOpenLink(href);
          }}
        >
          {children}
        </a>
      ),
      input: ({ type, checked }) => {
        if (type !== 'checkbox') return null;
        const index = task.current;
        task.current += 1;
        return (
          <button
            type="button"
            className="md-check"
            data-checked={Boolean(checked)}
            tabIndex={-1}
            aria-label={checked ? 'Mark as not done' : 'Mark as done'}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => latest.current.onToggle(index)}
          >
            {checked ? '[x]' : '[ ]'}
          </button>
        );
      },
    }),
    [],
  );
  return (
    <div className="markdown">
      <Markdown
        remarkPlugins={[remarkGfm, remarkBreaks]}
        components={components}
        urlTransform={(url) =>
          url.startsWith(TICKET_LINK_PREFIX) ? url : defaultUrlTransform(url)
        }
      >
        {linkTicketKeys(text, ticketKeys)}
      </Markdown>
    </div>
  );
}
