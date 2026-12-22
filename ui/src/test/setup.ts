import { clearMocks } from '@tauri-apps/api/mocks';
import { cleanup } from '@testing-library/react';
import { afterEach, beforeAll } from 'vitest';

// The tests press ⌘ keys.
beforeAll(() => {
  Object.defineProperty(navigator, 'platform', { value: 'MacIntel', configurable: true });
});

afterEach(async () => {
  cleanup();
  // Unmounting stops event listeners asynchronously (`unlisten` is a
  // promise). Let that finish while the mocked event system still exists.
  await new Promise((resolve) => setTimeout(resolve, 0));
  clearMocks();
  localStorage.clear();
});
