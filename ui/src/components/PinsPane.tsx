import { useEffect, useRef } from 'react';

import type { PinnedItem } from '../lib/workspace';
import { Glyph, StatusWord } from './ItemRow';

interface Props {
  items: PinnedItem[];
  /** Cells of the status column. */
  statusColumn: number;
  selected: number;
  focused: boolean;
  onSelect: (index: number) => void;
  onOpen: (index: number) => void;
}

/** Pinned tickets and notes, compact. Enter or a click jumps to the item in its profile. */
export function PinsPane({ items, statusColumn, selected, focused, onSelect, onOpen }: Props) {
  const current = useRef<HTMLDivElement>(null);
  useEffect(() => {
    current.current?.scrollIntoView?.({ block: 'nearest' });
  }, [selected]);

  if (items.length === 0) return <p className="pane__empty">No pinned items · p pins one</p>;

  return (
    <div className="tree" role="listbox" aria-label="Pinned">
      {items.map((pinned, index) => {
        const isSelected = focused && index === selected;
        return (
          <div
            key={pinned.kind === 'ticket' ? pinned.item.id : pinned.item.id}
            ref={index === selected ? current : undefined}
            role="option"
            aria-selected={isSelected}
            data-selected={index === selected}
            data-focused={focused}
            className="row"
            onClick={() => onSelect(index)}
            onDoubleClick={() => onOpen(index)}
          >
            {pinned.kind === 'ticket' ? (
              <>
                <Glyph kind={pinned.item.kind ?? 'story'} icon={pinned.item.icon} />
                {pinned.item.key && <span className="row__key">{pinned.item.key}</span>}
                <span className="row__title">{pinned.item.title}</span>
                <StatusWord status={pinned.status} width={statusColumn} />
              </>
            ) : (
              <>
                <Glyph kind="note" icon={pinned.item.icon} />
                <span className="row__title">{pinned.item.title}</span>
              </>
            )}
          </div>
        );
      })}
    </div>
  );
}
