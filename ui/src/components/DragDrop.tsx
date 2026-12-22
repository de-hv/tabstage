import {
  type PointerEvent as ReactPointerEvent,
  type ReactNode,
  type RefObject,
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
} from 'react';

import type { Command, Workspace } from '../api/types';
import { type DragItem, type DropHit, type DropTarget, type PointerAt, describeDrop, dropCommand } from '../lib/dnd';
import { findNote, findProfile, findStatus, findTicket } from '../lib/workspace';

/** How far the pointer moves before a press becomes a drag, so a click never drags. */
const ACTIVATION_DISTANCE = 4;
/** Distance from the sidebar's top or bottom edge where it starts to scroll. */
const SCROLL_EDGE = 48;
const SCROLL_SPEED = 14;
/** Where the insertion line starts, from a row's left edge, for a top-level row and for a sub-ticket. */
const LINE_INDENT = { top: 12, sub: 28 } as const;
const LANDED_MS = 400;

/**
 * A drop zone's spec: a target, or a function that picks one from what is
 * dragged and where the pointer is over the zone.
 */
export type DropSpec = DropTarget | ((item: DragItem, at: PointerAt) => DropHit | DropTarget | null) | null;

/** What the status line says while dragging. */
export interface DragSummary {
  name: string;
  to: string | null;
}

interface Zone {
  spec: RefObject<DropSpec>;
}

interface DragState {
  item: DragItem | null;
  summary: DragSummary | null;
  landed: string | null;
  press: (item: DragItem, event: ReactPointerEvent<HTMLElement>) => void;
  zones: RefObject<Map<Element, Zone>>;
}

const DragContext = createContext<DragState | null>(null);

interface ProviderProps {
  workspace: Workspace;
  apply: (command: Command) => void;
  children: ReactNode;
}

function itemLabel(workspace: Workspace, item: DragItem): string {
  switch (item.kind) {
    case 'ticket': {
      const found = findTicket(workspace, item.ticket);
      return found ? [found.ticket.key, found.ticket.title].filter(Boolean).join(' ') : '';
    }
    case 'note':
      return findNote(workspace, item.note)?.note.title ?? '';
    case 'status':
      return findStatus(workspace, item.status)?.name ?? '';
    case 'profile':
      return findProfile(workspace, item.profile)?.name ?? '';
  }
}

function asHit(found: DropHit | DropTarget | null): DropHit | null {
  if (!found) return null;
  return 'target' in found ? found : { target: found, highlight: 'group' };
}

interface Session {
  item: DragItem;
  source: HTMLElement;
  startX: number;
  startY: number;
  x: number;
  y: number;
  active: boolean;
  zone: Element | null;
  hit: DropHit | null;
  frame: number;
}

/**
 * Drag and drop with the pointer, not the browser's drag events: those
 * cannot show a ghost or a precise line. A press becomes a drag after a few
 * pixels; a ghost follows the pointer, the row stays where it is, dimmed, and
 * a line shows where it lands. Esc cancels. Only that line and the ghost
 * move while dragging, so nothing shifts.
 */
