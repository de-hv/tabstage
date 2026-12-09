import { ArchiveRestore } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import type { Command, Snapshot, TicketPlace } from '../api/types';
import { profileBrowser } from '../lib/browsers';
import { type Pane as PaneName, findEntry } from '../lib/keymap';
import { parseTicketLine } from '../lib/markdown';
import {
  type Current,
  currentId,
  currentTarget,
  currentTitle,
  resolveCurrent,
} from '../lib/target';
import { defaultChildKind, kindInfo } from '../lib/ticketKinds';
import {
  ancestorsOf,
  buildRows,
  countDescendants,
  descendantIds,
  itemRows,
  laneId,
} from '../lib/tree';
import {
  findNote,
  findProfile,
  findTicket,
  laneStatus,
  nextStatusColor,
  nextTagColor,
  pinnedIndex,
  pinnedItems,
  statusWidth,
  targetId,
} from '../lib/workspace';
import { useColumns } from '../state/useColumns';
import type { Theme } from '../state/useTheme';
import { type Handlers, useKeymap } from '../state/useKeymap';
import { usePreference } from '../state/usePreference';
import { useTreeState } from '../state/useTreeState';
import type { WorkspaceState } from '../state/useWorkspace';
import { Banner } from './Banner';
import { DataFileDialog } from './DataFileDialog';
import { DetailPane } from './DetailPane';
import { IconPicker } from './IconPicker';
import { ImportWizard } from './ImportWizard';
import { Footer, Header } from './Chrome';
import { Palette, useGlobalPaletteShortcut } from './Palette';
import { Pane } from './Pane';
import { KindPopup, MovePopup, StatusPopup, TagsPopup } from './Pickers';
import { PinsPane } from './PinsPane';
import { ConfirmPopup, HelpPopup, PromptPopup } from './Popup';
import { Settings } from './Settings';
import { TreePane } from './TreePane';

/** Windows this many cells wide or more show three panes; below, the pinned pane is hidden. */
export const THREE_PANES = 100;
/** Below this many cells only one pane shows at a time. */
export const TWO_PANES = 80;

const LINE = 20;

type PopupState =
  | { type: 'status' | 'tags' | 'kind' | 'icon' | 'move'; id: string }
  | {
      type: 'prompt';
      title: string;
      initial: string;
      placeholder?: string;
      allowEmpty: boolean;
      onSubmit: (value: string) => Promise<string | null>;
    }
  | { type: 'confirm'; message: string; onConfirm: () => void }
  | { type: 'help' }
  | { type: 'palette' };

interface SettingsState {
  profile: string | null;
  statuses: boolean;
  tags: boolean;
}

interface Props {
  snapshot: Snapshot;
  workspace: WorkspaceState;
  theme: Theme;
  onTheme: (theme: Theme) => void;
}

const URL_MESSAGES = {
  invalidUrl: 'Enter an address that starts with http:// or https://',
} as const;

