import { invoke } from '@tauri-apps/api/core';

// The window hosts the TUI in a terminal; TABSTAGE_WEB_UI=1 keeps the React UI
// reachable until it is retired.
const root = document.getElementById('root');
if (!root) throw new Error('missing #root element in index.html');

const mode = await invoke<'web' | 'terminal'>('ui_mode');
if (mode === 'web') {
  (await import('./web')).start(root);
} else {
  (await import('./terminal/main')).start(root);
}
