import { useCallback, useEffect, useRef, useState } from 'react';

import { api, asAppError } from '../api/client';
import type {
  AppError,
  Command,
  DataFileInfo,
  ImportPreview,
  Opened,
  Relocate,
  Role,
  Snapshot,
  Workspace,
} from '../api/types';

/** Errors a form shows next to its own fields instead of in the banner. */
const INLINE_CODES: ReadonlySet<AppError['code']> = new Set([
  'invalidUrl',
  'invalid',
  'cloudFolder',
]);

/** How many changes `u` can take back. */
export const UNDO_LIMIT = 50;

/** A short message shown in the footer. */
export interface Notice {
  id: number;
  text: string;
}

export interface WorkspaceState {
  snapshot: Snapshot | null;
  error: AppError | null;
  /** Oldest first; each one closes by itself after a few seconds. */
  notices: Notice[];
  dismissNotice: (id: number) => void;
  /** Takes back the last change; says so when there is nothing to undo. */
  undo: () => Promise<void>;
  /** The workspace as of the last change, even before the next render shows it. */
  latestWorkspace: () => Workspace | null;
  /** Applies a change. Resolves to the error, if any, so forms can show it. */
  apply: (command: Command) => Promise<AppError | null>;
  reload: () => Promise<void>;
  keepMine: () => Promise<void>;
  dismissError: () => void;
  /** Opens a ticket's own address; `browserName` is for the "already open" notice. */
  openTicket: (ticket: string, browserName: string) => Promise<void>;
  /** Opens a ticket's address and its sub-tickets' addresses. */
  openTicketAll: (ticket: string) => Promise<void>;
  /** Opens an address, such as a link in a note, in a profile's browser. */
  openUrl: (profile: string, url: string) => Promise<void>;
  /** What importing an old file would give; `null` path: the one set aside. */
  previewImport: (
    path: string | null,
    roles: Record<string, Role>,
  ) => Promise<ImportPreview | AppError>;
  importLegacy: (path: string | null, roles: Record<string, Role>) => Promise<AppError | null>;
  dismissImport: () => Promise<void>;
  /** First run. Resolves to the error, if any, so the dialog can show it. */
  chooseDataFile: (folder: string | null) => Promise<AppError | null>;
  /** What a folder holds, or `null` when it cannot be read (error shown). */
  inspectDataFolder: (folder: string) => Promise<DataFileInfo | null>;
  relocate: (folder: string, mode: Relocate) => Promise<void>;
  revealDataFile: () => Promise<void>;
  /** Shows a short notice at the bottom of the window. */
  notify: (text: string) => void;
}

/** Loads the snapshot, applies changes and follows changes from other devices. */
export function useWorkspace(): WorkspaceState {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [notices, setNotices] = useState<Notice[]>([]);
  const nextNotice = useRef(0);
  const latest = useRef<Snapshot | null>(null);
  latest.current = snapshot;
  const history = useRef<Workspace[]>([]);

  const show = useCallback((text: string) => {
    nextNotice.current += 1;
    const notice = { id: nextNotice.current, text };
    // The same message again restarts it instead of stacking a copy.
    setNotices((current) => [...current.filter((shown) => shown.text !== text), notice]);
  }, []);

  const run = useCallback(
    async (task: () => Promise<Snapshot>, inline = false, keepHistory = true) => {
      try {
        const next = await task();
        if (!keepHistory) history.current = [];
        latest.current = next;
        setSnapshot(next);
        setError(null);
        return null;
      } catch (raw) {
        const failure = asAppError(raw);
        if (!(inline && INLINE_CODES.has(failure.code))) setError(failure);
        return failure;
      }
    },
    [],
  );

  useEffect(() => {
    void run(api.snapshot, false, false);
  }, [run]);

  // Every change is saved right away, so a file that changed on disk was
  // changed by another device and is safe to load.
  useEffect(() => {
    const onFocus = async () => {
      try {
        if (await api.hasExternalChange()) await run(api.reload, false, false);
      } catch (raw) {
        setError(asAppError(raw));
      }
    };
    window.addEventListener('focus', onFocus);
    return () => window.removeEventListener('focus', onFocus);
  }, [run]);

  const attempt = useCallback(async (task: () => Promise<void>) => {
    try {
      await task();
    } catch (raw) {
      setError(asAppError(raw));
    }
  }, []);

  return {
    snapshot,
    error,
    notices,
    dismissNotice: (id) => setNotices((current) => current.filter((notice) => notice.id !== id)),
    latestWorkspace: () => latest.current?.workspace ?? null,
    undo: async () => {
      const previous = history.current.pop();
      if (!previous) {
        show('Nothing to undo');
        return;
      }
      const failure = await run(() => api.apply({ type: 'restore', workspace: previous }), true);
      if (failure) history.current.push(previous);
      else show('Undone');
    },
    apply: async (command) => {
      const before = latest.current?.workspace;
      const failure = await run(() => api.apply(command), true);
      if (!failure && before && command.type !== 'bindProfile') {
        history.current = [...history.current, before].slice(-UNDO_LIMIT);
      }
      return failure;
    },
    reload: async () => void (await run(api.reload, false, false)),
    keepMine: async () => void (await run(api.forceSave, false, false)),
    dismissError: () => setError(null),
    openTicket: (ticket, browserName) =>
      attempt(async () => {
        const opened: Opened = await api.openTicket(ticket);
        if (opened === 'focusedExisting') show(`Already open in ${browserName}`);
      }),
    openTicketAll: (ticket) => attempt(async () => void (await api.openTicketAll(ticket))),
    openUrl: (profile, url) => attempt(async () => void (await api.openUrl(profile, url))),
    previewImport: async (path, roles) => {
      try {
        return await api.previewImport(path, roles);
      } catch (raw) {
        return asAppError(raw);
      }
    },
    importLegacy: (path, roles) => run(() => api.importLegacy(path, roles), true, false),
    dismissImport: async () => void (await run(api.dismissImport)),
    chooseDataFile: (folder) => run(() => api.chooseDataFile(folder), true, false),
    inspectDataFolder: async (folder) => {
      try {
        return await api.inspectDataFolder(folder);
      } catch (raw) {
        setError(asAppError(raw));
        return null;
      }
    },
    relocate: async (folder, mode) =>
      void (await run(() => api.relocate(folder, mode), false, false)),
    revealDataFile: () => attempt(api.revealDataFile),
    notify: show,
  };
}
