import { type KeyboardEvent, type ReactNode, useEffect, useRef, useState } from 'react';

import { KEYMAP, showKeys } from '../lib/keymap';

interface PopupProps {
  title: string;
  onClose: () => void;
  /** Handles keys the popup does not handle itself; Esc always closes. */
  onKeyDown?: (event: KeyboardEvent<HTMLElement>) => void;
  wide?: boolean;
  children: ReactNode;
}

/** A centered box over the window. A click outside it, or Esc, closes it. */
export function Popup({ title, onClose, onKeyDown, wide = false, children }: PopupProps) {
  const box = useRef<HTMLFieldSetElement>(null);

  useEffect(() => {
    if (box.current && !box.current.contains(document.activeElement)) box.current.focus();
  }, []);

  return (
    <>
      <div className="popup__backdrop" onMouseDown={onClose} />
      <fieldset
        ref={box}
        className="popup"
        data-wide={wide}
        role="dialog"
        aria-label={title}
        tabIndex={-1}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            event.preventDefault();
            event.stopPropagation();
            onClose();
            return;
          }
          onKeyDown?.(event);
        }}
      >
        <legend className="popup__title">{title}</legend>
        {children}
      </fieldset>
    </>
  );
}

export interface ListItem {
  id: string;
  label: ReactNode;
  /** The key that chooses it, such as `1`; shown before the label. */
  key?: string;
  /** Shows ● after the label. */
  current?: boolean;
  /** Shows [x] or [ ] before the label. */
  checked?: boolean;
}

interface ListProps {
  title: string;
  items: ListItem[];
  /** Index of the row to start on. */
  initial?: number;
  onChoose: (id: string) => void;
  onClose: () => void;
  /** Replaces Enter's choose, e.g. to close a list of toggles. */
  onEnter?: () => void;
  /** Space chooses too, for lists of toggles. */
  spaceChooses?: boolean;
  /** Extra keys: return true when handled. */
  onExtraKey?: (key: string) => boolean;
  hint: string;
  empty?: string;
}

/** A list popup: j/k or arrows move, Enter chooses, the item's own key chooses. */
export function ListPopup({
  title,
  items,
  initial = 0,
  onChoose,
  onClose,
  onEnter,
  spaceChooses = false,
  onExtraKey,
  hint,
  empty,
}: ListProps) {
  const [index, setIndex] = useState(Math.min(initial, Math.max(items.length - 1, 0)));
  const current = Math.min(index, Math.max(items.length - 1, 0));

  return (
    <Popup
      title={title}
      onClose={onClose}
      onKeyDown={(event) => {
        if (event.metaKey || event.ctrlKey || event.altKey) return;
        const { key } = event;
        const move = (next: number) => {
          event.preventDefault();
          setIndex(Math.max(0, Math.min(items.length - 1, next)));
        };
        if (key === 'j' || key === 'ArrowDown') return move(current + 1);
        if (key === 'k' || key === 'ArrowUp') return move(current - 1);
        if (key === 'Enter') {
          event.preventDefault();
          if (onEnter) onEnter();
          else if (items[current]) onChoose(items[current].id);
          return;
        }
        if (key === ' ' && spaceChooses) {
          event.preventDefault();
          if (items[current]) onChoose(items[current].id);
          return;
        }
        if (onExtraKey?.(key)) {
          event.preventDefault();
          return;
        }
        const byKey = items.find((item) => item.key === key);
        if (byKey) {
          event.preventDefault();
          onChoose(byKey.id);
        }
      }}
    >
      <ul className="popup__list" role="listbox" aria-label={title}>
        {items.map((item, at) => (
          <li
            key={item.id}
            role="option"
            aria-selected={at === current}
            data-selected={at === current}
            className="popup__item"
            ref={(node) => {
              if (at === current) node?.scrollIntoView?.({ block: 'nearest' });
            }}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onChoose(item.id)}
          >
            <span className="popup__key">{item.key ?? ''}</span>
            {item.checked !== undefined && (
              <span className="popup__check">{item.checked ? '[x]' : '[ ]'}</span>
            )}
            <span className="popup__label">{item.label}</span>
            {item.current && (
              <span className="popup__mark" aria-label="current">
                ●
              </span>
            )}
          </li>
        ))}
        {items.length === 0 && <li className="popup__empty">{empty ?? 'Nothing here'}</li>}
      </ul>
      <p className="popup__hint">{hint}</p>
    </Popup>
  );
}

