import { Bug, Lightbulb, type LucideIcon, SquareCheck, Ticket, Zap } from 'lucide-react';

import type { TicketKind } from '../api/types';

/** A kind of ticket with its label and default icon. */
export interface KindInfo {
  kind: TicketKind;
  label: string;
  icon: LucideIcon;
}

/** Every kind, in the order menus show them. */
export const TICKET_KINDS: readonly KindInfo[] = [
  { kind: 'epic', label: 'Epic', icon: Zap },
  { kind: 'story', label: 'Story', icon: Ticket },
  { kind: 'task', label: 'Task', icon: SquareCheck },
  { kind: 'bug', label: 'Bug', icon: Bug },
  { kind: 'spike', label: 'Spike', icon: Lightbulb },
];

export function kindInfo(kind: TicketKind | undefined): KindInfo {
  return TICKET_KINDS.find((info) => info.kind === (kind ?? 'story')) ?? TICKET_KINDS[0]!;
}

/** The kinds that can go directly under a ticket of `kind`; mirrors the Rust rule. */
export function allowedChildren(kind: TicketKind | undefined): readonly TicketKind[] {
  switch (kind ?? 'story') {
    case 'epic':
      return ['story', 'task', 'bug', 'spike'];
    case 'story':
      return ['task', 'bug', 'spike'];
    default:
      return [];
  }
}

/** The kind a sub-ticket gets when none is chosen: the first one the parent can hold. */
export function defaultChildKind(kind: TicketKind | undefined): TicketKind | null {
  return allowedChildren(kind)[0] ?? null;
}

/** Terminal glyph and color token of a kind, for the tree and the detail. */
export const KIND_GLYPH: Record<TicketKind, { glyph: string; color: string }> = {
  epic: { glyph: '◆', color: 'var(--acc)' },
  story: { glyph: '■', color: 'var(--main)' },
  task: { glyph: '□', color: 'var(--dim)' },
  bug: { glyph: '✗', color: 'var(--st-test)' },
  spike: { glyph: '◇', color: 'var(--st-review)' },
};
