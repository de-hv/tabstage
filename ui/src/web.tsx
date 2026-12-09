import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/500.css';
import './styles/theme.css';
import './styles/app.css';

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { App } from './App';
import { suppressNativeContextMenu } from './lib/nativeMenu';

export function start(root: HTMLElement): void {
  suppressNativeContextMenu();
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
