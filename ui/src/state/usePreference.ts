import { useCallback, useState } from 'react';

function read(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function write(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Storage can be unavailable; the preference then resets on restart.
  }
}

/** A yes/no preference of this computer, kept in localStorage. */
export function usePreference(key: string, byDefault: boolean): [boolean, (value: boolean) => void];
/** A text preference of this computer; a saved value outside `allowed` (when given) counts as none. */
export function usePreference<T extends string>(key: string, byDefault: T, allowed?: readonly T[]): [T, (value: T) => void];
export function usePreference(key: string, byDefault: boolean | string, allowed?: readonly string[]): [unknown, unknown] {
  const [value, setValue] = useState<boolean | string>(() => {
    const saved = read(key);
    if (saved === null) return byDefault;
    if (typeof byDefault === 'boolean') return saved === 'true';
    return allowed && !allowed.includes(saved) ? byDefault : saved;
  });
  const set = useCallback(
    (next: boolean | string) => {
      setValue(next);
      write(key, String(next));
    },
    [key],
  );
  return [value, set];
}
