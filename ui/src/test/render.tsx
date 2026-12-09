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
/** "Carrier Commissions" (CAR-5899, epic, In TEST, 🧪): a link and a sub-ticket. */
export const CARRIER = id(0x7001);
/** "Money card" (CAR-6020), sub-ticket of Carrier Commissions. */
export const MONEY = id(0x7002);
/** "Remove map" (CAR-6163, story, In review), with its own link. */
export const REMOVE_MAP = id(0x7003);
/** "Onboarding wiki": no status, no key, no link. */
export const ONBOARDING = id(0x7004);
export const CACHING = id(0x7005);
/** "Standup notes", which mentions CAR-6163. */
export const STANDUP = id(0x9001);

/**
 * Renders the app against the fixture and selects "Carrier Commissions", the way
 * most scenarios start. The tree opens on the first ticket, "Remove map".
 */
export async function renderApp(handlers: Parameters<typeof installIpc>[0] = {}) {
  const rendered = await renderFresh(handlers);
  await rendered.user.click(row(/Carrier Commissions/));
  return rendered;
}

/** Renders the app against the fixture, untouched, and waits for the first profile's tab. */
export async function renderFresh(handlers: Parameters<typeof installIpc>[0] = {}) {
  const rendered = renderRaw(handlers);
  await screen.findByRole('tab', { name: 'Trabajo' });
  return rendered;
}

/** Renders without waiting, for screens where a modal hides the window. */
export function renderRaw(handlers: Parameters<typeof installIpc>[0] = {}) {
  const calls = installIpc(handlers);
  const user = userEvent.setup();
  render(<App />);
  return { calls, user };
}

export function tree() {
  return screen.getByRole('tree', { name: 'Tickets' });
}

/** A row of the tree pane, found by part of its text. */
export function row(text: string | RegExp): HTMLElement {
  return within(tree()).getByRole('treeitem', { name: text });
}

export function selectedRow(): HTMLElement | undefined {
  return within(tree())
    .queryAllByRole('treeitem')
    .find((item) => item.getAttribute('aria-selected') === 'true');
}

export function footer() {
  return document.querySelector<HTMLElement>('.footer')!;
}

/** Sets the window width in pixels, as a resize does. */
export function resizeTo(width: number) {
  window.innerWidth = width;
  fireEvent(window, new Event('resize'));
}

/** Picks an option of a themed `Select` (its button has the combobox role). */
export async function chooseOption(combobox: HTMLElement, option: string | RegExp) {
  fireEvent.keyDown(combobox, { key: 'Enter' });
  fireEvent.click(await screen.findByRole('option', { name: option }));
}
