import { X } from 'lucide-react';
import { useLayoutEffect, useRef, useState } from 'react';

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

/** Up to three marks and "+n", for rows too small for names; the names are its label and tooltip. */
export function TagMarks({ tags }: { tags: Tag[] }) {
  const hidden = tags.length - 3;
  return (
    <span className="tag-marks" role="img" aria-label={`Tags: ${names(tags)}`} title={names(tags)}>
      {tags.slice(0, 3).map((tag) => (
        <TagMark key={tag.id} color={tag.color} />
      ))}
      {hidden > 0 && <span className="tag-marks__more">+{hidden}</span>}
    </span>
  );
}

/** How many whole names fit in `width`; at least one. `null` when nothing can be measured. */
function fitting(width: number, items: number[], more: number): number | null {
  const gap = 8;
  if (width <= 0 || items.every((item) => item <= 0)) return null;
  const total = items.reduce((sum, item) => sum + item, 0) + gap * (items.length - 1);
  if (total <= width) return items.length;
  let used = 0;
  let count = 0;
  for (const item of items) {
    // With one more name shown there is still the "+n" after it, unless it is the last.
    used += (count > 0 ? gap : 0) + item;
    if (used + gap + more > width) break;
    count += 1;
  }
  return Math.max(1, count);
}

/**
 * Tags as plain mark and name pairs on one line, for the sidebar. It shows
 * as many whole names as fit and "+n" for the rest, always at least the
 * first (shortened with an ellipsis). A hidden copy with every name gives
 * the widths; it holds no text, so it adds nothing to the accessible text.
 */
export function TagLine({ tags }: { tags: Tag[] }) {
  const line = useRef<HTMLSpanElement>(null);
  const copy = useRef<HTMLSpanElement>(null);
  /** How many names show; `null` shows all (not measured, or no layout, as in tests). */
  const [shown, setShown] = useState<number | null>(null);
  const key = tags.map((tag) => tag.name).join('\n');

  useLayoutEffect(() => {
    const measure = () => {
      const probes = copy.current?.querySelectorAll<HTMLElement>('[data-measure]');
      if (!line.current || !probes) return;
      const widths = [...probes].map((probe) => probe.offsetWidth);
      const more = widths.pop() ?? 0;
      setShown(fitting(line.current.clientWidth, widths, more));
    };
    measure();
    if (typeof ResizeObserver === 'undefined') return undefined;
    // The line's own width does not depend on what it shows, so this cannot loop.
    const observer = new ResizeObserver(measure);
    if (line.current) observer.observe(line.current);
    if (copy.current) observer.observe(copy.current);
    return () => observer.disconnect();
  }, [key]);

  const count = shown === null ? tags.length : Math.min(shown, tags.length);
  const hidden = tags.length - count;
  const item = (tag: Tag, measuring: boolean) => (
    <span key={tag.id} className="tag-line__item" data-measure={measuring || undefined}>
      <TagMark color={tag.color} />
      {measuring ? <span className="tag-line__name" data-name={tag.name} /> : <span className="tag-line__name">{tag.name}</span>}
    </span>
  );

  return (
    <span className="tag-line" ref={line} title={names(tags)}>
      {tags.slice(0, count).map((tag) => item(tag, false))}
      {hidden > 0 && <span className="tag-line__more">+{hidden}</span>}
      <span className="tag-line__measure" ref={copy} aria-hidden="true">
        {tags.map((tag) => item(tag, true))}
        <span className="tag-line__more" data-measure data-text={`+${Math.max(tags.length - 1, 1)}`} />
      </span>
    </span>
  );
}
