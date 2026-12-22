import { mockIPC } from '@tauri-apps/api/mocks';

import type { Command, Snapshot, Ticket, Workspace } from '../api/types';

const id = (n: number) => `00000000-0000-0000-0000-${n.toString(16).padStart(12, '0')}`;

const BACKLOG = id(0x501);
const PROGRESS = id(0x502);
const REVIEW = id(0x503);
const QA = id(0x504);
const DONE = id(0x505);
const T_API = id(0x601);
const T_FRONT = id(0x602);
const T_BUG = id(0x603);

const sub = (n: number, key: string, title: string, status: string, kind?: Ticket['kind']): Ticket => ({
  id: id(0x7100 + n),
  key,
  title,
  status,
  ...(kind ? { kind } : {}),
});

const NOTE = `Customers with more than one workspace lose their saved filters after the migration.

- [x] Reproduce on staging
- [x] Check the \`filters\` table for orphaned rows
- [ ] Backfill with the new \`workspace_id\`
- [ ] Ask QA to re-run the **billing** suite

Related thread: \`NW-377\`. Run the backfill *after* the deploy window.`;

/** The developer's own data file, git-excluded: used when present, and `{}` when it is not. */
const real = import.meta.glob<{ workspace: Workspace }>('../../../tests/fixtures/workspace.json', { eager: true, import: 'default' });
const realWorkspace = Object.values(real)[0]?.workspace;

function fakeSnapshot(): Snapshot {
  return {
    browsers: [
      { id: 'com.google.Chrome', kind: 'chromium', launch: { type: 'macBundle' }, name: 'Google Chrome' },
      { id: 'org.mozilla.firefox', kind: 'firefox', launch: { type: 'macBundle' }, name: 'Firefox' },
      { id: 'com.apple.Safari', kind: 'safari', launch: { type: 'macBundle' }, name: 'Safari' },
    ],
    dataLocation: { folder: '/Users/me/Library/Application Support/io.github.de-hv.tabstage', kind: 'appData' },
    dataPath: '/Users/me/Library/Application Support/io.github.de-hv.tabstage/workspace.json',
    legacyBackup: null,
    needsDataFile: false,
    profiles: [
      { binding: { browser: 'com.google.Chrome' }, browser: 'com.google.Chrome', canFocusTabs: true, isBound: true, isFallback: false, profile: id(0xc1) },
      { binding: { browser: 'org.mozilla.firefox' }, browser: 'org.mozilla.firefox', canFocusTabs: false, isBound: true, isFallback: false, profile: id(0xc2) },
      { binding: null, browser: 'org.mozilla.firefox', canFocusTabs: false, isBound: false, isFallback: false, profile: id(0xc3) },
    ],
    settings: {},
    systemBrowser: 'org.mozilla.firefox',
    workspace: {
      statuses: [
        { id: BACKLOG, name: 'Backlog', color: 12 },
        { id: PROGRESS, name: 'In progress', color: 3 },
        { id: REVIEW, name: 'In review', color: 14 },
        { id: QA, name: 'In QA', color: 9 },
        { id: DONE, name: 'Done', color: 7 },
      ],
      tags: [
        { id: T_API, name: 'api', color: 12 },
        { id: T_FRONT, name: 'frontend', color: 2 },
        { id: T_BUG, name: 'customer-impact', color: 0 },
      ],
      pinned: [{ ticket: id(0x7001) }, { note: id(0x9001) }],
      profiles: [
        {
          id: id(0xc1),
          name: 'northwind',
          color: 12,
          notes: [
            { id: id(0x9001), title: 'Standup', body: 'Yesterday: NW-380 migration, NW-377 review.\n\n- [ ] Ping QA about `NW-409`\n- [x] Send the weekly update' },
            { id: id(0x9002), title: 'Retro ideas' },
          ],
          tickets: [
            {
              id: id(0x7001),
              key: 'NW-380',
              title: 'Migrate saved filters to workspaces',
              url: 'https://jira.northwind.io/browse/NW-380',
              status: PROGRESS,
              tags: [T_API, T_BUG],
              note: NOTE,
              children: [
                sub(1, 'NW-405', 'Write the backfill script', DONE, 'task'),
                sub(2, 'NW-406', 'Add workspace_id column', DONE, 'task'),
                sub(3, 'NW-408', 'Orphaned rows on staging', PROGRESS, 'bug'),
                { ...sub(4, 'NW-409', 'Re-run the billing suite', REVIEW), url: 'https://jira.northwind.io/browse/NW-409', tags: [T_FRONT], note: 'Needs a clean staging database.' },
              ],
            },
            { id: id(0x7002), key: 'NW-377', title: 'Review the webhook retry policy', status: PROGRESS, url: 'https://jira.northwind.io/browse/NW-377' },
            { id: id(0x7003), key: 'NW-402', title: 'Empty state for new workspaces', status: PROGRESS, kind: 'task', tags: [T_FRONT] },
            { id: id(0x7004), key: 'NW-371', title: 'Rate limit the export endpoint', status: REVIEW, kind: 'task', url: 'https://jira.northwind.io/browse/NW-371' },
            { id: id(0x7005), key: 'NW-366', title: 'Fix the timezone in digests', status: QA, kind: 'bug' },
            { id: id(0x7006), key: 'NW-340', title: 'Audit log pagination', status: BACKLOG },
            { id: id(0x7007), key: 'NW-338', title: 'Upgrade the queue library', status: BACKLOG, kind: 'spike' },
            { id: id(0x7008), key: 'NW-312', title: 'Remove the legacy importer', status: DONE },
          ],
        },
        {
          id: id(0xc2),
          name: 'side-project',
          color: 17,
          notes: [],
          tickets: [
            { id: id(0x7011), key: 'SP-12', title: 'Landing page copy', status: PROGRESS },
            { id: id(0x7012), key: 'SP-9', title: 'Pick a domain name', status: BACKLOG, kind: 'task' },
          ],
        },
        { id: id(0xc3), name: 'client-x', color: 9, notes: [], tickets: [{ id: id(0x7021), title: 'Kickoff agenda', status: BACKLOG }] },
      ],
    },
  };
}

