import { Pin, PinOff } from 'lucide-react';

import type { Command, Tag, Uuid, Workspace } from '../api/types';
import { type DragItem, pinnedRowHit, targetHit } from '../lib/dnd';
import { pressable } from '../lib/pressable';
import { type PinnedItem, pinnedItems, tagsOf } from '../lib/workspace';
import type { Selection } from '../state/selection';
import { useDrag, useDrop, useIsDragging, useLanded } from './DragDrop';
import { ItemIcon } from './ItemIcon';
import { Monogram } from './ProfileDot';
import { Tip } from './Tooltip';

interface Props {
  workspace: Workspace;
  /** Pinned items of other profiles show whose they are. */
  activeProfile: Uuid | undefined;
  selection: Selection | null;
  expanded: boolean;
  onToggle: () => void;
  onSelect: (selection: Selection) => void;
  apply: (command: Command) => void;
}

/**
 * The "Pinned" section at the top of the sidebar: what is used every day. A
 * pinned link opens with a click; a ticket or note is shown. Drop an item
 * here to pin it; drag pinned ones to reorder them.
 */
export function PinnedSection({ workspace, activeProfile, selection, expanded, onToggle, onSelect, apply }: Props) {
  const items = pinnedItems(workspace);
  const showDropZone = useIsDragging();
  const dropOnSection = useDrop((item) => targetHit(workspace, item, { kind: 'pinned' }));
  // With nothing pinned, only a floating zone shows while dragging: a header would push the rows down.
  if (items.length === 0) {
    return showDropZone ? (
      <div className="pinned__zone">
        <p className="pinned__drop" aria-hidden="true" {...dropOnSection}>
          Drop here to pin
        </p>
      </div>
    ) : null;
  }

  return (
    <section className="pinned" role="group" aria-label="Pinned">
      <div
        className="lane__head"
        role="treeitem"
        aria-level={1}
        aria-selected={false}
        aria-expanded={expanded}
        aria-label="Pinned"
        data-header="pinned"
        {...dropOnSection}
      >
        <button type="button" className="lane__toggle" aria-expanded={expanded} onClick={onToggle}>
          <span className="lane__caret" aria-hidden="true">
            {expanded ? '▾' : '▸'}
          </span>
          <Pin className="icon" aria-hidden="true" />
          <span className="lane__name">Pinned</span>
        </button>
        <span className="lane__line" aria-hidden="true" />
        <span className="lane__count">{items.length}</span>
      </div>
      {expanded && (
        <ul className="tree-list" role="group">
          {items.map((pinned) => (
            <PinnedRow
              key={`${pinned.kind}-${pinned.item.id}`}
              pinned={pinned}
              workspace={workspace}
              tags={pinned.kind === 'ticket' ? tagsOf(workspace, pinned.item) : []}
              isOtherProfile={activeProfile !== undefined && pinned.profile.id !== activeProfile}
              current={selection?.kind === pinned.kind && selection.id === pinned.item.id}
              onActivate={() => onSelect({ kind: pinned.kind, id: pinned.item.id })}
              onUnpin={() => apply({ type: 'unpin', target: pinned.target })}
            />
          ))}
        </ul>
      )}
    </section>
  );
}

interface RowProps {
  workspace: Workspace;
  pinned: PinnedItem;
  tags: Tag[];
  isOtherProfile: boolean;
  current: boolean;
  onActivate: () => void;
  onUnpin: () => void;
}

function PinnedRow({ workspace, pinned, tags, isOtherProfile, current, onActivate, onUnpin }: RowProps) {
  const name = pinned.item.title;
  const key = pinned.kind === 'ticket' ? pinned.item.key : 'note';
  const dragItem: DragItem = pinned.kind === 'ticket' ? { kind: 'ticket', ticket: pinned.item.id } : { kind: 'note', note: pinned.item.id };
  const drag = useDrag(dragItem);
  const drop = useDrop((item, at) => pinnedRowHit(workspace, item, pinned.target, at));
  const landed = useLanded(pinned.item.id);

  return (
    <li role="none">
      <div
        className="tree-row pinned__row"
        role="treeitem"
        aria-level={2}
        aria-selected={current}
        data-pinned="true"
        data-select-kind={pinned.kind}
        data-select-id={pinned.item.id}
        data-landed={landed || undefined}
        data-kind={pinned.kind}
        data-sub={false}
        data-ticket-kind={pinned.kind === 'ticket' ? (pinned.item.kind ?? 'ticket') : undefined}
        data-current-pinned={current || undefined}
        {...drag}
        {...drop}
      >
        <span className="tree-row__caret" aria-hidden="true" />
        <span className="tree-row__icon" aria-hidden="true">
          <ItemIcon icon={pinned.item.icon} kind={pinned.kind === 'ticket' ? (pinned.item.kind ?? 'ticket') : 'note'} />
        </span>
        <div
          {...pressable(onActivate)}
          className="tree-row__name"
          title={`Show ${name}`}
          aria-current={current ? 'page' : undefined}
          aria-label={pinned.kind === 'ticket' && pinned.item.key ? `${pinned.item.key} ${name}` : name}
          aria-description={tags.length > 0 ? `Tags: ${tags.map((tag) => tag.name).join(', ')}` : undefined}
          onClick={onActivate}
        >
          {key && <span className="tree-row__key">{key}</span>}
          <span className="tree-row__text">{name}</span>
        </div>
        {isOtherProfile && (
          <span className="pinned__profile" title={pinned.profile.name}>
            <Monogram profile={pinned.profile} size="small" />
          </span>
        )}
        <Tip label="Unpin">
          <button type="button" className="icon-button tree-row__more pinned__unpin" aria-label={`Unpin ${name}`} onClick={onUnpin}>
            <PinOff className="icon" aria-hidden="true" />
          </button>
        </Tip>
      </div>
    </li>
  );
}
