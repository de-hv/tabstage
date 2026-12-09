import { useEffect } from 'react';

import { useChoicePreference } from './usePreference';

export const THEMES = ['phosphor', 'tokyo', 'paper'] as const;
export type Theme = (typeof THEMES)[number];

export const THEME_LABELS: Record<Theme, string> = {
  phosphor: 'Phosphor night',
  tokyo: 'Tokyo ink',
  paper: 'Paper terminal',
};

/** The theme of this computer, applied to the page as `data-theme`. */
export function useTheme(): [Theme, (theme: Theme) => void] {
  const [theme, setTheme] = useChoicePreference<Theme>('tabstage.theme', THEMES, 'phosphor');
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);
  return [theme, setTheme];
}
