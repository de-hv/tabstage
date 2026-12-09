import { Bug, Globe, Lightbulb, NotebookText, SquareCheck, Ticket, Zap } from 'lucide-react';
import { DynamicIcon, type IconName, iconNames } from 'lucide-react/dynamic';

import type { Icon } from '../api/types';

/** What an item is, for its default icon: a kind of ticket, a note, or anything else (`web`). */
export type ItemKind = 'epic' | 'story' | 'task' | 'bug' | 'spike' | 'note' | 'web';

const DEFAULTS = {
  epic: Zap,
  story: Ticket,
  task: SquareCheck,
  bug: Bug,
  spike: Lightbulb,
  note: NotebookText,
  web: Globe,
} as const;

const KNOWN = new Set<string>(iconNames);

export function isIconName(name: string): name is IconName {
  return KNOWN.has(name);
}

/** An icon from the icon set by name, loaded on demand. */
export function SymbolIcon({ name, fallback }: { name: string; fallback?: ItemKind }) {
  const Default = DEFAULTS[fallback ?? 'web'];
  if (!isIconName(name)) return <Default className="icon" aria-hidden="true" />;
  return (
    <DynamicIcon
      name={name}
      className="icon"
      aria-hidden="true"
      fallback={() => <Default className="icon" aria-hidden="true" />}
    />
  );
}

/** The custom icon of a ticket or note, or the default of its kind. */
export function ItemIcon({ icon, kind }: { icon?: Icon | undefined; kind: ItemKind }) {
  switch (icon?.kind) {
    case 'emoji':
      return (
        <span className="item-icon item-icon--emoji" aria-hidden="true">
          {icon.value}
        </span>
      );
    case 'text':
      return (
        <span className="item-icon item-icon--text" aria-hidden="true">
          {icon.value}
        </span>
      );
    case 'symbol':
      return <SymbolIcon name={icon.value} fallback={kind} />;
    default: {
      const Default = DEFAULTS[kind];
      return <Default className="icon" aria-hidden="true" />;
    }
  }
}