function initial(): Snapshot {
  const base = fakeSnapshot();
  if (!realWorkspace) return base;
  const workspace: Workspace = {
    ...realWorkspace,
    pinned: realWorkspace.pinned ?? [],
    tags: realWorkspace.tags ?? [],
    profiles: realWorkspace.profiles.map((profile) => ({ ...profile, notes: profile.notes ?? [] })),
  };
  return {
    ...base,
    workspace,
    profiles: workspace.profiles.map((profile, index) => ({ ...base.profiles[index % base.profiles.length]!, profile: profile.id })),
  };
}

let current = initial();

/** Applies the commands the UI uses most, so moving, nesting and recoloring can be seen in a plain browser. */
function applyCommand(command: Command) {
  const workspace = structuredClone(current.workspace);
  const profiles = workspace.profiles;
  const find = (id: string) => {
    for (const profile of profiles) {
      for (const ticket of profile.tickets) {
        if (ticket.id === id) return { profile, ticket, list: profile.tickets };
        const child = ticket.children?.find((candidate) => candidate.id === id);
        if (child) return { profile, ticket: child, list: ticket.children!, parent: ticket };
      }
    }
    return null;
  };
  switch (command.type) {
    case 'setTicketStatus': {
      const found = find(command.ticket);
      if (found) found.ticket.status = command.status ?? undefined;
      break;
    }
    case 'setTicketKind': {
      const found = find(command.ticket);
      if (found) found.ticket.kind = command.kind;
      break;
    }
    case 'setTicketsStatus': {
      for (const id of command.tickets) {
        const found = find(id);
        if (found) found.ticket.status = command.status ?? undefined;
      }
      break;
    }
    case 'setTicketsKind': {
      for (const id of command.tickets) {
        const found = find(id);
        if (found) found.ticket.kind = command.kind;
      }
      break;
    }
    case 'setStatusColor': {
      const status = workspace.statuses.find((candidate) => candidate.id === command.status);
      if (status) status.color = command.color;
      break;
    }
    case 'setTagColor': {
      const tag = workspace.tags?.find((candidate) => candidate.id === command.tag);
      if (tag) tag.color = command.color;
      break;
    }
    case 'setProfileColor': {
      const profile = profiles.find((candidate) => candidate.id === command.profile);
      if (profile) profile.color = command.color;
      break;
    }
    case 'setTicketTag': {
      const found = find(command.ticket);
      if (found) {
        const tags = new Set(found.ticket.tags ?? []);
        if (command.on) tags.add(command.tag);
        else tags.delete(command.tag);
        found.ticket.tags = [...tags];
      }
      break;
    }
    case 'moveTicket': {
      const found = find(command.ticket);
      if (!found) break;
      found.list.splice(found.list.indexOf(found.ticket), 1);
      if (found.parent && (found.parent.children?.length ?? 0) === 0) delete found.parent.children;
      let destination: Ticket[];
      if ('profile' in command.place) {
        destination = profiles.find((profile) => profile.id === (command.place as { profile: string }).profile)!.tickets;
      } else {
        const parent = find(command.place.ticket)!.ticket;
        destination = parent.children ?? (parent.children = []);
        if (found.ticket.status !== parent.status && !command.lane) found.ticket.status = parent.status;
      }
      if (command.lane) found.ticket.status = command.lane.status ?? undefined;
      destination.splice(Math.min(command.index, destination.length), 0, found.ticket);
      break;
    }
    case 'pin':
      workspace.pinned = [...(workspace.pinned ?? []), command.target];
      break;
    case 'unpin':
      workspace.pinned = (workspace.pinned ?? []).filter((target) => JSON.stringify(target) !== JSON.stringify(command.target));
      break;
    case 'rename': {
      if ('ticket' in command.target) {
        const found = find(command.target.ticket);
        if (found) found.ticket.title = command.name;
      }
      break;
    }
    default:
      break;
  }
  current = { ...current, workspace };
}

/** The Tauri side is missing in a plain browser: serve a workspace (the private file, else a fake one) so the UI can be previewed with `vite`. */
export function installDevMock() {
  mockIPC(
    (cmd, args) => {
      if (cmd === 'has_external_change') return false;
      if (cmd === 'open_tab') return 'openedNew';
      if (cmd === 'open_folder' || cmd === 'open_group') return { opened: 1, focused: 0 };
      if (cmd === 'apply') applyCommand((args as { command: Command }).command);
      return current;
    },
    { shouldMockEvents: true },
  );
}