export function DragProvider({ workspace, apply, children }: ProviderProps) {
  const [item, setItem] = useState<DragItem | null>(null);
  const [summary, setSummary] = useState<DragSummary | null>(null);
  const [ghost, setGhost] = useState<{ label: string; status: string | null }>({ label: '', status: null });
  const [landed, setLanded] = useState<string | null>(null);
  const zones = useRef(new Map<Element, Zone>());
  const session = useRef<Session | null>(null);
  const line = useRef<HTMLDivElement>(null);
  const ghostBox = useRef<HTMLDivElement>(null);
  const latest = useRef({ workspace, apply });
  latest.current = { workspace, apply };

  const clearTarget = useCallback((current: Session) => {
    current.zone?.removeAttribute('data-drop');
    current.zone = null;
    current.hit = null;
    if (line.current) line.current.hidden = true;
  }, []);

  const hitTest = useCallback(
    (current: Session) => {
      const { workspace: now } = latest.current;
      let found: { zone: Element; hit: DropHit } | null = null;
      for (const element of document.elementsFromPoint(current.x, current.y)) {
        const zone = zones.current.get(element);
        const spec = zone?.spec.current;
        if (!zone || !spec) continue;
        const box = element.getBoundingClientRect();
        const at: PointerAt = { offsetX: current.x - box.left, offsetY: current.y - box.top, height: box.height };
        const hit = asHit(typeof spec === 'function' ? spec(current.item, at) : spec);
        if (hit && dropCommand(current.item, hit.target, now)) {
          found = { zone: element, hit };
          break;
        }
      }

      const sameZone = found?.zone === current.zone;
      if (!sameZone) current.zone?.removeAttribute('data-drop');
      if (!found) {
        clearTarget(current);
        setSummary((previous) => (previous === null ? previous : { name: previous.name, to: null }));
        return;
      }
      current.zone = found.zone;
      current.hit = found.hit;
      if (found.hit.highlight) found.zone.setAttribute('data-drop', found.hit.highlight);
      else found.zone.removeAttribute('data-drop');

      const marker = line.current;
      if (marker) {
        if (found.hit.edge) {
          const row = found.zone.getBoundingClientRect();
          const list = found.hit.subtree ? (found.zone.closest('li')?.getBoundingClientRect() ?? row) : row;
          const left = row.left + LINE_INDENT[found.hit.level ?? 'top'];
          marker.hidden = false;
          marker.style.transform = `translate(${left}px, ${(found.hit.edge === 'top' ? row.top : list.bottom) - 1}px)`;
          marker.style.width = `${Math.max(0, row.right - left - 8)}px`;
        } else {
          marker.hidden = true;
        }
      }

      const described = describeDrop(now, current.item, found.hit.target);
      setSummary((previous) =>
        previous?.name === described.name && previous.to === described.to ? previous : { name: described.name, to: described.to },
      );
      setGhost((previous) => (previous.status === described.status ? previous : { ...previous, status: described.status }));
    },
    [clearTarget],
  );

  const finish = useCallback(
    (drop: boolean) => {
      const current = session.current;
      if (!current) return;
      session.current = null;
      cancelAnimationFrame(current.frame);
      const hit = current.hit;
      clearTarget(current);
      current.source.removeAttribute('data-dragging');
      document.documentElement.removeAttribute('data-dnd');
      if (ghostBox.current) ghostBox.current.hidden = true;
      setItem(null);
      setSummary(null);
      if (!current.active) return;
      // The click that ends a drag on the same row would select it.
      const swallow = (event: MouseEvent) => event.stopPropagation();
      window.addEventListener('click', swallow, { capture: true, once: true });
      setTimeout(() => window.removeEventListener('click', swallow, { capture: true }), 0);
      const command = drop && hit ? dropCommand(current.item, hit.target, latest.current.workspace) : null;
      if (!command) return;
      const id = current.item.kind === 'ticket' ? current.item.ticket : current.item.kind === 'note' ? current.item.note : null;
      if (id) {
        setLanded(id);
        setTimeout(() => setLanded((now) => (now === id ? null : now)), LANDED_MS);
      }
      latest.current.apply(command);
    },
    [clearTarget],
  );

  const scrollLoop = useCallback(
    (current: Session) => {
      const container = document.querySelector<HTMLElement>('.sidebar__scroll');
      if (container && session.current === current) {
        const box = container.getBoundingClientRect();
        if (current.x >= box.left && current.x <= box.right) {
          const above = current.y - box.top;
          const below = box.bottom - current.y;
          const speed =
            above < SCROLL_EDGE
              ? -SCROLL_SPEED * (1 - Math.max(0, above) / SCROLL_EDGE)
              : below < SCROLL_EDGE
                ? SCROLL_SPEED * (1 - Math.max(0, below) / SCROLL_EDGE)
                : 0;
          if (speed !== 0) {
            const before = container.scrollTop;
            container.scrollTop += speed;
            if (container.scrollTop !== before) hitTest(current);
          }
        }
      }
      if (session.current === current) current.frame = requestAnimationFrame(() => scrollLoop(current));
    },
    [hitTest],
  );

  const press = useCallback(
    (pressed: DragItem, event: ReactPointerEvent<HTMLElement>) => {
      if (event.button !== 0 || !event.isPrimary) return;
      if ((event.target as HTMLElement).closest('button, input, textarea, select, a, [contenteditable="true"]')) return;
      const current: Session = {
        item: pressed,
        source: event.currentTarget,
        startX: event.clientX,
        startY: event.clientY,
        x: event.clientX,
        y: event.clientY,
        active: false,
        zone: null,
        hit: null,
        frame: 0,
      };
      session.current = current;

      const place = () => {
        if (ghostBox.current) ghostBox.current.style.transform = `translate(${current.x + 14}px, ${current.y + 12}px)`;
      };
      const onMove = (move: PointerEvent) => {
        current.x = move.clientX;
        current.y = move.clientY;
        if (!current.active) {
          if (Math.hypot(current.x - current.startX, current.y - current.startY) < ACTIVATION_DISTANCE) return;
          current.active = true;
          current.source.setAttribute('data-dragging', 'true');
          document.documentElement.setAttribute('data-dnd', 'true');
          setItem(current.item);
          setGhost({ label: itemLabel(latest.current.workspace, current.item), status: null });
          setSummary({ name: describeDrop(latest.current.workspace, current.item, { kind: 'pinned' }).name, to: null });
          if (ghostBox.current) ghostBox.current.hidden = false;
          current.frame = requestAnimationFrame(() => scrollLoop(current));
        }
        move.preventDefault();
        place();
        hitTest(current);
      };
      const stop = (drop: boolean) => {
        window.removeEventListener('pointermove', onMove);
        window.removeEventListener('pointerup', onUp);
        window.removeEventListener('pointercancel', onCancel);
        window.removeEventListener('keydown', onKey, true);
        window.removeEventListener('blur', onCancel);
        finish(drop);
      };
      const onUp = () => stop(true);
      const onCancel = () => stop(false);
      const onKey = (key: KeyboardEvent) => {
        if (key.key !== 'Escape' || !current.active) return;
        key.preventDefault();
        key.stopPropagation();
        stop(false);
      };
      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', onUp);
      window.addEventListener('pointercancel', onCancel);
      window.addEventListener('keydown', onKey, true);
      window.addEventListener('blur', onCancel);
    },
    [finish, hitTest, scrollLoop],
  );

  useEffect(
    () => () => {
      const current = session.current;
      if (current) cancelAnimationFrame(current.frame);
      document.documentElement.removeAttribute('data-dnd');
    },
    [],
  );

  return (
    <DragContext.Provider value={{ item, summary, landed, press, zones }}>
      {children}
      <div ref={line} className="drop-line" hidden aria-hidden="true" />
      <div ref={ghostBox} className="drag-ghost" hidden aria-hidden="true">
        <span className="drag-ghost__label">{ghost.label}</span>
        {ghost.status && <b className="drag-ghost__status">{ghost.status}</b>}
      </div>
    </DragContext.Provider>
  );
}

