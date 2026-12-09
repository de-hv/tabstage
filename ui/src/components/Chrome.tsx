import { useEffect, useRef } from 'react';

import type { Profile } from '../api/types';
import { type Pane as PaneName, fitHints, footerFor } from '../lib/keymap';
import type { Notice } from '../state/useWorkspace';

const NOTICE_MS = 2800;
/** Cells of the footer's own padding. */
const FOOTER_PADDING = 2;

interface HeaderProps {
  profiles: Profile[];
  active: string;
  onSelect: (profile: string) => void;
  /** File name and state, such as `workspace.json · saved`. */
  fileStatus: string;
}

/** The first row: the app name, a tab per profile and the state of the data file. */
export function Header({ profiles, active, onSelect, fileStatus }: HeaderProps) {
  return (
    <header className="header">
      <span className="header__name">tabstage</span>
      <nav className="header__tabs" role="tablist" aria-label="Profiles">
        {profiles.map((profile) => (
          <button
            key={profile.id}
            type="button"
            role="tab"
            tabIndex={-1}
            aria-selected={profile.id === active}
            className="header__tab"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onSelect(profile.id)}
          >
            {profile.name}
          </button>
        ))}
      </nav>
      <span className="header__hint" aria-hidden="true">
        [ ]
      </span>
      <span className="header__spacer" />
      <span className="header__file">{fileStatus}</span>
    </header>
  );
}

interface FooterProps {
  pane: PaneName;
  /** Whether the selected row of the tickets is a status lane header. */
  onLane: boolean;
  /** Cells the window has. */
  columns: number;
  /** Runs an action, as if its key was pressed. */
  onRun: (id: string) => void;
  filter: string;
  filtering: boolean;
  onFilterChange: (text: string) => void;
  onFilterKeep: () => void;
  onFilterClear: () => void;
  notice: Notice | undefined;
  onNoticeDone: (id: number) => void;
}

/** The last row: key hints for the focused pane, or the filter field, and short messages. */
export function Footer({
  pane,
  onLane,
  columns,
  onRun,
  filter,
  filtering,
  onFilterChange,
  onFilterKeep,
  onFilterClear,
  notice,
  onNoticeDone,
}: FooterProps) {
  const done = useRef(onNoticeDone);
  done.current = onNoticeDone;
  const noticeId = notice?.id;
  useEffect(() => {
    if (noticeId === undefined) return undefined;
    const timer = setTimeout(() => done.current(noticeId), NOTICE_MS);
    return () => clearTimeout(timer);
  }, [noticeId]);

  const reserved =
    (filter && !filtering ? [...`filter: ${filter}`].length + 2 : 0) +
    (notice ? [...notice.text].length + 2 : 0);

  return (
    <footer className="footer">
      {filtering ? (
        <>
          <span className="footer__slash">/</span>
          <input
            className="footer__input"
            aria-label="Filter"
            value={filter}
            autoFocus
            spellCheck={false}
            autoComplete="off"
            onChange={(event) => onFilterChange(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault();
                onFilterKeep();
              } else if (event.key === 'Escape') {
                event.preventDefault();
                onFilterClear();
              }
            }}
          />
          <span className="footer__hint-text">Enter keeps · Esc clears</span>
        </>
      ) : (
        <div className="footer__hints">
          {fitHints(footerFor(pane, onLane), columns - FOOTER_PADDING - reserved).map(
            ({ entry, keys, label }) => (
              <button
                key={entry.id}
                type="button"
                className="footer__hint"
                tabIndex={-1}
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => onRun(entry.id)}
              >
                <span className="footer__key">{keys}</span>{' '}
                <span className="footer__label">{label}</span>
              </button>
            ),
          )}
        </div>
      )}
      <span className="footer__spacer" />
      {filter && !filtering && <span className="footer__filter">filter: {filter}</span>}
      {notice && (
        <span className="footer__notice" role="status">
          {notice.text}
        </span>
      )}
    </footer>
  );
}
