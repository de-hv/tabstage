import { X } from 'lucide-react';

import type { Color, Tag } from '../api/types';
import { profileColor } from '../lib/profileColors';

const names = (tags: Tag[]) => tags.map((tag) => tag.name).join(', ');

/** A tag's label shape in its color. Decorative: the name always comes with it. */
export function TagMark({ color }: { color: Color }) {
  return <span className="tag-mark" style={{ background: profileColor(color) }} aria-hidden="true" />;
}

interface ChipProps {
  tag: Tag;
  /** Shows a remove button. */
  onRemove?: () => void;
}

/** A tag as a small outlined chip: its mark and name, and optionally a remove button. */
export function TagChip({ tag, onRemove }: ChipProps) {
  return (
    <span className="tag-chip" title={tag.name}>
      <TagMark color={tag.color} />
      <span className="tag-chip__name">{tag.name}</span>
      {onRemove && (
        <button type="button" className="tag-chip__remove" aria-label={`Remove tag ${tag.name}`} onClick={onRemove}>
          <X className="icon" aria-hidden="true" />
        </button>
      )}
    </span>
  );
}

/** The first `limit` tags as chips, then "+n" with the other names in its tooltip. */
export function TagChips({ tags, limit = 2 }: { tags: Tag[]; limit?: number }) {
  const hidden = tags.slice(limit);
  return (
    <span className="tag-chips" title={names(tags)}>
      {tags.slice(0, limit).map((tag) => (
        <TagChip key={tag.id} tag={tag} />
      ))}
      {hidden.length > 0 && (
        <span className="tag-chip tag-chip--more">
          <span aria-hidden="true">+{hidden.length}</span>
          <span className="visually-hidden">
            {hidden.length === 1 ? 'and 1 more tag' : `and ${hidden.length} more tags`}: {names(hidden)}
          </span>
        </span>
      )}
    </span>
  );
}