export function Workbench({ snapshot, workspace, theme, onTheme }: Props) {
  const { workspace: data } = snapshot;
  const { apply, notify } = workspace;
  const columns = useColumns();
  const tree = useTreeState();
  const [profileId, setProfileId] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [pinIndex, setPinIndex] = useState(0);
  const [focus, setFocus] = useState<PaneName>('tree');
  const [lastList, setLastList] = useState<'tree' | 'pins'>('tree');
  const [filter, setFilter] = useState('');
  const [filtering, setFiltering] = useState(false);
  const [popup, setPopup] = useState<PopupState | null>(null);
  const [settings, setSettings] = useState<SettingsState | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  const [pinsToggled, setPinsToggled] = usePreference('tabstage.pinsToggled', false);
  /** The file the import assistant reads: `null` the one set aside, `undefined` closed. */
  const [importPath, setImportPath] = useState<string | null | undefined>(undefined);
  const askedToImport = useRef(false);
  const detailBody = useRef<HTMLDivElement>(null);

  // The first time a file from before tickets is found, offer to import it.
  const hasLegacy = snapshot.legacyBackup !== null;
  useEffect(() => {
    if (hasLegacy && !askedToImport.current) {
      askedToImport.current = true;
      setImportPath(null);
    }
  }, [hasLegacy]);

  // ---- what is shown ------------------------------------------------------

  const profile = findProfile(data, profileId ?? '') ?? data.profiles[0]!;
  const rows = buildRows(data, profile, (id) => tree.isExpanded(id, true), filter);
  const items = itemRows(rows);
  const selectedRow =
    items.find((row) => row.id === selected) ??
    items.find((row) => row.type !== 'lane') ??
    items[0] ??
    null;
  const pinned = pinnedItems(data);
  const pinCursor = Math.min(pinIndex, Math.max(pinned.length - 1, 0));

  const narrow = columns < TWO_PANES;
  const pinsShown =
    columns >= THREE_PANES ? !pinsToggled : columns >= TWO_PANES ? pinsToggled : false;
  const pane: PaneName = focus === 'pins' && !pinsShown ? 'tree' : focus;
  const source =
    pane === 'pins' ? 'pins' : pane === 'tree' ? 'tree' : pinsShown ? lastList : 'tree';
  const currentItem = source === 'pins' ? pinned[pinCursor] : undefined;
  const current = resolveCurrent(
    data,
    currentItem ? targetId(currentItem.target) : (selectedRow?.id ?? null),
  );
  const onLane = source === 'tree' && selectedRow?.type === 'lane';
  const ticketCount = rows.filter((row) => row.type === 'ticket').length;
  const total = countAll(profile.tickets);

  const dataPlace = (place: TicketPlace) =>
    'profile' in place ? place.profile : (findTicket(data, place.ticket)?.profile.id ?? profile.id);

  // ---- helpers ------------------------------------------------------------

  const focusPane = (next: PaneName) => {
    if (next === 'pins' && !pinsShown) return;
    if (next !== 'detail') setLastList(next);
    setFocus(next);
  };

  /** Shows an item in its profile's tree, expanded down to it. */
  const reveal = (id: string, then: PaneName | null) => {
    const owner = findTicket(data, id)?.profile ?? findNote(data, id)?.profile;
    if (!owner) return;
    setProfileId(owner.id);
    setFilter('');
    setFiltering(false);
    setSelected(id);
    for (const ancestor of ancestorsOf(owner, id) ?? []) tree.set(ancestor, true);
    const root = findTicket(data, id);
    const top = root?.parent ? (ancestorsOf(owner, id)?.[0] ?? id) : id;
    const topTicket = findTicket(data, top);
    if (topTicket) tree.set(laneId(owner.id, laneStatus(data, topTicket.ticket)), true);
    if (then) {
      setLastList('tree');
      setFocus(then);
    }
  };

  const ticketOnly = (what: string): Extract<Current, { kind: 'ticket' }> | null => {
    if (!current) {
      notify(onLane ? 'Select a ticket first' : 'Nothing selected');
      return null;
    }
    if (current.kind === 'note') {
      notify(`Notes have no ${what}`);
      return null;
    }
    return current;
  };

  /** The current item, or null with a notice when a lane header is selected. */
  const itemOrNotice = (): Current | null => {
    if (!current && onLane) notify('Select a ticket first');
    return current;
  };

  const prompt = (
    title: string,
    initial: string,
    submit: (value: string) => Promise<string | null>,
    options: {
      placeholder?: string;
      allowEmpty?: boolean;
      then?: PopupState;
    } = {},
  ) => {
    const { then = null, placeholder, allowEmpty = false } = options;
    setPopup({
      type: 'prompt',
      title,
      initial,
      allowEmpty,
      ...(placeholder ? { placeholder } : {}),
      onSubmit: async (value) => {
        const failure = await submit(value);
        if (failure) return failure;
        setPopup(then);
        return null;
      },
    });
  };

  const failureText = async (command: Command) => {
    const failure = await apply(command);
    if (!failure) return null;
    return (
      (failure.code in URL_MESSAGES
        ? URL_MESSAGES[failure.code as keyof typeof URL_MESSAGES]
        : null) ?? failure.message
    );
  };

  const create = async (
    command: Extract<Command, { type: 'addTicket' | 'addNote' }>,
    id: string,
    parent: string | null,
    lane: string | null = null,
  ) => {
    const message = await failureText(command);
    if (message) return message;
    if (parent) tree.set(parent, true);
    if (lane) tree.set(lane, true);
    setSelected(id);
    reveal(id, 'tree');
    return null;
  };

  const addTicket = (place: TicketPlace, title: string, status: string | null) =>
    prompt(
      title,
      '',
      (text) => {
        const id = crypto.randomUUID();
        const { key, title: name } = parseTicketLine(text);
        return create(
          {
            type: 'addTicket',
            id,
            place,
            title: name,
            ...(key ? { key } : {}),
            status,
          },
          id,
          'ticket' in place ? place.ticket : null,
          'profile' in place ? laneId(place.profile, status) : null,
        );
      },
      { placeholder: 'PAY-214 Title, or just a title' },
    );

  const addNote = (profileOfNote: string) =>
    prompt('new note', '', (title) => {
      const id = crypto.randomUUID();
      return create({ type: 'addNote', id, profile: profileOfNote, title }, id, null);
    });

  const setStatus = (ticket: string, status: string | null) => {
    const found = findTicket(data, ticket);
    if (found && !found.parent) tree.set(laneId(found.profile.id, status), true);
    if (selectedRow?.id === ticket) setSelected(ticket);
    void apply({ type: 'setTicketStatus', ticket, status });
  };

  const newStatus = (ticket: string | null) =>
    prompt('new status', '', async (name) => {
      const failure = await failureText({
        type: 'addStatus',
        name,
        color: nextStatusColor(data),
      });
      if (failure) return failure;
      if (ticket) {
        // `data` predates the change: the new status is the last one of the fresh workspace.
        const created = workspace.latestWorkspace()?.statuses.at(-1);
        if (created?.name.trim() === name.trim()) setStatus(ticket, created.id);
      }
      return null;
    });

  const stepStatus = (direction: 1 | -1) => {
    const found = ticketOnly('status');
    if (!found) return;
    const at = data.statuses.findIndex((status) => status.id === found.ref.ticket.status);
    const next = at + direction;
    if (next >= data.statuses.length) notify('Already at the last status');
    else if (next < 0 && at < 0) notify('No status yet');
    else setStatus(found.ref.ticket.id, next < 0 ? null : data.statuses[next]!.id);
  };

  const openLink = (id: string) => {
    const found = findTicket(data, id);
    if (!found) {
      notify('Notes have no link');
      return;
    }
    if (!found.ticket.url) {
      notify('No link · L adds one');
      return;
    }
    void workspace.openTicket(id, profileBrowser(snapshot, found.profile.id)?.name ?? '');
  };

  const remove = (found: Current) => {
    const id = currentId(found);
    const at = items.findIndex((row) => row.id === id);
    const gone = new Set([id, ...(found.kind === 'ticket' ? descendantIds(found.ref.ticket) : [])]);
    const neighbor = items.slice(at + 1).find((row) => !gone.has(row.id)) ?? items[at - 1];
    const command: Command =
      found.kind === 'ticket'
        ? { type: 'removeTicket', ticket: id }
        : { type: 'removeNote', note: id };
    void apply(command).then((failure) => {
      if (failure) return;
      if (neighbor) setSelected(neighbor.id);
      notify('Deleted · u to undo');
    });
  };

  const scrollDetail = (delta: number) => {
    const body = detailBody.current;
    if (body) body.scrollTop += delta * LINE;
  };

  const step = (delta: number, edge: 'first' | 'last' | null) => {
    if (pane === 'detail') {
      const body = detailBody.current;
      if (!body) return;
      if (edge) body.scrollTop = edge === 'first' ? 0 : body.scrollHeight;
      else scrollDetail(delta);
      return;
    }
    const length = pane === 'pins' ? pinned.length : items.length;
    if (length === 0) return;
    const at =
      pane === 'pins'
        ? pinCursor
        : Math.max(
            0,
            items.findIndex((row) => row.id === selectedRow?.id),
          );
    const next =
      edge === 'first'
        ? 0
        : edge === 'last'
          ? length - 1
          : Math.max(0, Math.min(length - 1, at + delta));
    if (pane === 'pins') setPinIndex(next);
    else setSelected(items[next]!.id);
  };

  const cycleProfile = (delta: number) => {
    const at = data.profiles.findIndex((candidate) => candidate.id === profile.id);
    const next = data.profiles[(at + delta + data.profiles.length) % data.profiles.length]!;
    setProfileId(next.id);
    setSelected(null);
    setFilter('');
    setFiltering(false);
  };

  const openSettings = (state: Partial<SettingsState> = {}) =>
    setSettings({ profile: null, statuses: false, tags: false, ...state });

  // ---- the keymap ---------------------------------------------------------

  const handlers: Handlers = {
    down: () => step(1, null),
    up: () => step(-1, null),
    first: () => step(0, 'first'),
    last: () => step(0, 'last'),
    expand: () => {
      if (pane === 'tree' && selectedRow?.type === 'lane') {
        if (!selectedRow.expanded) tree.set(selectedRow.id, true);
        else {
          const child = items[items.indexOf(selectedRow) + 1];
          if (child) setSelected(child.id);
        }
        return;
      }
      if (pane !== 'tree' || selectedRow?.type !== 'ticket' || !selectedRow.hasChildren) return;
      if (!selectedRow.expanded) tree.set(selectedRow.id, true);
      else {
        const at = items.indexOf(selectedRow);
        const child = items[at + 1];
        if (child) setSelected(child.id);
      }
    },
    collapse: () => {
      if (pane === 'tree' && selectedRow?.type === 'lane') {
        if (selectedRow.expanded && !filter) tree.set(selectedRow.id, false);
        return;
      }
      if (pane !== 'tree' || selectedRow?.type !== 'ticket') return;
      if (selectedRow.hasChildren && selectedRow.expanded && !filter)
        tree.set(selectedRow.id, false);
      else setSelected(selectedRow.parent?.id ?? selectedRow.lane);
    },
    nextPane: () => {
      const order: PaneName[] = [...(pinsShown ? (['pins'] as const) : []), 'tree', 'detail'];
      focusPane(order[(order.indexOf(pane) + 1) % order.length]!);
    },
    pane1: () => focusPane('pins'),
    pane2: () => focusPane('tree'),
    pane3: () => focusPane('detail'),
    togglePins: () => {
      setPinsToggled(!pinsToggled);
      if (pinsShown && focus === 'pins') focusPane('tree');
    },
    enter: () => {
      if (pane === 'tree' && selectedRow?.type === 'lane') {
        if (!filter) tree.set(selectedRow.id, !selectedRow.expanded);
      } else if (pane === 'tree' && current) setFocus('detail');
      else if (pane === 'pins' && currentItem) reveal(targetId(currentItem.target), 'tree');
      else if (pane === 'detail' && current) setEditing(currentId(current));
    },
    escape: () => {
      if (filter) {
        setFilter('');
        setFiltering(false);
      } else if (pane !== 'tree') focusPane('tree');
    },

    open: () => {
      const item = itemOrNotice();
      if (item) openLink(currentId(item));
    },
    status: () => {
      const found = ticketOnly('status');
      if (found) setPopup({ type: 'status', id: found.ref.ticket.id });
    },
    statusPrev: () => stepStatus(-1),
    statusNext: () => stepStatus(1),
    tags: () => {
      const found = ticketOnly('tags');
      if (found) setPopup({ type: 'tags', id: found.ref.ticket.id });
    },
    kind: () => {
      const found = ticketOnly('type');
      if (found) setPopup({ type: 'kind', id: found.ref.ticket.id });
    },
    icon: () => {
      const item = itemOrNotice();
      if (item) setPopup({ type: 'icon', id: currentId(item) });
    },
    editNote: () => {
      const item = itemOrNotice();
      if (!item) return;
      setEditing(currentId(item));
      setFocus('detail');
    },
    rename: () => {
      const item = itemOrNotice();
      if (!item) return;
      const target = currentTarget(item);
      prompt('rename', currentTitle(item), (name) =>
        failureText({ type: 'rename', target, name }),
      );
    },
    link: () => {
      const found = ticketOnly('link');
      if (!found) return;
      const ticket = found.ref.ticket.id;
      prompt(
        'link',
        found.ref.ticket.url ?? '',
        (url) => failureText({ type: 'setTicketUrl', ticket, url }),
        {
          placeholder: 'https://…, or empty to remove',
          allowEmpty: true,
        },
      );
    },
    key: () => {
      const found = ticketOnly('key');
      if (!found) return;
      const ticket = found.ref.ticket.id;
      prompt(
        'key',
        found.ref.ticket.key ?? '',
        (key) => failureText({ type: 'setTicketKey', ticket, key }),
        {
          placeholder: 'PAY-214, or empty to remove',
          allowEmpty: true,
        },
      );
    },
    copy: () => {
      const found = ticketOnly('link');
      if (!found) return;
      const url = found.ref.ticket.url;
      if (!url) {
        notify('No link · L adds one');
        return;
      }
      navigator.clipboard.writeText(url).then(
        () => notify('Link copied'),
        () => notify("Couldn't copy the link"),
      );
    },
    pin: () => {
      const item = itemOrNotice();
      if (!item) return;
      const target = currentTarget(item);
      const pinnedNow = pinnedIndex(data, target) !== -1;
      void apply(pinnedNow ? { type: 'unpin', target } : { type: 'pin', target }).then(
        (failure) => {
          if (!failure) notify(pinnedNow ? 'Unpinned' : 'Pinned');
        },
      );
    },
    move: () => {
      const item = itemOrNotice();
      if (item) setPopup({ type: 'move', id: currentId(item) });
    },
    delete: () => {
      const found = itemOrNotice();
      if (!found) return;
      if (found.kind === 'ticket') {
        const { ticket } = found.ref;
        const count = countDescendants(ticket);
        const name = ticket.key ?? ticket.title;
        const extra = count > 0 ? ` and ${count} sub-ticket${count === 1 ? '' : 's'}` : '';
        setPopup({
          type: 'confirm',
          message: `Delete ${name}${extra}?`,
          onConfirm: () => {
            setPopup(null);
            remove(found);
          },
        });
      } else {
        setPopup({
          type: 'confirm',
          message: `Delete ${found.note.title}?`,
          onConfirm: () => {
            setPopup(null);
            remove(found);
          },
        });
      }
    },

    add: () => {
      if (onLane) addTicket({ profile: profile.id }, 'new ticket', selectedRow.status?.id ?? null);
      else if (current?.kind === 'note') addNote(current.profile.id);
      else if (current?.kind === 'ticket')
        current.ref.parent
          ? addTicket({ ticket: current.ref.parent.id }, 'new ticket', null)
          : addTicket(
              { profile: current.profile.id },
              'new ticket',
              laneStatus(data, current.ref.ticket),
            );
      else addTicket({ profile: profile.id }, 'new ticket', null);
    },
    addChild: () => {
      if (onLane) {
        notify('Select a ticket to add a sub-ticket');
        return;
      }
      const found = ticketOnly('sub-tickets');
      if (!found) return;
      const { ticket } = found.ref;
      if (!defaultChildKind(ticket.kind)) {
        notify(`A ${kindInfo(ticket.kind).kind} can't hold sub-tickets`);
        return;
      }
      addTicket({ ticket: ticket.id }, 'new sub-ticket', null);
    },
    newStatus: () => newStatus(current?.kind === 'ticket' ? current.ref.ticket.id : null),
    newNote: () => addNote(current?.profile.id ?? profile.id),
    undo: () => void workspace.undo(),

    filter: () => {
      setFocus('tree');
      setFiltering(true);
    },
    palette: () => setPopup({ type: 'palette' }),
    prevProfile: () => cycleProfile(-1),
    nextProfile: () => cycleProfile(1),
    settings: () => openSettings(),
    help: () => setPopup({ type: 'help' }),
  };

  const overlayOpen =
    popup !== null || settings !== null || importPath !== undefined || snapshot.needsDataFile;
  useKeymap({ pane, enabled: !overlayOpen && !filtering, handlers });
  useGlobalPaletteShortcut(() => setPopup({ type: 'palette' }));

  // ---- popups -------------------------------------------------------------

  const close = () => setPopup(null);

  const renderPopup = () => {
    if (!popup) return null;
    switch (popup.type) {
      case 'status': {
        const found = findTicket(data, popup.id);
        return (
          found && (
            <StatusPopup
              workspace={data}
              ticket={found.ticket}
              onClose={close}
              onPick={(status) => {
                close();
                setStatus(popup.id, status);
              }}
              onNew={() => {
                close();
                newStatus(popup.id);
              }}
            />
          )
        );
      }
      case 'tags': {
        const found = findTicket(data, popup.id);
        return (
          found && (
            <TagsPopup
              workspace={data}
              ticket={found.ticket}
              onClose={close}
              onToggle={(tag, on) =>
                void apply({ type: 'setTicketTag', ticket: popup.id, tag, on })
              }
              onNew={() =>
                prompt(
                  'new tag',
                  '',
                  (name) =>
                    failureText({
                      type: 'addTag',
                      id: crypto.randomUUID(),
                      name,
                      color: nextTagColor(data),
                      ticket: popup.id,
                    }),
                  {
                    then: popup,
                  },
                )
              }
            />
          )
        );
      }
      case 'kind': {
        const found = findTicket(data, popup.id);
        return (
          found && (
            <KindPopup
              ticket={found.ticket}
              hasParent={found.parent !== undefined}
              parentKind={found.parent?.kind}
              onClose={close}
              onPick={(kind) => {
                close();
                void apply({ type: 'setTicketKind', ticket: popup.id, kind });
              }}
            />
          )
        );
      }
      case 'icon': {
        const target = currentTargetFor(popup.id);
        const icon = findTicket(data, popup.id)?.ticket.icon ?? findNote(data, popup.id)?.note.icon;
        return (
          target && (
            <IconPicker
              icon={icon}
              onClose={close}
              onChange={(next) => void apply({ type: 'setIcon', target, icon: next })}
            />
          )
        );
      }
      case 'move': {
        const ticket = findTicket(data, popup.id);
        const note = findNote(data, popup.id);
        const item = ticket
          ? ({ kind: 'ticket', ticket: ticket.ticket } as const)
          : note
            ? ({ kind: 'note', note: note.note } as const)
            : null;
        return (
          item && (
            <MovePopup
              workspace={data}
              item={item}
              onClose={close}
              onPick={(place) => {
                close();
                void move(popup.id, place);
              }}
            />
          )
        );
      }
      case 'prompt':
        return (
          <PromptPopup
            title={popup.title}
            initial={popup.initial}
            allowEmpty={popup.allowEmpty}
            onSubmit={popup.onSubmit}
            onClose={close}
            {...(popup.placeholder ? { placeholder: popup.placeholder } : {})}
          />
        );
      case 'confirm':
        return <ConfirmPopup message={popup.message} onConfirm={popup.onConfirm} onClose={close} />;
      case 'help':
        return <HelpPopup onClose={close} />;
      case 'palette':
        return (
          <Palette
            snapshot={snapshot}
            profileId={profile.id}
            onClose={close}
            onCommand={(id) => handlers[id]?.()}
            onJump={(id) => reveal(id, 'tree')}
          />
        );
    }
  };

  const currentTargetFor = (id: string) => {
    const found = resolveCurrent(data, id);
    return found ? currentTarget(found) : null;
  };

  const move = async (id: string, place: TicketPlace) => {
    const ticket = findTicket(data, id);
    const note = findNote(data, id);
    if (note) {
      const to = 'profile' in place ? findProfile(data, place.profile) : undefined;
      if (!to) return;
      const index = to.notes.length - (to.id === note.profile.id ? 1 : 0);
      const failure = await apply({
        type: 'moveNote',
        note: id,
        profile: to.id,
        index,
      });
      if (failure) notify(failure.message);
      else setProfileId(to.id);
      return;
    }
    if (!ticket) return;
    const container =
      'profile' in place
        ? findProfile(data, place.profile)?.tickets
        : findTicket(data, place.ticket)?.ticket.children;
    const sameContainer = container?.some((candidate) => candidate.id === id) ?? false;
    const index = (container?.length ?? 0) - (sameContainer ? 1 : 0);
    const failure = await apply({
      type: 'moveTicket',
      ticket: id,
      place,
      index,
    });
    if (failure) {
      notify(failure.message);
      return;
    }
    const destination = findProfile(data, dataPlace(place));
    if (!destination) return;
    setProfileId(destination.id);
    setFilter('');
    setSelected(id);
    if ('profile' in place)
      tree.set(laneId(destination.id, laneStatus(data, ticket.ticket)), true);
    if ('ticket' in place)
      for (const open of [...(ancestorsOf(destination, place.ticket) ?? []), place.ticket])
        tree.set(open, true);
    notify('Moved');
  };

  // ---- layout -------------------------------------------------------------

  const detailTitle = current
    ? current.kind === 'ticket'
      ? (current.ref.ticket.key ?? 'ticket')
      : 'note'
    : 'detail';
  const fileName = snapshot.dataPath.split(/[\\/]/).pop() ?? 'workspace.json';
  const fileState = workspace.error
    ? workspace.error.code === 'conflict'
      ? 'conflict'
      : 'not saved'
    : 'saved';
  const showTree = !narrow || pane !== 'detail';
  const showDetail = !narrow || pane === 'detail';

  return (
    <div className="app" data-narrow={narrow}>
      <Header
        profiles={data.profiles}
        active={profile.id}
        onSelect={(id) => {
          setProfileId(id);
          setSelected(null);
          setFilter('');
        }}
        fileStatus={`${fileName} · ${fileState}`}
      />
      {workspace.error && (
        <Banner
          error={workspace.error}
          onReload={workspace.reload}
          onKeepMine={workspace.keepMine}
          onDismiss={workspace.dismissError}
        />
      )}
      {snapshot.legacyBackup && (
        <div className="banner" role="status">
          <ArchiveRestore className="icon" aria-hidden="true" />
          <span className="banner__text">
            Your groups and folders from the previous version are saved aside, ready to import.
          </span>
          <button type="button" className="button" onClick={() => setImportPath(null)}>
            Import them
          </button>
          <button type="button" className="button" onClick={() => void workspace.dismissImport()}>
            Not now
          </button>
        </div>
      )}
      <div className="body">
        {showTree && (
          <div className="column column--left">
            {pinsShown && (
              <Pane
                number={1}
                title="pinned"
                focused={pane === 'pins'}
                onFocus={() => focusPane('pins')}
                className="pane--pins"
              >
                <PinsPane
                  items={pinned}
                  statusColumn={statusWidth(data)}
                  selected={pinCursor}
                  focused={pane === 'pins'}
                  onSelect={(index) => {
                    setPinIndex(index);
                    focusPane('pins');
                  }}
                  onOpen={(index) => reveal(targetId(pinned[index]!.target), 'tree')}
                />
              </Pane>
            )}
            <Pane
              number={2}
              title={`${profile.name} · ${total}`}
              focused={pane === 'tree'}
              onFocus={() => focusPane('tree')}
              className="pane--tree"
            >
              <TreePane
                workspace={data}
                rows={rows}
                selectedId={selectedRow?.id ?? null}
                focused={pane === 'tree'}
                empty={
                  filter
                    ? `Nothing matches "${filter}"`
                    : ticketCount === 0 && profile.notes.length === 0
                      ? 'No tickets yet · a adds one'
                      : 'Nothing here'
                }
                onSelect={(id) => {
                  setSelected(id);
                  focusPane('tree');
                }}
                onOpen={(id) => openLink(id)}
                onToggle={(id) => {
                  if (!filter) tree.set(id, !tree.isExpanded(id, true));
                }}
              />
            </Pane>
          </div>
        )}
        {showDetail && (
          <Pane
            number={3}
            title={detailTitle}
            focused={pane === 'detail'}
            onFocus={() => focusPane('detail')}
            className="pane--detail"
            bodyRef={detailBody}
          >
            {current ? (
              <DetailPane
                key={currentId(current)}
                snapshot={snapshot}
                current={current}
                editing={editing === currentId(current)}
                apply={apply}
                onEdit={() => {
                  setEditing(currentId(current));
                  setFocus('detail');
                }}
                onStopEditing={() => setEditing(null)}
                onSelect={(id) => reveal(id, null)}
                onStatus={() =>
                  current.kind === 'ticket' && setPopup({ type: 'status', id: currentId(current) })
                }
                onTags={() =>
                  current.kind === 'ticket' && setPopup({ type: 'tags', id: currentId(current) })
                }
                onOpenLink={() => openLink(currentId(current))}
                onOpenUrl={(owner, url) => void workspace.openUrl(owner, url)}
                onConfigureProfile={(owner) => openSettings({ profile: owner })}
              />
            ) : (
              <p className="pane__empty">Nothing selected</p>
            )}
          </Pane>
        )}
      </div>
      <Footer
        pane={pane}
        onLane={onLane}
        columns={columns}
        onRun={(id) => {
          if (findEntry(id)) handlers[id]?.();
        }}
        filter={filter}
        filtering={filtering}
        onFilterChange={(text) => {
          setFilter(text);
          setSelected(null);
        }}
        onFilterKeep={() => setFiltering(false)}
        onFilterClear={() => {
          setFilter('');
          setFiltering(false);
        }}
        notice={workspace.notices.at(-1)}
        onNoticeDone={workspace.dismissNotice}
      />
      {renderPopup()}
      {settings && (
        <Settings
          snapshot={snapshot}
          apply={apply}
          inspectDataFolder={workspace.inspectDataFolder}
          relocate={workspace.relocate}
          onRevealDataFile={() => void workspace.revealDataFile()}
          focusProfile={settings.profile}
          focusStatuses={settings.statuses}
          focusTags={settings.tags}
          onImport={setImportPath}
          onNotify={notify}
          theme={theme}
          onTheme={onTheme}
          onClose={() => setSettings(null)}
        />
      )}
      <ImportWizard
        path={importPath}
        onClose={() => setImportPath(undefined)}
        previewImport={workspace.previewImport}
        importLegacy={workspace.importLegacy}
      />
      {snapshot.needsDataFile && (
        <DataFileDialog defaultPath={snapshot.dataPath} choose={workspace.chooseDataFile} />
      )}
    </div>
  );
}

function countAll(tickets: { children?: unknown[] | undefined }[]): number {
  return tickets.reduce(
    (sum, ticket) => sum + 1 + countAll((ticket.children ?? []) as typeof tickets),
    0,
  );
}
