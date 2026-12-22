import { useEffect } from 'react';

import { usePreference } from './usePreference';

export const THEMES = ['dark', 'light', 'system'] as const;
export type Theme = (typeof THEMES)[number];

const DARK_QUERY = '(prefers-color-scheme: dark)';

/** The theme the window follows (default dark), applied as `data-theme` on <html>. */
export function useTheme(): [Theme, (theme: Theme) => void] {
  const [theme, setTheme] = usePreference<Theme>('tabstage.theme', 'dark', THEMES);

  useEffect(() => {
    const apply = () => {
      const resolved = theme === 'system' ? (window.matchMedia?.(DARK_QUERY).matches === false ? 'light' : 'dark') : theme;
      document.documentElement.dataset.theme = resolved;
    };
    apply();
    if (theme !== 'system' || !window.matchMedia) return undefined;
    const query = window.matchMedia(DARK_QUERY);
    query.addEventListener('change', apply);
    return () => query.removeEventListener('change', apply);
  }, [theme]);

  return [theme, setTheme];
}
