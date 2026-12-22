import { fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { App } from '../App';
import { installIpc } from './ipc';

export const TRABAJO = '00000000-0000-0000-0000-0000000000c1';
export const PERSONAL = '00000000-0000-0000-0000-0000000000c2';
export const QA = '00000000-0000-0000-0000-0000000000c3';
const id = (n: number) => `00000000-0000-0000-0000-${n.toString(16).padStart(12, '0')}`;
export const REVIEW = id(0x501);
export const IN_TEST = id(0x502);
export const DONE = id(0x503);
/** "Carrier Commissions" (CAR-5899, In TEST): a link and a sub-ticket. */
export const CARRIER = id(0x7001);
/** "Money card" (CAR-6020), sub-ticket of Carrier Commissions. */
export const MONEY = id(0x7002);
/** "Remove map" (CAR-6163, In review), with its own link. */
export const REMOVE_MAP = id(0x7003);
/** "Onboarding wiki": no status, no key, one link. */
export const ONBOARDING = id(0x7004);
export const CACHING = id(0x7005);
/** "Standup notes", which mentions CAR-6163. */
export const STANDUP = id(0x9001);

/** Renders the app against the fixture and waits for the first profile's board. */
export async function renderApp(handlers: Parameters<typeof installIpc>[0] = {}) {
  const rendered = renderRaw(handlers);
  await screen.findByRole('heading', { name: 'Trabajo' });
  return rendered;
}

/** Renders without waiting, for screens where a modal hides the board. */
export function renderRaw(handlers: Parameters<typeof installIpc>[0] = {}) {
  const calls = installIpc(handlers);
  const user = userEvent.setup();
  render(<App />);
  return { calls, user };
}

export function sidebar() {
  return screen.getByRole('navigation', { name: 'Library' });
}

/** The sidebar row (draggable container) of a profile, group, folder or tab. */
export function treeRow(name: string): HTMLElement {
  const button = within(sidebar()).getByRole('button', { name: `Options for ${name}` });
  const row = button.closest<HTMLElement>('.tree-row');
  if (!row) throw new Error(`no tree row for ${name}`);
  return row;
}

/** Opens a sidebar row's menu with its ⋯ button and returns the menu. */
export async function openRowMenu(name: string) {
  fireEvent.keyDown(within(sidebar()).getByRole('button', { name: `Options for ${name}` }), { key: 'Enter' });
  return screen.findByRole('menu');
}

/**
 * Drags with the pointer onto `target`, with the pointer `offset` px below its
 * top and `offsetX` px from its left, giving the target a `height` px box
 * (happy-dom gives every element an empty one and no hit testing).
 */
export function dragAt(source: HTMLElement, target: HTMLElement, offset: number, height = 28, offsetX = 0) {
  target.getBoundingClientRect = () => ({ top: 0, bottom: height, height, left: 0, right: 200, width: 200, x: 0, y: 0, toJSON: () => ({}) });
  const original = document.elementsFromPoint;
  document.elementsFromPoint = () => [target];
  try {
    fireEvent.pointerDown(source, { button: 0, isPrimary: true, pointerId: 1, clientX: 300, clientY: 300 });
    fireEvent.pointerMove(window, { clientX: offsetX, clientY: offset, pointerId: 1 });
    fireEvent.pointerUp(window, { clientX: offsetX, clientY: offset, pointerId: 1 });
  } finally {
    document.elementsFromPoint = original;
  }
}

/** Drags onto the middle of `target`. */
export function drag(source: HTMLElement, target: HTMLElement) {
  dragAt(source, target, 12, 24);
}

/**
 * happy-dom gives every element an empty box, so Radix's submenu "pointer
 * grace" closes the submenu as soon as the simulated pointer leaves its
 * trigger. Clicking the item directly skips that pointer path.
 */
export function clickMenuItem(name: string | RegExp) {
  fireEvent.click(screen.getByRole('menuitem', { name }));
}

/** Picks an option of a themed `Select` (its button has the combobox role). */
export async function chooseOption(combobox: HTMLElement, option: string | RegExp) {
  fireEvent.keyDown(combobox, { key: 'Enter' });
  fireEvent.click(await screen.findByRole('option', { name: option }));
}

/** Opens Settings from the sidebar footer and goes to one of its sections. */
export async function openSettingsSection(user: ReturnType<typeof userEvent.setup>, section: string) {
  await user.click(screen.getByRole('button', { name: 'Settings' }));
  const nav = await screen.findByRole('navigation', { name: 'Settings sections' });
  await user.click(within(nav).getByRole('button', { name: section }));
}
