import { type ReactNode, useState } from 'react';

import type { Color, TicketKind } from '../api/types';
import type { DragItem } from '../lib/dnd';
import type { RowControls } from '../lib/menus';
import { type ClickModifier, clickModifier } from '../lib/multiSelect';
import { pressable } from '../lib/pressable';
import { ActionMenu, type MenuEntry } from './ActionMenu';
import { useRowRequests } from '../state/useRowRequests';
import { type DropSpec, useDrag, useDrop, useLanded } from './DragDrop';
import { InlineInput } from './InlineInput';
import { StatusDot } from './StatusPill';

export interface TreeRowProps {
  kind: 'ticket' | 'note';
  /** Id of the ticket or note. */
  itemId: string;
  /** Depth in the tree for assistive technology: 2 for a ticket or note, 3 for a sub-ticket. */
  level: number;
  /** For a ticket: its kind, which colors its default icon. */
  ticketKind?: TicketKind;
  name: string;
  /** A ticket id shown in a fixed column before the name; notes say "note". */
  ticketKey?: string;
  /** A sub-ticket hangs from a thread line and has a dot for its own status. */
  subTicket: boolean;
  /** The status color of a sub-ticket's dot; `undefined` is "No status". */
  statusColor?: Color;
  title?: string;
  /** Spoken after the name, such as the ticket's tags. */
  description?: string;
  /** Done and total sub-tickets, shown on the right. */
  progress?: { done: number; total: number };
  /** Leaf rows have no caret. */
  expanded?: boolean;
  onToggle?: () => void;
  /** Collapses the parent of a sub-ticket: what its thread line does. */
  onCollapseParent?: () => void;
  parentName?: string;
  current: boolean;
  /** One of several selected rows. */
  marked: boolean;
  onActivate: () => void;
  /** A Shift or ⌘/Ctrl click; rows without it take such a click as a plain one. */
  onModifiedClick?: (modifier: ClickModifier) => void;
  /** Double-click. */
  onOpen?: () => void;
  drag: DragItem;
  drop: DropSpec;
  onRename: (name: string) => Promise<boolean>;
  leading: (open: boolean, setOpen: (open: boolean) => void) => ReactNode;
  menu: (row: RowControls) => MenuEntry[];
}

/**
 * A sidebar row: caret, icon, key, name (a drag starts from it), progress
 * and a menu that only the ⋯ button opens. A sub-ticket sits under a thread
 * line that collapses its parent.
 */
export function TreeRow(props: TreeRowProps) {
  const { kind, name, expanded, onToggle, current, onActivate, onRename, menu, subTicket } = props;
  const [menuOpen, setMenuOpen] = useState(false);
  const [leadingOpen, setLeadingOpen] = useState(false);
  const [renaming, setRenaming] = useState(false);
  const drag = useDrag(props.drag);
  const drop = useDrop(props.drop);
  const landed = useLanded(props.itemId);
  useRowRequests(props.itemId, 'sidebar', { rename: () => setRenaming(true), icon: () => setLeadingOpen(true) });
  const controls: RowControls = { rename: () => setRenaming(true), openLeading: () => setLeadingOpen(true) };
  const key = props.ticketKey;

  return (
    <div
      className="tree-row"
      role="treeitem"
      aria-level={props.level}
      aria-selected={current || props.marked}
      aria-expanded={expanded}
      data-select-kind={kind}
      data-select-id={props.itemId}
      data-landed={landed || undefined}
      data-kind={kind}
      data-ticket-kind={props.ticketKind}
      data-sub={subTicket}
      data-current={current || undefined}
      data-marked={props.marked || undefined}
      {...(renaming ? {} : drag)}
      {...drop}
    >
      {subTicket && props.onCollapseParent && (
        <button
          type="button"
          className="thread-line"
          aria-label={`Collapse sub-tickets of ${props.parentName}`}
          title="Collapse sub-tickets"
          onClick={props.onCollapseParent}
        />
      )}
      {subTicket ? (
        <StatusDot color={props.statusColor} />
      ) : expanded === undefined ? (
        <span className="tree-row__caret" aria-hidden="true" />
      ) : (
        <button
          type="button"
          className="tree-row__caret"
          aria-expanded={expanded}
          aria-label={`${expanded ? 'Collapse' : 'Expand'} ${name}`}
          onClick={onToggle}
        >
          {expanded ? '▾' : '▸'}
        </button>
      )}
      {props.leading(leadingOpen, setLeadingOpen)}
      {renaming ? (
        <div className="tree-row__rename">
          <InlineInput
            label="New name"
            initial={name}
            onCancel={() => setRenaming(false)}
            onSubmit={async (next) => {
              const saved = await onRename(next);
              if (saved) setRenaming(false);
              return saved;
            }}
          />
        </div>
      ) : (
        <div
          {...pressable(onActivate)}
          className="tree-row__name"
          title={props.title ?? name}
          aria-current={current ? 'page' : undefined}
          aria-label={props.ticketKey ? `${props.ticketKey} ${name}` : name}
          aria-description={props.description}
          onClick={(event) => {
            const modifier = clickModifier(event);
            if (modifier && props.onModifiedClick) props.onModifiedClick(modifier);
            else onActivate();
          }}
          onDoubleClick={(event) => {
            if (!clickModifier(event)) props.onOpen?.();
          }}
        >
          {key !== undefined && <span className="tree-row__key">{key}</span>}
          <span className="tree-row__text">{name}</span>
        </div>
      )}
      {props.progress && props.progress.total > 0 && (
        <span className="tree-row__count" title={`${props.progress.done} of ${props.progress.total} sub-tickets done`}>
          {props.progress.done}/{props.progress.total}
        </span>
      )}
      <ActionMenu label={`Options for ${name}`} entries={menu(controls)} open={menuOpen} onOpenChange={setMenuOpen} className="tree-row__more" />
    </div>
  );
}
