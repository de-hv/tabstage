/**
 * A URL split for display: `host`, then `head` (cut in the middle when the
 * space runs out) and `tail`, the end that tells URLs apart (a ticket id, the
 * last query parameter), which stays visible.
 */
export interface ReadableUrl {
  host: string;
  head: string;
  tail: string;
}

export function readableUrl(raw: string): ReadableUrl {
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    return { host: '', head: raw, tail: '' };
  }
  const host = url.host.replace(/^www\./, '');
  const query = url.search;
  const hash = url.hash;
  // A bare "/" only adds noise, unless a query or hash route follows it.
  const path = url.pathname === '/' && !query && !hash ? '' : url.pathname;

  // The end that tells URLs apart: the last query parameter, else the last
  // segment of the hash route or the path.
  if (query) {
    // The value of the last parameter, e.g. `PROJ-1182` in `?selectedIssue=PROJ-1182`.
    const last = Math.max(query.lastIndexOf('&'), 0);
    const equals = query.indexOf('=', last);
    const split = equals === -1 || equals === query.length - 1 ? last : equals + 1;
    return { host, head: path + query.slice(0, split), tail: query.slice(split) + hash };
  }
  const rest = path + hash;
  const slash = rest.lastIndexOf('/');
  if (slash === -1 || slash === rest.length - 1) {
    return { host, head: rest.replace(/\/$/, ''), tail: '' };
  }
  return { host, head: rest.slice(0, slash + 1), tail: rest.slice(slash + 1) };
}

/** Where a ticket id goes in a profile's ticket URL. */
export const TICKET_PLACEHOLDER = '{ticket}';

/**
 * A profile's ticket URL with the ticket id in place of `{ticket}`, encoded
 * the same way the app does when it opens it.
 */
export function ticketLink(template: string | undefined, ticketId: string | undefined): string | undefined {
  if (!template || !ticketId) return undefined;
  const encoded = Array.from(new TextEncoder().encode(ticketId), (byte) => {
    const char = String.fromCharCode(byte);
    return /[A-Za-z0-9\-_.~]/.test(char) ? char : `%${byte.toString(16).toUpperCase().padStart(2, '0')}`;
  }).join('');
  return template.split(TICKET_PLACEHOLDER).join(encoded);
}

/**
 * The ticket id a tracker URL ends with: its last non-empty path segment,
 * without query or hash (`https://jira.x.io/browse/NW-431` gives `NW-431`).
 * `null` when the text is not a web address or has no path.
 */
export function idFromUrl(raw: string): string | null {
  let url: URL;
  try {
    url = new URL(raw.trim());
  } catch {
    return null;
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return null;
  const segment = url.pathname.split('/').filter(Boolean).at(-1);
  if (!segment) return null;
  try {
    return decodeURIComponent(segment) || null;
  } catch {
    return segment;
  }
}

/** What to tell when an address is not a web address. */
export const WEB_ADDRESS_MESSAGE = 'Enter a web address that starts with http:// or https://';

export function isWebAddress(text: string): boolean {
  return /^https?:\/\/\S+$/i.test(text.trim());
}
