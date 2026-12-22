import { listen } from '@tauri-apps/api/event';
import { ArchiveRestore } from 'lucide-react';
import { type CSSProperties, useCallback, useEffect, useRef, useState } from 'react';

import type { Command, Snapshot, Target, Uuid } from './api/types';
import { Banner } from './components/Banner';
import { ConfirmDelete, type PendingDelete } from './components/ConfirmDelete';
import { DataFileDialog } from './components/DataFileDialog';
import { DragProvider } from './components/DragDrop';
import { EmptyState } from './components/EmptyState';
import { ImportWizard } from './components/ImportWizard';
import { NoteView } from './components/NoteView';
import { Palette, openPalette } from './components/Palette';
import { ProfileOverview } from './components/ProfileOverview';
import { type OpenPicker, ItemPicker } from './components/QuickPicker';
import { ResizeHandle, SIDEBAR_DEFAULT, clampWidth } from './components/ResizeHandle';
import { Settings } from './components/Settings';
import { Sidebar } from './components/Sidebar';
import { StatusLine } from './components/StatusLine';
import { TicketView } from './components/TicketView';
import { Toasts } from './components/Toasts';
import { TooltipProvider } from './components/Tooltip';
import { profileBrowser } from './lib/browsers';
import { cursorRow, focusDetail, focusIsOnShownRow, focusItem, focusRow, itemRow, laneTicketIds, rowItem, scrollItemIntoView, toggleCollapse, stepGroup, stepRow } from './lib/treeNav';
import { type ClickModifier, type MultiSelection, actedOn, linkList, markedTickets, rangeBetween, sameGroup } from './lib/multiSelect';
import { nest, moveStep, numberedStatus, stepStatus, unnest } from './lib/moves';
import { statusLine } from './lib/statusLine';
import { WEB_ADDRESS_MESSAGE, isWebAddress } from './lib/urls';
import { findNote, findProfile, findTicket, pinnedIndex, profileIdOf } from './lib/workspace';
import type { Adding, ItemActions, Selection, SettingsSection } from './state/selection';
import { useFocusKind } from './state/useFocusKind';
import { requestRow } from './state/useRowRequests';
import { type ShortcutHandlers, useShortcuts } from './state/useShortcuts';
import { usePreference } from './state/usePreference';
import { useTheme } from './state/useTheme';
import { useWorkspace } from './state/useWorkspace';

const WIDTH_KEY = 'tabstage.sidebarWidth';

/** A request for the shown ticket or note, such as "start editing the note". */
type Request = { id: string; at: number } | null;

/** Where Settings opens, and the profile whose browser is being chosen. */
interface SettingsTarget {
  section: SettingsSection;
  profile: Uuid | null;
}

