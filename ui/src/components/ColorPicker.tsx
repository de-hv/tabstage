import { type KeyboardEvent, type PointerEvent, useRef, useState } from 'react';

import { type Hsv, clampHsv, hexToHsv, hsvToHex } from '../lib/color';
import { parseHexColor } from '../lib/profileColors';

const STEP = 1;
const BIG_STEP = 10;

interface Props {
  /** The color it starts at, `#rrggbb`. */
  initial: string;
  /** The user chose this `#rrggbb` color. */
  onApply: (color: string) => void;
}

/**
 * A saturation and brightness square, a hue slider and a hex field, inside the
 * popover that holds it. The square and the slider work with the pointer and
 * with the arrow keys (Shift for larger steps).
 */
export function ColorPicker({ initial, onApply }: Props) {
  const [hsv, setHsv] = useState<Hsv>(() => hexToHsv(initial) ?? { h: 0, s: 0, v: 50 });
  const [draft, setDraft] = useState(() => hsvToHex(hexToHsv(initial) ?? { h: 0, s: 0, v: 50 }));
  const typed = parseHexColor(draft);
  const invalid = typed === null;
  const color = typed ?? hsvToHex(hsv);

  const change = (next: Hsv) => {
    const clamped = clampHsv(next);
    setHsv(clamped);
    setDraft(hsvToHex(clamped));
  };

  const apply = () => {
    if (!invalid) onApply(color);
  };

  return (
    <div className="color-picker">
      <Area hsv={hsv} onChange={change} />
      <Hue hsv={hsv} onChange={change} />
      <div className="color-picker__row">
        <span className="color-picker__preview" style={{ background: color }} aria-hidden="true" />
        <input
          className="swatches__hex"
          aria-label="Custom color as hex"
          aria-invalid={invalid}
          value={draft}
          maxLength={7}
          spellCheck={false}
          autoComplete="off"
          onChange={(event) => {
            setDraft(event.target.value);
            const parsed = parseHexColor(event.target.value);
            const next = parsed ? hexToHsv(parsed) : null;
            // A gray has no hue of its own, so the hue stays where the slider was.
            if (next) setHsv({ ...next, h: next.s === 0 || next.v === 0 ? hsv.h : next.h });
          }}
          onKeyDown={(event) => {
            if (event.key === 'Enter') {
              event.preventDefault();
              apply();
            }
          }}
        />
        <button type="button" className="button button--accent" disabled={invalid} onClick={apply}>
          apply
        </button>
      </div>
    </div>
  );
}

/** Position of a pointer in a box, as 0 to 1 on each axis. */
function fraction(event: PointerEvent<HTMLElement>) {
  const box = event.currentTarget.getBoundingClientRect();
  return {
    x: box.width ? Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) : 0,
    y: box.height ? Math.min(1, Math.max(0, (event.clientY - box.top) / box.height)) : 0,
  };
}

function useDragging(onPoint: (event: PointerEvent<HTMLElement>) => void) {
  const dragging = useRef(false);
  return {
    onPointerDown: (event: PointerEvent<HTMLElement>) => {
      dragging.current = true;
      event.currentTarget.setPointerCapture?.(event.pointerId);
      event.currentTarget.focus();
      onPoint(event);
    },
    onPointerMove: (event: PointerEvent<HTMLElement>) => {
      if (dragging.current) onPoint(event);
    },
    onPointerUp: () => {
      dragging.current = false;
    },
  };
}

function Area({ hsv, onChange }: { hsv: Hsv; onChange: (hsv: Hsv) => void }) {
  const pointer = useDragging((event) => {
    const { x, y } = fraction(event);
    onChange({ ...hsv, s: x * 100, v: (1 - y) * 100 });
  });
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const step = event.shiftKey ? BIG_STEP : STEP;
    const delta: Partial<Hsv> | null =
      event.key === 'ArrowRight'
        ? { s: hsv.s + step }
        : event.key === 'ArrowLeft'
          ? { s: hsv.s - step }
          : event.key === 'ArrowUp'
            ? { v: hsv.v + step }
            : event.key === 'ArrowDown'
              ? { v: hsv.v - step }
              : null;
    if (!delta) return;
    event.preventDefault();
    onChange({ ...hsv, ...delta });
  };
  return (
    <div
      className="color-picker__area"
      role="slider"
      tabIndex={0}
      aria-label="Saturation and brightness"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(hsv.s)}
      aria-valuetext={`saturation ${Math.round(hsv.s)}%, brightness ${Math.round(hsv.v)}%`}
      style={{ background: `linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, hsl(${hsv.h} 100% 50%))` }}
      onKeyDown={onKeyDown}
      {...pointer}
    >
      <span className="color-picker__thumb" style={{ left: `${hsv.s}%`, top: `${100 - hsv.v}%`, background: hsvToHex(hsv) }} />
    </div>
  );
}

function Hue({ hsv, onChange }: { hsv: Hsv; onChange: (hsv: Hsv) => void }) {
  const pointer = useDragging((event) => onChange({ ...hsv, h: fraction(event).x * 360 }));
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const step = event.shiftKey ? BIG_STEP : STEP;
    const delta =
      event.key === 'ArrowRight' || event.key === 'ArrowUp' ? step : event.key === 'ArrowLeft' || event.key === 'ArrowDown' ? -step : 0;
    if (!delta) return;
    event.preventDefault();
    onChange({ ...hsv, h: hsv.h + delta });
  };
  return (
    <div
      className="color-picker__hue"
      role="slider"
      tabIndex={0}
      aria-label="Hue"
      aria-valuemin={0}
      aria-valuemax={360}
      aria-valuenow={Math.round(hsv.h)}
      onKeyDown={onKeyDown}
      {...pointer}
    >
      <span className="color-picker__thumb" style={{ left: `${(hsv.h / 360) * 100}%`, top: '50%', background: `hsl(${hsv.h} 100% 50%)` }} />
    </div>
  );
}
