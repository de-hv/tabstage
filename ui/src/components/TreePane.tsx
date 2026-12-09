import { useEffect, useRef } from 'react';

import type { Workspace } from '../api/types';
import { doneCount } from '../lib/tree';
import type { Row } from '../lib/tree';
import { profileColor } from '../lib/profileColors';
import { findStatus, statusWidth } from '../lib/workspace';
import { Glyph, StatusWord } from './ItemRow';

interface Props {
  workspace: Workspace;
  rows: Row[];
  selectedId: string | null;
  focused: boolean;
  onSelect: (id: string) => void;
  onOpen: (id: string) => void;
  onToggle: (id: string) => void;
  /** Said when the profile has nothing to list. */
  empty: string;
}

/** A profile's tickets in status lanes, nested, then its notes. The selected row is a background band. */
export function TreePane({
  workspace,
  rows,
  selectedId,
  focused,
  onSelect,
  onOpen,
  onToggle,
  empty,
}: Props) {
  const selected = useRef<HTMLDivElement>(null);
  useEffect(() => {
    selected.current?.scrollIntoView?.({ block: 'nearest' });
  }, [selectedId, rows.length]);

  if (rows.length === 0) return <p className="pane__empty">{empty}</p>;

  return (
    <div className="tree" role="tree" aria-label="Tickets">
      {rows.map((row, index) => {
        if (row.type === 'separator') {
          return (
            <div key="separator" className="row row--rule" aria-hidden="true">
              ── notes
            </div>
          );
        }
        const isSelected = row.id === selectedId;
        const common = {
          ref: isSelected ? selected : undefined,
          role: 'treeitem' as const,
          'aria-selected': isSelected,
          'data-selected': isSelected,
          'data-focused': focused,
          className: 'row',
          onClick: () => onSelect(row.id),
          onDoubleClick: () => onOpen(row.id),
        };
        if (row.type === 'lane') {
          return (
            <div
              key={row.id}
              {...common}
              aria-level={1}
              aria-expanded={row.expanded}
              onClick={() => {
                onSelect(row.id);
                onToggle(row.id);
              }}
            >
              <span className="row__twisty">{row.expanded ? '▾' : '▸'}</span>
              <span className="row__lane">
                <span
                  style={row.status ? { color: profileColor(row.status.color) } : undefined}
                  className={row.status ? undefined : 'dim'}
                >
                  {row.status?.name ?? 'No status'}
                </span>
                <span className="row__count"> · {row.count}</span>
              </span>
            </div>
          );
        }
        if (row.type === 'note') {
          return (
            <div key={row.id} {...common} aria-level={1}>
              <span className="row__indent" />
              <span className="row__twisty" />
              <Glyph kind="note" icon={row.note.icon} />
              <span className="row__title">{row.note.title}</span>
            </div>
          );
        }
        const { ticket } = row;
        const total = ticket.children?.length ?? 0;
        return (
          <div
            key={`${row.id}-${index}`}
            {...common}
            aria-level={row.depth + 1}
            aria-expanded={row.hasChildren ? row.expanded : undefined}
          >
            <span className="row__indent" style={{ width: `${row.depth * 2}ch` }} />
            <span
              className="row__twisty"
              onClick={(event) => {
                if (!row.hasChildren) return;
                event.stopPropagation();
                onToggle(row.id);
              }}
            >
              {row.hasChildren ? (row.expanded ? '▾' : '▸') : ''}
            </span>
            <Glyph kind={ticket.kind ?? 'story'} icon={ticket.icon} />
            {ticket.key && <span className="row__key">{ticket.key}</span>}
            <span className="row__title">{ticket.title}</span>
            {total > 0 && (
              <span className="row__count">
                {doneCount(workspace, ticket)}/{total}
              </span>
            )}
            <StatusWord
              status={row.showStatus ? findStatus(workspace, ticket.status) : undefined}
              width={statusWidth(workspace)}
            />
          </div>
        );
      })}
    </div>
  );
}