export function App() {
  const workspace = useWorkspace();
  const [selection, setSelection] = useState<Selection | null>(null);
  /** Cleared by every `select`; multiple selection sets it again afterwards. */
  const [multi, setMulti] = useState<MultiSelection | null>(null);
  const [settings, setSettings] = useState<SettingsTarget | null>(null);
  /** Bumped on every request to open Settings, so asking again for a section while it is open shows it. */
  const [settingsRequest, setSettingsRequest] = useState(0);
  const [pendingDelete, setPendingDelete] = useState<PendingDelete | null>(null);
  const [width, setWidth] = useState(readWidth);
  const [collapsed, setCollapsed] = usePreference('tabstage.sidebarCollapsed', false);
  const [preferredProfile, setPreferredProfile] = usePreference<string>('tabstage.profile', '');
  const [theme, setTheme] = useTheme();
  const [noteRequest, setNoteRequest] = useState<Request>(null);
  const [adding, setAdding] = useState<Adding | null>(null);
  const [reveal, setReveal] = useState<string | null | undefined>(undefined);
  /** The file the import assistant reads: `null` the one set aside, `undefined` closed. */
  const [importPath, setImportPath] = useState<string | null | undefined>(undefined);
  const askedToImport = useRef(false);
  const focus = useFocusKind();
  const { snapshot, error } = workspace;

  const [picker, setPicker] = useState<OpenPicker | null>(null);
  const shortcuts = useRef<ShortcutHandlers>({});
  /** The item to put the focus back on once the next change arrives: a move takes its row out of the page. */
  const refocus = useRef<{ id: string; until: number } | null>(null);
  const onRevealed = useCallback(() => setReveal(undefined), []);

  useShortcuts(shortcuts);

  // The macOS menu's "Settings…" (⌘,) is handled by the shell, which tells the page.
  useEffect(() => {
    const unlisten = listen('open-settings', () => {
      setSettings({ section: 'general', profile: null });
      setSettingsRequest((count) => count + 1);
    });
    return () => void unlisten.then((stop) => stop());
  }, []);

  useEffect(() => {
    const wanted = refocus.current;
    if (wanted && wanted.until > Date.now() && focusItem(wanted.id)) refocus.current = null;
  }, [snapshot]);

  const selectedId = selection?.id ?? null;
  useEffect(() => {
    if (selectedId) scrollItemIntoView(selectedId);
  }, [selectedId]);

  // The first time a file from before tickets is found, offer to import it.
  const legacyBackup = snapshot?.legacyBackup ?? null;
  useEffect(() => {
    if (legacyBackup && !askedToImport.current) {
      askedToImport.current = true;
      setImportPath(null);
    }
  }, [legacyBackup]);

  if (!snapshot) {
    return error ? (
      <Banner error={error} onReload={workspace.reload} onKeepMine={workspace.keepMine} onDismiss={workspace.reload} />
    ) : null;
  }

  const { apply } = workspace;
  const profiles = snapshot.workspace.profiles;
  const preferred = findProfile(snapshot.workspace, preferredProfile) ?? profiles[0];
  const shown = resolveSelection(snapshot, selection, preferred);
  // The sidebar lists the profile of what is shown, so it follows a pinned item or a search hit from another profile.
  const profile = (shown && findProfile(snapshot.workspace, profileIdOf(snapshot.workspace, shown) ?? '')) || preferred;

  const select = (next: Selection) => {
    const owner = profileIdOf(snapshot.workspace, next);
    if (owner) setPreferredProfile(owner);
    setSelection(next);
    setMulti(null);
    setSettings(null);
    setNoteRequest(null);
  };
  const browserOf = (id: string) => profileBrowser(snapshot, id)?.name ?? '';
  const ownerSelection = (owner: { ticket: string } | { note: string }): Selection =>
    'ticket' in owner ? { kind: 'ticket', id: owner.ticket } : { kind: 'note', id: owner.note };
  const copy = (text: string, done: string, failed: string) => {
    navigator.clipboard.writeText(text).then(
      () => workspace.notify(done),
      () => workspace.notify(failed),
    );
  };
  const openSettings = (section: SettingsSection, forProfile: Uuid | null = null) => {
    setSettings({ section, profile: forProfile });
    setSettingsRequest((count) => count + 1);
  };

  /** Deletes at once what holds nothing, unless `alwaysAsk`: a key press should not delete without a question. */
  const deleteItem = (target: Target, alwaysAsk: boolean) => {
    if ('ticket' in target) {
      const found = findTicket(snapshot.workspace, target.ticket);
      if (!found) return;
      const run = () => void apply({ type: 'removeTicket', ticket: target.ticket });
      const children = found.ticket.children?.length ?? 0;
      if (children > 0) {
        setPendingDelete({ name: found.ticket.title, contents: `its ${children} sub-ticket${children === 1 ? '' : 's'}`, run });
      } else if (alwaysAsk) setPendingDelete({ name: found.ticket.title, contents: null, run });
      else run();
      return;
    }
    const found = findNote(snapshot.workspace, target.note);
    if (!found) return;
    const run = () => void apply({ type: 'removeNote', note: target.note });
    if (found.note.body) setPendingDelete({ name: found.note.title, contents: 'its text', run });
    else if (alwaysAsk) setPendingDelete({ name: found.note.title, contents: null, run });
    else run();
  };

  const actions: ItemActions = {
    openTicket: (ticket) => {
      const found = findTicket(snapshot.workspace, ticket);
      void workspace.openTicket(ticket, found ? browserOf(found.profile.id) : '');
    },
    openTicketAll: (ticket) => void workspace.openTicketAll(ticket),
    openUrl: (id, url) => void workspace.openUrl(id, url),
    copyLink: (url) => copy(url, 'Link copied', 'Could not copy the link'),
    copyLinks: (tickets) => {
      const { text, notice } = linkList(tickets);
      if (text === null) workspace.notify(notice);
      else copy(text, notice, 'Could not copy the links');
    },
    copyId: (id) => copy(id, 'ID copied', 'Could not copy the ID'),
    newTicket: async ({ place, title, key, url, status, kind }) => {
      if (url && !isWebAddress(url)) return WEB_ADDRESS_MESSAGE;
      const id = crypto.randomUUID();
      const failure = await apply({
        type: 'addTicket',
        id,
        place,
        title,
        ...(key ? { key } : {}),
        status,
        ...(kind && kind !== 'ticket' ? { kind } : {}),
      });
      if (failure) return failure.message;
      if (url) {
        const linkFailure = await apply({ type: 'setTicketUrl', ticket: id, url });
        if (linkFailure) workspace.notify(`The ticket was added, but not its link: ${linkFailure.message}`);
      }
      select({ kind: 'ticket', id });
      return null;
    },
    newNote: async (id, title) => {
      const noteId = crypto.randomUUID();
      const failure = await apply({ type: 'addNote', id: noteId, profile: id, title });
      if (failure) return false;
      select({ kind: 'note', id: noteId });
      setNoteRequest({ id: noteId, at: Date.now() });
      return true;
    },
    startAdding: (next) => {
      setSettings(null);
      setCollapsed(false);
      setAdding(next);
    },
    requestDelete: (target) => deleteItem(target, false),
    confirmDelete: (target) => deleteItem(target, true),
    setIcon: (target, icon) => void apply({ type: 'setIcon', target, icon }),
    editText: (owner) => {
      const next = ownerSelection(owner);
      select(next);
      setNoteRequest({ id: next.id, at: Date.now() });
    },
    configureProfile: (id) => openSettings('profiles', id),
    togglePin: (target) =>
      void apply(pinnedIndex(snapshot.workspace, target) === -1 ? { type: 'pin', target } : { type: 'unpin', target }),
    select,
    editStatuses: () => openSettings('statuses'),
    editTags: () => openSettings('tags'),
    openSettings: (section) => openSettings(section),
    organize: (command) => void organize(command),
  };

  const shownId = shown && shown.kind !== 'profile' ? shown.id : null;
  const ticketId = shown?.kind === 'ticket' ? shown.id : null;
  const noteId = shown?.kind === 'note' ? shown.id : null;
  const shownTicket = ticketId ? findTicket(snapshot.workspace, ticketId) : null;
  const shownTarget: Target | null = ticketId ? { ticket: ticketId } : noteId ? { note: noteId } : null;
  const marked = markedTickets(snapshot.workspace, multi?.ids ?? [], ticketId);
  const markedIds = marked.map((ticket) => ticket.id);
  // A status change can leave the anchor behind in its old group.
  const anchor = multi && markedIds.includes(multi.anchor) ? multi.anchor : ticketId;
  /** Shows a ticket with others selected along with it. */
  const mark = (id: string, from: string, ids: string[]) => {
    select({ kind: 'ticket', id });
    if (ids.length > 1) setMulti({ anchor: from, ids });
  };
  const modifiedClick = (id: string, modifier: ClickModifier) => {
    const plain = () => select({ kind: 'ticket', id });
    if (!ticketId || !anchor || !sameGroup(snapshot.workspace, ticketId, id)) return plain();
    if (modifier === 'range') {
      const range = rangeBetween(laneTicketIds(itemRow(id)), anchor, id);
      return range ? mark(id, anchor, range) : plain();
    }
    const members = actedOn(markedIds, ticketId);
    if (!members.includes(id)) return mark(id, id, [...members, id]);
    const rest = members.filter((member) => member !== id);
    const next = rest.includes(ticketId) ? ticketId : rest[0];
    if (!next) return plain();
    mark(next, next, rest);
    focusItem(next);
  };
  const extendSelection = (step: 1 | -1) => {
    const row = cursorRow();
    const cursor = row && rowItem(row);
    if (cursor?.kind !== 'ticket') return false;
    const rows = laneTicketIds(row);
    if (rows.length === 0) return false;
    const next = rows[rows.indexOf(cursor.id) + step];
    if (!next) return true;
    const from = anchor && rows.includes(anchor) ? anchor : cursor.id;
    focusRow(itemRow(next)!);
    mark(next, from, rangeBetween(rows, from, next)!);
    return true;
  };
  const cycleProfile = (step: number) => {
    if (!profile) return false;
    if (profiles.length < 2) {
      workspace.notify('There is only one profile. Add another with “+ profile”.');
      return true;
    }
    const at = profiles.findIndex((candidate) => candidate.id === profile.id);
    select({ kind: 'profile', id: profiles[(at + step + profiles.length) % profiles.length]!.id });
    return true;
  };
  const moveCursor = (row: HTMLElement | null) => {
    if (!row) return false;
    focusRow(row);
    const item = rowItem(row);
    if (item) select(item);
    return true;
  };
  const organize = (command: Command | null) => {
    if (!command || !shownId) return false;
    refocus.current = { id: shownId, until: Date.now() + 2000 };
    void apply(command);
    return true;
  };
  const openPicker = (kind: OpenPicker['kind']) => {
    if (!shownTarget || (kind !== 'profile' && !ticketId) || (kind === 'profile' && (profiles.length < 2 || shownTicket?.parent))) return false;
    setPicker({ kind, target: shownTarget, marked: kind === 'status' || kind === 'type' ? markedIds : [] });
    return true;
  };
  const openable = profile?.tickets.filter((ticket) => ticket.url || (ticket.children ?? []).some((child) => child.url)) ?? [];

  shortcuts.current = {
    search: ({ event }) => {
      // In a note, the same keys make a link.
      if (event.target instanceof HTMLElement && event.target.closest('.note__editor')) return false;
      openPalette();
    },
    settings: () => openSettings('general'),
    shortcuts: () => openSettings('shortcuts'),
    sidebar: () => setCollapsed(!collapsed),
    newTicket: () => actions.startAdding({ kind: 'ticket', status: null }),
    newSubTicket: () => {
      if (!shownTicket) return false;
      actions.startAdding({ kind: 'subTicket', parent: (shownTicket.parent ?? shownTicket.ticket).id, ticketKind: 'ticket' });
    },
    newNote: () => actions.startAdding({ kind: 'note' }),
    nextRow: ({ variant }) => moveCursor(stepRow(variant === 0 ? 1 : -1)),
    extendSelection: ({ variant }) => extendSelection(variant === 0 ? 1 : -1),
    clearSelection: () => {
      // While dragging, Esc cancels the drag.
      if (marked.length === 0 || document.documentElement.dataset.dnd !== undefined) return false;
      setMulti(null);
    },
    collapse: () => {
      const row = toggleCollapse();
      return row ? moveCursor(row) : document.querySelector('[role="tree"]') !== null;
    },
    focusDetail: ({ event }) => {
      const target = event.target instanceof HTMLElement ? event.target : null;
      if (target?.matches('.lane__toggle')) return false;
      const item = target ? rowItem(target.closest<HTMLElement>('[role="treeitem"]') ?? target) : null;
      if (item && item.id !== shown?.id) {
        select(item);
        setTimeout(focusDetail, 0);
        return true;
      }
      return focusDetail();
    },
    nextGroup: ({ variant }) => moveCursor(stepGroup(variant === 0 ? 1 : -1)),
    nextProfile: ({ variant }) => cycleProfile(variant === 0 ? 1 : -1),
    move: ({ variant }) => {
      if (!ticketId) return false;
      organize(moveStep(snapshot.workspace, ticketId, variant === 0 ? -1 : 1));
    },
    nest: ({ chord }) => {
      if (!ticketId || (chord === 'tab' && !focusIsOnShownRow(ticketId))) return false;
      return organize(nest(snapshot.workspace, ticketId)) || chord !== 'tab';
    },
    unnest: ({ chord }) => {
      if (!ticketId || (chord !== 'alt+left' && !focusIsOnShownRow(ticketId))) return false;
      return organize(unnest(snapshot.workspace, ticketId)) || chord === 'alt+left';
    },
    statusPicker: () => openPicker('status'),
    setStatus: ({ digit }) => (ticketId && digit ? organize(numberedStatus(snapshot.workspace, actedOn(markedIds, ticketId), digit)) || true : false),
    stepStatus: ({ variant }) => (ticketId ? organize(stepStatus(snapshot.workspace, ticketId, variant === 0 ? 1 : -1, actedOn(markedIds, ticketId))) || true : false),
    typePicker: () => openPicker('type'),
    tagPicker: () => openPicker('tags'),
    profilePicker: () => openPicker('profile'),
    pin: () => {
      if (!shownTarget) return false;
      actions.togglePin(shownTarget);
    },
    rename: () => {
      if (!shownId || !shownTarget) return false;
      requestRow({ action: 'rename', id: shownId, where: collapsed ? 'detail' : 'sidebar' });
    },
    icon: () => {
      if (!shownId || !shownTarget) return false;
      requestRow({ action: 'icon', id: shownId, where: collapsed ? 'detail' : 'sidebar' });
    },
    editNote: () => {
      if (!ticketId && !noteId) return false;
      actions.editText(ticketId ? { ticket: ticketId } : { note: noteId! });
    },
    open: () => {
      if (!ticketId || !shownTicket?.ticket.url) return false;
      actions.openTicket(ticketId);
    },
    openAll: () => {
      if (ticketId && (shownTicket?.ticket.children?.length ?? 0) > 0) actions.openTicketAll(ticketId);
      else if (shown?.kind === 'profile' && openable.length > 0) for (const ticket of openable) actions.openTicketAll(ticket.id);
      else return false;
    },
    copyLink: () => {
      if (marked.length > 0) return actions.copyLinks(marked);
      if (!shownTicket?.ticket.url) return false;
      actions.copyLink(shownTicket.ticket.url);
    },
    copyId: () => {
      if (!shownTicket?.ticket.key) return false;
      actions.copyId(shownTicket.ticket.key);
    },
    delete: () => {
      if (!shownTarget) return false;
      actions.confirmDelete(shownTarget);
    },
  };

  const requestFor = (request: Request, id: string) => (request?.id === id ? request.at : 0);
  const line = statusLine({
    workspace: snapshot.workspace,
    profile,
    selection: shown,
    settings: settings?.section ?? null,
    collapsed,
    addingTicket: adding?.kind === 'ticket',
    focus,
    picking: picker !== null,
    selected: marked.length,
  });

  return (
    <TooltipProvider>
      <DragProvider workspace={snapshot.workspace} apply={(command) => void apply(command)}>
        <div className="app" style={{ '--sidebar-width': `${width}px` } as CSSProperties}>
          <div className="app__banner">
            {error && (
              <Banner error={error} onReload={workspace.reload} onKeepMine={workspace.keepMine} onDismiss={workspace.dismissError} />
            )}
            {snapshot.legacyBackup && (
              <div className="banner banner--info" role="status">
                <ArchiveRestore className="icon" aria-hidden="true" />
                <span className="banner__text">Your groups and folders from the previous version are saved aside and ready to import.</span>
                <button type="button" className="button button--accent" onClick={() => setImportPath(null)}>
                  Import them
                </button>
                <button type="button" className="button" onClick={() => void workspace.dismissImport()}>
                  Not now
                </button>
              </div>
            )}
          </div>
          <div className="app__body" data-collapsed={collapsed}>
            <Sidebar
              snapshot={snapshot}
              profile={profile}
              selection={shown}
              marked={marked}
              onModifiedClick={modifiedClick}
              settingsOpen={settings !== null}
              onSelect={select}
              onSwitchProfile={(id) => select({ kind: 'profile', id })}
              onOpenSettings={() => openSettings('general')}
              onManageProfiles={() => openSettings('profiles')}
              apply={apply}
              actions={actions}
              adding={adding}
              onStopAdding={() => {
                setAdding(null);
                // The form held the focus; without this, j/k and the other keys wait for a click.
                requestAnimationFrame(() => {
                  if (document.activeElement !== document.body) return;
                  const row = document.querySelector<HTMLElement>('[role="treeitem"][data-current]:not([data-pinned])');
                  if (row) focusRow(row);
                });
              }}
              collapsed={collapsed}
              onCollapse={setCollapsed}
              onExpandToStatus={(status) => {
                setCollapsed(false);
                setReveal(status);
              }}
              reveal={reveal}
              onRevealed={onRevealed}
            />
            {!collapsed && (
              <ResizeHandle
                width={width}
                onResize={(next, done) => {
                  setWidth(next);
                  if (done) saveWidth(next);
                }}
              />
            )}
            {shown?.kind === 'ticket' ? (
              <TicketView
                key={shown.id}
                snapshot={snapshot}
                ticket={shown.id}
                apply={apply}
                actions={actions}
                onSelect={select}
                noteRequest={requestFor(noteRequest, shown.id)}
              />
            ) : shown?.kind === 'note' ? (
              <NoteView
                key={shown.id}
                snapshot={snapshot}
                note={shown.id}
                apply={apply}
                actions={actions}
                onSelect={select}
                noteRequest={requestFor(noteRequest, shown.id)}
              />
            ) : shown?.kind === 'profile' && profile ? (
              <ProfileOverview key={profile.id} snapshot={snapshot} profile={profile} apply={apply} actions={actions} onSelect={select} />
            ) : (
              <EmptyState />
            )}
          </div>
          <StatusLine {...line} />
          {settings && (
            <Settings
              key={settingsRequest}
              snapshot={snapshot}
              apply={apply}
              inspectDataFolder={workspace.inspectDataFolder}
              relocate={workspace.relocate}
              onRevealDataFile={() => void workspace.revealDataFile()}
              section={settings.section}
              focusProfile={settings.profile}
              onImport={setImportPath}
              theme={theme}
              onThemeChange={setTheme}
              onClose={() => setSettings(null)}
              onSectionChange={(section) => setSettings((current) => (current ? { ...current, section } : current))}
            />
          )}
          <Palette snapshot={snapshot} onSelect={select} />
          {picker && (
            <ItemPicker
              picker={picker}
              workspace={snapshot.workspace}
              apply={(command) => (picker.marked.length > 0 ? void organize(command) : void apply(command))}
              anchor={document.querySelector(`[role="treeitem"][data-select-id="${'ticket' in picker.target ? picker.target.ticket : picker.target.note}"]:not([data-pinned])`)}
              onClose={() => setPicker(null)}
            />
          )}
          <ConfirmDelete pending={pendingDelete} onClose={() => setPendingDelete(null)} />
          <ImportWizard
            path={importPath}
            onClose={() => setImportPath(undefined)}
            previewImport={workspace.previewImport}
            importLegacy={workspace.importLegacy}
          />
          {snapshot.needsDataFile && <DataFileDialog defaultPath={snapshot.dataPath} choose={workspace.chooseDataFile} />}
          <Toasts notices={workspace.notices} onDismiss={workspace.dismissNotice} />
        </div>
      </DragProvider>
    </TooltipProvider>
  );
}

/** The selection if it still exists, else the overview of the preferred profile. */
function resolveSelection(snapshot: Snapshot, selection: Selection | null, preferred: { id: string } | undefined): Selection | null {
  const { workspace } = snapshot;
  if (selection) {
    const exists =
      selection.kind === 'profile'
        ? findProfile(workspace, selection.id)
        : selection.kind === 'ticket'
          ? findTicket(workspace, selection.id)
          : findNote(workspace, selection.id);
    if (exists) return selection;
  }
  return preferred ? { kind: 'profile', id: preferred.id } : null;
}

/** The sidebar width is a per-computer convenience, so localStorage is enough. */
function readWidth(): number {
  try {
    const saved = Number(localStorage.getItem(WIDTH_KEY));
    return saved ? clampWidth(saved) : SIDEBAR_DEFAULT;
  } catch {
    return SIDEBAR_DEFAULT;
  }
}

function saveWidth(width: number) {
  try {
    localStorage.setItem(WIDTH_KEY, String(width));
  } catch {
    // Storage can be unavailable; the width then resets on restart.
  }
}