function useDragState(): DragState {
  const state = useContext(DragContext);
  if (!state) throw new Error('drag and drop needs a DragProvider');
  return state;
}

/** Whether something is being dragged, to show drop zones. */
export function useIsDragging(): boolean {
  return useDragState().item !== null;
}

/** What is being dragged and where it would land, for the status line; `null` when nothing is. */
export function useDragSummary(): DragSummary | null {
  return useDragState().summary;
}

/** Whether an item has just been dropped, so its row can settle into place. */
export function useLanded(id: string): boolean {
  return useDragState().landed === id;
}

/** Props that make an element draggable as `item`, by pressing and moving the pointer. */
export function useDrag(item: DragItem) {
  const { press } = useDragState();
  return {
    'data-draggable': true,
    onPointerDown: (event: ReactPointerEvent<HTMLElement>) => press(item, event),
  };
}

/**
 * Props that make an element a drop zone. It only accepts drops that would
 * change something. While the pointer is over it, the provider sets `data-drop`
 * (`nest`, `group` or `row`) on it and moves the insertion line.
 */
export function useDrop(spec: DropSpec) {
  const { zones } = useDragState();
  const latest = useRef(spec);
  latest.current = spec;
  const element = useRef<Element | null>(null);
  const ref = useCallback(
    (node: Element | null) => {
      if (element.current) zones.current.delete(element.current);
      element.current = node;
      if (node) zones.current.set(node, { spec: latest });
    },
    [zones],
  );
  return spec ? { ref } : {};
}
