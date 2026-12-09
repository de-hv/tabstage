import { defineConfig } from 'vite';

// Tauri expects a fixed port and its own error output in the terminal.
export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { target: 'es2022', outDir: 'dist', emptyOutDir: true },
});
