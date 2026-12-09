import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/700.css';
import '@xterm/xterm/css/xterm.css';

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { FitAddon } from '@xterm/addon-fit';
import { Unicode11Addon } from '@xterm/addon-unicode11';
import { WebglAddon } from '@xterm/addon-webgl';
import { Terminal } from '@xterm/xterm';

import { mapKey } from './keys';

// Phosphor night. The TUI paints its own background; this only colors the margins.
const BG = '#0e1110';
const FG = '#d7dcd8';
const FONT = 'JetBrains Mono';

function write(data: string): void {
  void invoke('pty_write', { data });
}

export async function start(root: HTMLElement): Promise<void> {
  document.documentElement.style.background = BG;
  document.body.style.cssText = `margin:0;height:100vh;overflow:hidden;background:${BG}`;
  root.style.cssText = 'height:100vh;box-sizing:border-box;padding:4px 0 0 6px';

  // Measuring cells before the font loads would fit the grid to a fallback font.
  await Promise.all([
    document.fonts.load(`13px "${FONT}"`),
    document.fonts.load(`bold 13px "${FONT}"`),
  ]);

  const term = new Terminal({
    fontFamily: `"${FONT}", monospace`,
    fontSize: 13,
    cursorBlink: false,
    macOptionIsMeta: true,
    allowProposedApi: true,
    scrollback: 0,
    theme: { background: BG, foreground: FG, cursor: FG },
  });
  const fit = new FitAddon();
  term.loadAddon(fit);
  term.loadAddon(new Unicode11Addon());
  term.unicode.activeVersion = '11';
  term.open(root);

  try {
    const webgl = new WebglAddon();
    webgl.onContextLoss(() => webgl.dispose());
    term.loadAddon(webgl);
  } catch (error) {
    console.warn('WebGL renderer unavailable, using the default renderer', error);
  }

  term.attachCustomKeyEventHandler((event) => {
    const action = mapKey(event);
    switch (action.kind) {
      case 'send':
        event.preventDefault();
        if (event.type === 'keydown') write(action.data);
        return false;
      case 'copy':
        if (!term.hasSelection()) return false;
        event.preventDefault();
        if (event.type === 'keydown') void navigator.clipboard.writeText(term.getSelection());
        return false;
      case 'native':
        return false;
      case 'pass':
        return true;
    }
  });

  term.onData(write);
  await listen<string>('pty_output', (event) => term.write(event.payload));

  fit.fit();
  await invoke('pty_start', { cols: term.cols, rows: term.rows });

  let pending = 0;
  const refit = () => {
    cancelAnimationFrame(pending);
    pending = requestAnimationFrame(() => {
      fit.fit();
      void invoke('pty_resize', { cols: term.cols, rows: term.rows });
    });
  };
  window.addEventListener('resize', refit);
  window.addEventListener('focus', () => term.focus());
  term.focus();
}
