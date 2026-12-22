/** A color as hue (0 to 360), saturation and value (0 to 100). */
export interface Hsv {
  h: number;
  s: number;
  v: number;
}

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

export const clampHsv = ({ h, s, v }: Hsv): Hsv => ({ h: clamp(h, 0, 360), s: clamp(s, 0, 100), v: clamp(v, 0, 100) });

/** `#rrggbb` to hue, saturation and value; `null` for anything else. */
export function hexToHsv(hex: string): Hsv | null {
  const match = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  if (!match) return null;
  const [r, g, b] = [match[1]!, match[2]!, match[3]!].map((part) => parseInt(part, 16) / 255) as [number, number, number];
  const max = Math.max(r, g, b);
  const delta = max - Math.min(r, g, b);
  let h = 0;
  if (delta !== 0) {
    if (max === r) h = ((g - b) / delta) % 6;
    else if (max === g) h = (b - r) / delta + 2;
    else h = (r - g) / delta + 4;
  }
  return { h: Math.round(((h * 60 + 360) % 360) * 10) / 10, s: Math.round((max === 0 ? 0 : delta / max) * 1000) / 10, v: Math.round(max * 1000) / 10 };
}

/** Hue, saturation and value to `#rrggbb`. */
export function hsvToHex({ h, s, v }: Hsv): string {
  const saturation = s / 100;
  const value = v / 100;
  const channel = (n: number) => {
    const k = (n + h / 60) % 6;
    return value - value * saturation * Math.max(0, Math.min(k, 4 - k, 1));
  };
  return `#${[5, 3, 1].map((n) => Math.round(channel(n) * 255).toString(16).padStart(2, '0')).join('')}`;
}
