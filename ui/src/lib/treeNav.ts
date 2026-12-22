/** Moving through the sidebar tree by its rows in the page, since only the rows that are shown exist. */

const ROW = '[role="tree"] [role="treeitem"]';

export interface RowItem {
  kind: 'ticket' | 'note';
  id: string;
}

export function treeRows(): HTMLElement[] {
  return [...document.querySelectorAll<HTMLElement>(ROW)];
}

/** The row with the focus, else the row of what is shown (not its pinned copy), else the first. */
export function cursorRow(): HTMLElement | null {
  const focused = document.activeElement?.closest<HTMLElement>(ROW);
  if (focused) return focused;
  const rows = treeRows();
  return rows.find((row) => row.dataset.current !== undefined && row.dataset.pinned === undefined) ?? rows[0] ?? null;
}

/** What a row stands for: a ticket or note, or `null` for a group header. */
export function rowItem(row: HTMLElement): RowItem | null {
  const { selectKind, selectId } = row.dataset;
  return (selectKind === 'ticket' || selectKind === 'note') && selectId ? { kind: selectKind, id: selectId } : null;
}

export function focusRow(row: HTMLElement) {
  const target = row.querySelector<HTMLElement>('.tree-row__name, .lane__toggle');
  (target ?? row).focus();
  row.scrollIntoView?.({ block: 'nearest' });
}

function level(row: HTMLElement): number {
  return Number(row.getAttribute('aria-level'));
}

/** The row `step` places from the cursor, clamped at the ends. */
export function stepRow(step: 1 | -1): HTMLElement | null {
  const rows = treeRows();
  const at = rows.indexOf(cursorRow() as HTMLElement);
  if (rows.length === 0) return null;
  return rows[Math.min(rows.length - 1, Math.max(0, at + step))] ?? null;
}

function toggle(row: HTMLElement) {
  row.querySelector<HTMLElement>('.lane__toggle, .tree-row__caret')?.click();
}

/**
 * Collapses or expands the cursor's row. On a sub-ticket it collapses the
 * parent, so the same key folds a thread from anywhere inside it; returns the
 * parent then, as the cursor moves to it.
 */
export function toggleCollapse(): HTMLElement | null {
  const row = cursorRow();
  if (!row) return null;
  if (row.hasAttribute('aria-expanded')) {
    toggle(row);
    return null;
  }
  const rows = treeRows();
  for (let index = rows.indexOf(row) - 1; index >= 0; index -= 1) {
    const candidate = rows[index]!;
    if (level(candidate) < level(row)) {
      if (candidate.getAttribute('aria-expanded') !== 'true') return null;
      toggle(candidate);
      return candidate;
    }
  }
  return null;
}

/** The header of the status group `step` places from the one the cursor is in. */
export function stepGroup(step: 1 | -1): HTMLElement | null {
  const rows = treeRows();
  const headers = rows.filter((row) => row.dataset.header === 'lane');
  const cursor = rows.indexOf(cursorRow() as HTMLElement);
  if (headers.length === 0) return null;
  if (step === 1) return headers.find((header) => rows.indexOf(header) > cursor) ?? headers.at(-1)!;
  return [...headers].reverse().find((header) => rows.indexOf(header) < cursor) ?? headers[0]!;
}

/** Whether the focus is on the name of the row of what is shown, where Tab nests instead of moving on. */
export function focusIsOnShownRow(id: string): boolean {
  const row = document.activeElement?.closest<HTMLElement>(ROW);
  return !!row && row.dataset.selectId === id && document.activeElement?.classList.contains('tree-row__name') === true;
}

/** Puts the focus on the row of an item (not its pinned copy), and scrolls it into view. */
export function focusItem(id: string): boolean {
  const row = itemRow(id);
  if (!row) return false;
  focusRow(row);
  return true;
}

export function scrollItemIntoView(id: string) {
  itemRow(id)?.scrollIntoView?.({ block: 'nearest' });
}

/** The ticket rows shown in the status group a row is in, top to bottom; none for a row outside the groups. */
export function laneTicketIds(row: HTMLElement | null): string[] {
  const rows = row?.closest('li[data-lane-id]')?.querySelectorAll<HTMLElement>('[role="treeitem"][data-select-kind="ticket"]');
  return [...(rows ?? [])].map((candidate) => candidate.dataset.selectId!);
}

export function itemRow(id: string): HTMLElement | null {
  return document.querySelector<HTMLElement>(`${ROW}[data-select-id="${id}"]:not([data-pinned])`);
}

/** Moves the focus to the open detail. */
export function focusDetail(): boolean {
  const detail = document.querySelector<HTMLElement>('main.detail, main');
  if (!detail) return false;
  if (!detail.hasAttribute('tabindex')) detail.setAttribute('tabindex', '-1');
  detail.focus();
  return true;
}