interface PromptProps {
  title: string;
  initial?: string;
  placeholder?: string;
  /** Resolves to a message to show in the popup, or null once saved. */
  onSubmit: (value: string) => Promise<string | null>;
  onClose: () => void;
  /** Whether an empty value may be saved, e.g. to clear a link. */
  allowEmpty?: boolean;
}

/** One line of text: Enter saves, Esc cancels. */
export function PromptPopup({
  title,
  initial = '',
  placeholder,
  onSubmit,
  onClose,
  allowEmpty = false,
}: PromptProps) {
  const [value, setValue] = useState(initial);
  const [error, setError] = useState('');

  return (
    <Popup title={title} onClose={onClose} wide>
      <form
        className="popup__prompt"
        onSubmit={async (event) => {
          event.preventDefault();
          const text = value.trim();
          if (!text && !allowEmpty) return;
          const failure = await onSubmit(text);
          if (failure) setError(failure);
        }}
      >
        <span className="popup__caret" aria-hidden="true">
          ›
        </span>
        <input
          className="popup__input"
          aria-label={title}
          value={value}
          placeholder={placeholder}
          autoFocus
          spellCheck={false}
          autoComplete="off"
          onFocus={(event) => event.target.select()}
          onChange={(event) => {
            setValue(event.target.value);
            setError('');
          }}
        />
      </form>
      {error && (
        <p className="popup__error" role="alert">
          {error}
        </p>
      )}
      <p className="popup__hint">Enter saves · Esc cancels</p>
    </Popup>
  );
}

interface ConfirmProps {
  message: string;
  onConfirm: () => void;
  onClose: () => void;
}

/** A question only `y` answers yes. */
export function ConfirmPopup({ message, onConfirm, onClose }: ConfirmProps) {
  return (
    <Popup
      title="confirm"
      onClose={onClose}
      wide
      onKeyDown={(event) => {
        if (event.metaKey || event.ctrlKey || event.altKey) return;
        if (event.key === 'y') {
          event.preventDefault();
          onConfirm();
        } else if (event.key === 'n' || event.key === 'N' || event.key === 'Enter') {
          event.preventDefault();
          onClose();
        }
      }}
    >
      <p className="popup__message">
        {message}{' '}
        <button
          type="button"
          className="popup__choice"
          tabIndex={-1}
          onMouseDown={(event) => event.preventDefault()}
          onClick={onConfirm}
        >
          [y/N]
        </button>
      </p>
    </Popup>
  );
}

/** Every key of the keymap, grouped. */
export function HelpPopup({ onClose }: { onClose: () => void }) {
  const groups = [...new Set(KEYMAP.map((entry) => entry.group))];
  return (
    <Popup
      title="keys"
      onClose={onClose}
      wide
      onKeyDown={(event) => {
        if (event.key === '?') {
          event.preventDefault();
          onClose();
        }
      }}
    >
      <div className="help">
        {groups.map((group) => (
          <section key={group} className="help__group" aria-label={group}>
            <h3 className="help__heading">{group}</h3>
            {KEYMAP.filter((entry) => entry.group === group).map((entry) => (
              <div key={entry.id} className="help__row">
                <span className="help__label">{entry.label}</span>
                <kbd className="help__keys">{showKeys(entry)}</kbd>
              </div>
            ))}
          </section>
        ))}
      </div>
      <p className="popup__hint">? or Esc closes</p>
    </Popup>
  );
}
