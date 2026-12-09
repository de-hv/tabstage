import { useCallback, useState } from 'react';

/** A yes/no preference of this computer, kept in localStorage. */
export function usePreference(
  key: string,
  byDefault: boolean,
): [boolean, (value: boolean) => void] {
  const [value, setValue] = useChoicePreference(
    key,
    ['true', 'false'] as const,
    byDefault ? 'true' : 'false',
  );
  const set = useCallback((next: boolean) => setValue(next ? 'true' : 'false'), [setValue]);
  return [value === 'true', set];
}

/** One of a fixed set of values, kept in localStorage; anything else saved is ignored. */
export function useChoicePreference<T extends string>(
  key: string,
  options: readonly T[],
  byDefault: T,
): [T, (value: T) => void] {
  const [value, setValue] = useState<T>(() => {
    try {
      const saved = localStorage.getItem(key);
      return options.find((option) => option === saved) ?? byDefault;
    } catch {
      return byDefault;
    }
  });
  const set = useCallback(
    (next: T) => {
      setValue(next);
      try {
        localStorage.setItem(key, next);
      } catch {
        // Storage can be unavailable; the preference then resets on restart.
      }
    },
    [key],
  );
  return [value, set];
}
