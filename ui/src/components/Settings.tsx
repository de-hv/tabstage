import { open } from '@tauri-apps/plugin-dialog';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import type {
  AppError,
  Color,
  Command,
  DataFileInfo,
  DataLocationKind,
  Relocate,
  Snapshot,
} from '../api/types';
import { findBrowser, profileView } from '../lib/browsers';
import {
  SETTINGS_KEYMAP,
  SETTINGS_SECTIONS,
  type SectionId,
  type SettingsScope,
  eventKey,
  fitHints,
  settingsEntryFor,
  settingsFooterFor,
  showKeys,
} from '../lib/keymap';
import {
  PROFILE_COLOR_NAMES,
  isCustomColor,
  parseHexColor,
  profileColor,
} from '../lib/profileColors';
import { allTickets, nextStatusColor, sortedTags } from '../lib/workspace';
import { useColumns } from '../state/useColumns';
import { THEMES, THEME_LABELS, type Theme } from '../state/useTheme';
import { ConfirmPopup, type ListItem, ListPopup, Popup, PromptPopup } from './Popup';

/** Cells the panel is at most wide; its CSS width is the same. */
const PANEL_COLUMNS = 100;
/** Cells of the footer's own padding. */
const FOOTER_PADDING = 2;
/** Item of the browser list that clears the choice. */
const SYSTEM = 'system';
const CUSTOM = 'custom';

interface Props {
  snapshot: Snapshot;
  apply: (command: Command) => Promise<AppError | null>;
  inspectDataFolder: (folder: string) => Promise<DataFileInfo | null>;
  relocate: (folder: string, mode: Relocate) => Promise<void>;
  onRevealDataFile: () => void;
  /** Profile whose browser the user wants to choose: opens on the profiles. */
  focusProfile: string | null;
  /** Opens on the statuses, e.g. from "Edit statuses…". */
  focusStatuses: boolean;
  /** Opens on the tags, e.g. from "Edit tags…". */
  focusTags: boolean;
  /** Opens the import assistant for a file from before tickets. */
  onImport: (path: string) => void;
  /** Shows a short notice, e.g. why a change was refused. */
  onNotify: (text: string) => void;
  theme: Theme;
  onTheme: (theme: Theme) => void;
  onClose: () => void;
}

type PopupState =
  | {
      type: 'prompt';
      title: string;
      initial: string;
      placeholder: string;
      onSubmit: (value: string) => Promise<string | null>;
    }
  | { type: 'confirm'; message: string; onConfirm: () => void }
  | {
      type: 'list';
      title: string;
      items: ListItem[];
      initial: number;
      hint: string;
      onChoose: (id: string) => void;
    }
  | { type: 'help' };

interface Row {
  id: string;
  label: ReactNode;
  detail: ReactNode;
  /** Data and import rows are buttons too, so a click runs them. */
  button: boolean;
}

type EditableId = 'statuses' | 'tags' | 'profiles';

interface Named {
  id: string;
  name: string;
  color: Color;
}

const SECTION_INDEX = (id: SectionId) =>
  SETTINGS_SECTIONS.findIndex((section) => section.id === id);

const clamp = (value: number, length: number) => Math.max(0, Math.min(length - 1, value));

const plural = (count: number, one: string, many: string) =>
  `${count} ${count === 1 ? one : many}`;

const dot = (color: Color, text: string) => (
  <span style={{ color: profileColor(color) }}>● {text}</span>
);

export function Settings({
  snapshot,
  apply,
  inspectDataFolder,
  relocate,
  onRevealDataFile,
  focusProfile,
  focusStatuses,
  focusTags,
  onImport,
  onNotify,
  theme,
  onTheme,
  onClose,
}: Props) {
  const { workspace } = snapshot;
  const columns = useColumns();
  const panel = useRef<HTMLDivElement>(null);
  const startsInContent = focusStatuses || focusTags || focusProfile !== null;
  const [section, setSection] = useState<SectionId>(
    focusStatuses ? 'statuses' : focusTags ? 'tags' : focusProfile !== null ? 'profiles' : 'theme',
  );
  const [inContent, setInContent] = useState(startsInContent);
  const [cursor, setCursor] = useState<Record<SectionId, number>>(() => ({
    theme: Math.max(0, THEMES.indexOf(theme)),
    statuses: 0,
    tags: 0,
    profiles: Math.max(
      0,
      workspace.profiles.findIndex((profile) => profile.id === focusProfile),
    ),
    data: 0,
    import: 0,
  }));
  const [popup, setPopup] = useState<PopupState | null>(null);
  /** A row just added: once it shows up, it is moved after the selected row and selected. */
  const placing = useRef<{ section: EditableId; name: string; index: number } | null>(null);

  const lists: Record<EditableId, Named[]> = {
    statuses: workspace.statuses,
    tags: sortedTags(workspace),
    profiles: workspace.profiles,
  };
  const tickets = allTickets(workspace);

  const send = async (command: Command) => {
    const failure = await apply(command);
    if (failure) onNotify(failure.message);
  };

  const rowsOf = (id: SectionId): Row[] => {
    const row = (key: string, label: ReactNode, detail: ReactNode = null, button = false): Row => ({
      id: key,
      label,
      detail,
      button,
    });
    switch (id) {
      case 'theme':
        return THEMES.map((name) =>
          row(
            name,
            <>
              <span className="settings__mark" aria-label={name === theme ? 'current' : undefined}>
                {name === theme ? '●' : ''}
              </span>
              {THEME_LABELS[name]}
            </>,
          ),
        );
      case 'statuses':
        return lists.statuses.map((status) =>
          row(
            status.id,
            dot(status.color, status.name),
            plural(
              tickets.filter(({ ticket }) => ticket.status === status.id).length,
              'ticket',
              'tickets',
            ),
          ),
        );
      case 'tags':
        return lists.tags.map((tag) =>
          row(
            tag.id,
            dot(tag.color, tag.name),
            plural(
              tickets.filter(({ ticket }) => ticket.tags?.includes(tag.id)).length,
              'ticket',
              'tickets',
            ),
          ),
        );
      case 'profiles':
        return workspace.profiles.map((profile) => {
          const view = profileView(snapshot, profile.id);
          const bound = view?.binding?.browser;
          return row(
            profile.id,
            <>
              {dot(profile.color, profile.name)}{' '}
              <span className="dim">
                · {bound ? (findBrowser(snapshot, bound)?.name ?? bound) : 'System browser'}
              </span>
              {view?.isFallback && (
                <span className="settings__warning"> · not installed here</span>
              )}
            </>,
          );
        });
      case 'data':
        return [
          row('reveal', isMac() ? 'Show in Finder' : 'Show in folder', null, true),
          row('move', 'Move to another folder…', null, true),
        ];
      case 'import':
        return [row('choose', 'Choose a data file…', null, true)];
    }
  };

  const rows = rowsOf(section);
  const at = clamp(cursor[section], rows.length);
  const scope: SettingsScope = inContent ? section : 'sections';

  const select = (id: SectionId, index: number) => setCursor((all) => ({ ...all, [id]: index }));
  const go = (id: SectionId, focusContent: boolean) => {
    setSection(id);
    setInContent(focusContent);
  };

  // ---- popups ---------------------------------------------------------------

  const closePopup = () => setPopup(null);

  const ask = (
    title: string,
    initial: string,
    placeholder: string,
    submit: (value: string) => Promise<AppError | null>,
  ) =>
    setPopup({
      type: 'prompt',
      title,
      initial,
      placeholder,
      onSubmit: async (value) => {
        if (value !== initial) {
          const failure = await submit(value);
          if (failure) return failure.message;
        }
        setPopup(null);
        return null;
      },
    });

  const confirm = (message: string, onConfirm: () => void) =>
    setPopup({ type: 'confirm', message, onConfirm });

  const pick = (
    title: string,
    items: ListItem[],
    hint: string,
    onChoose: (id: string) => void,
  ) =>
    setPopup({
      type: 'list',
      title,
      items,
      initial: Math.max(
        0,
        items.findIndex((item) => item.current),
      ),
      hint,
      onChoose: (id) => {
        setPopup(null);
        onChoose(id);
      },
    });

  const chooseColor = (title: string, current: Color, onPick: (color: Color) => void) =>
    pick(
      title,
      [
        ...PROFILE_COLOR_NAMES.map((name, index) => ({
          id: String(index),
          key: index < 9 ? String(index + 1) : undefined,
          current: index === current,
          label: dot(index, name),
        })),
        { id: CUSTOM, key: '#', current: isCustomColor(current), label: 'Custom color…' },
      ],
      'j/k move · 1–9 set · # custom · Esc close',
      (id) => {
        if (id !== CUSTOM) {
          if (Number(id) !== current) onPick(Number(id));
          return;
        }
        setPopup({
          type: 'prompt',
          title: 'custom color',
          initial: isCustomColor(current) ? current : '',
          placeholder: '#ff6a3d',
          onSubmit: async (value) => {
            const hex = parseHexColor(value);
            if (!hex) return 'Enter a color like #ff6a3d';
            setPopup(null);
            if (hex !== current) onPick(hex);
            return null;
          },
        });
      },
    );

  // ---- data file ------------------------------------------------------------

  const chooseFolder = async () => {
    const folder = await open({ directory: true, title: 'Folder for Tabstage data' });
    if (typeof folder !== 'string') return;
    const info = await inspectDataFolder(folder);
    if (!info) return;
    if (!info.exists) {
      await relocate(folder, 'useExisting');
      return;
    }
    pick(
      'That folder already has Tabstage data',
      [
        {
          id: 'useExisting',
          key: '1',
          label: `Use that data · ${plural(info.tickets, 'ticket', 'tickets')}, ${plural(
            info.notes,
            'note',
            'notes',
          )}`,
        },
        { id: 'replaceWithMine', key: '2', label: 'Replace with my current data' },
        { id: 'cancel', key: '3', label: 'Cancel' },
      ],
      '1–3 choose · Esc cancels',
      (id) => {
        if (id !== 'cancel') void relocate(folder, id as Relocate);
      },
    );
  };

  const chooseImport = async () => {
    const file = await open({
      title: 'Tabstage data file to import',
      filters: [{ name: 'Tabstage data', extensions: ['json'] }],
    });
    if (typeof file !== 'string') return;
    // The assistant is a window of its own, so Settings makes way for it.
    onClose();
    onImport(file);
  };

  // ---- row actions ----------------------------------------------------------

  const place = (id: EditableId, name: string) => {
    placing.current = { section: id, name, index: at + 1 };
  };

  const nextTagColor = () => {
    const used = new Set((workspace.tags ?? []).map((tag) => tag.color));
    return (
      [12, 3, 16, 8, 18, 1, 6, 10, 14, 19].find((color) => !used.has(color)) ??
      (workspace.tags ?? []).length % 20
    );
  };

  const renameCurrent = () => {
    if (section === 'statuses') {
      const status = workspace.statuses[at];
      if (status)
        ask('rename status', status.name, '', (name) =>
          apply({ type: 'renameStatus', status: status.id, name }),
        );
    } else if (section === 'tags') {
      const tag = lists.tags[at];
      if (tag)
        ask('rename tag', tag.name, '', (name) => apply({ type: 'renameTag', tag: tag.id, name }));
    } else if (section === 'profiles') {
      const profile = workspace.profiles[at];
      if (profile)
        ask('rename profile', profile.name, '', (name) =>
          apply({ type: 'renameProfile', profile: profile.id, name }),
        );
    }
  };

  const addAfter = () => {
    if (section === 'statuses') {
      ask('new status', '', 'New status, for example In review', (name) => {
        place('statuses', name);
        return apply({ type: 'addStatus', name, color: nextStatusColor(workspace) });
      });
    } else if (section === 'tags') {
      ask('new tag', '', 'New tag, for example frontend', (name) => {
        place('tags', name);
        return apply({ type: 'addTag', id: crypto.randomUUID(), name, color: nextTagColor() });
      });
    } else if (section === 'profiles') {
      ask('new profile', '', 'New profile, for example Client X', (name) => {
        place('profiles', name);
        return apply({ type: 'addProfile', name });
      });
    }
  };

  const deleteCurrent = () => {
    if (section === 'statuses') {
      const status = workspace.statuses[at];
      if (!status) return;
      const used = tickets.filter(({ ticket }) => ticket.status === status.id).length;
      confirm(
        `Delete the “${status.name}” status? ${
          used === 0 ? 'No ticket has it.' : `${plural(used, 'ticket has', 'tickets have')} it.`
        } They stay, with no status.`,
        () => void send({ type: 'removeStatus', status: status.id }),
      );
    } else if (section === 'tags') {
      const tag = lists.tags[at];
      if (!tag) return;
      const used = tickets.filter(({ ticket }) => ticket.tags?.includes(tag.id)).length;
      confirm(
        `Delete the “${tag.name}” tag? ${
          used === 0 ? 'No ticket has it.' : `${plural(used, 'ticket has', 'tickets have')} it.`
        } They keep everything else.`,
        () => void send({ type: 'removeTag', tag: tag.id }),
      );
    } else if (section === 'profiles') {
      const profile = workspace.profiles[at];
      if (!profile) return;
      const others = workspace.profiles.filter((other) => other.id !== profile.id);
      if (others.length === 0) {
        onNotify('Keep at least one profile');
        return;
      }
      pick(
        `Delete “${profile.name}”: move its items to`,
        others.map((other, index) => ({
          id: other.id,
          key: index < 9 ? String(index + 1) : undefined,
          label: other.name,
        })),
        '1–9 delete and move · Esc cancel',
        (moveItemsTo) => void send({ type: 'removeProfile', profile: profile.id, moveItemsTo }),
      );
    }
  };

  const reorder = (delta: number) => {
    const target = at + delta;
    if (target < 0 || target >= rows.length) return;
    if (section === 'statuses') {
      const status = workspace.statuses[at];
      if (status) void send({ type: 'moveStatus', status: status.id, index: target });
    } else if (section === 'profiles') {
      const profile = workspace.profiles[at];
      if (profile) void send({ type: 'moveProfile', profile: profile.id, index: target });
    } else return;
    select(section, target);
  };

  const recolorCurrent = () => {
    if (section === 'statuses') {
      const status = workspace.statuses[at];
      if (status)
        chooseColor(`color of ${status.name}`, status.color, (color) =>
          void send({ type: 'setStatusColor', status: status.id, color }),
        );
    } else if (section === 'tags') {
      const tag = lists.tags[at];
      if (tag)
        chooseColor(`color of ${tag.name}`, tag.color, (color) =>
          void send({ type: 'setTagColor', tag: tag.id, color }),
        );
    } else if (section === 'profiles') {
      const profile = workspace.profiles[at];
      if (profile)
        chooseColor(`color of ${profile.name}`, profile.color, (color) =>
          void send({ type: 'setProfileColor', profile: profile.id, color }),
        );
    }
  };

  const chooseBrowser = () => {
    const profile = workspace.profiles[at];
    if (!profile) return;
    const view = profileView(snapshot, profile.id);
    const bound = view?.binding?.browser ?? SYSTEM;
    const system = findBrowser(snapshot, snapshot.systemBrowser)?.name ?? 'none found';
    pick(
      `browser for ${profile.name}`,
      [
        { id: SYSTEM, key: '0', label: `System browser (${system})`, current: bound === SYSTEM },
        ...snapshot.browsers.map((browser, index) => ({
          id: browser.id,
          key: index < 9 ? String(index + 1) : undefined,
          label: browser.name,
          current: browser.id === bound,
        })),
      ],
      'j/k move · 1–9 set · 0 system · Esc close',
      (browser) =>
        void send({
          type: 'bindProfile',
          profile: profile.id,
          browser: browser === SYSTEM ? null : browser,
        }),
    );
  };

  const runRow = () => {
    const id = rows[at]?.id;
    if (id === 'reveal') onRevealDataFile();
    else if (id === 'move') void chooseFolder();
    else if (id === 'choose') void chooseImport();
  };

  const stepSection = (delta: number) =>
    go(
      SETTINGS_SECTIONS[clamp(SECTION_INDEX(section) + delta, SETTINGS_SECTIONS.length)]!.id,
      false,
    );

  const handlers: Record<string, (key: string) => void> = {
    down: () => (inContent ? select(section, clamp(at + 1, rows.length)) : stepSection(1)),
    up: () => (inContent ? select(section, clamp(at - 1, rows.length)) : stepSection(-1)),
    first: () => (inContent ? select(section, 0) : go(SETTINGS_SECTIONS[0].id, false)),
    last: () =>
      inContent
        ? select(section, clamp(rows.length - 1, rows.length))
        : go(SETTINGS_SECTIONS[SETTINGS_SECTIONS.length - 1]!.id, false),
    jump: (key) => go(SETTINGS_SECTIONS[Number(key) - 1]!.id, true),
    open: () => setInContent(true),
    back: () => setInContent(false),
    close: onClose,
    apply: () => {
      const next = THEMES[at];
      if (next) onTheme(next);
    },
    rename: renameCurrent,
    add: addAfter,
    delete: deleteCurrent,
    moveDown: () => reorder(1),
    moveUp: () => reorder(-1),
    color: recolorCurrent,
    browser: chooseBrowser,
    reveal: onRevealDataFile,
    move: () => void chooseFolder(),
    run: runRow,
    choose: () => void chooseImport(),
    help: () => setPopup({ type: 'help' }),
  };

  // ---- keys -----------------------------------------------------------------

  const latest = useRef({ popup, scope, handlers });
  latest.current = { popup, scope, handlers };

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // Focus stays where it is, even in a popup's text field.
      if (event.key === 'Tab') {
        event.preventDefault();
        return;
      }
      const current = latest.current;
      if (current.popup || event.defaultPrevented) return;
      const key = eventKey(event);
      const entry = key ? settingsEntryFor(key, current.scope) : undefined;
      if (!key || !entry) return;
      event.preventDefault();
      current.handlers[entry.id]?.(key);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  useEffect(() => {
    if (!popup) panel.current?.focus();
  }, [popup]);

  useEffect(() => {
    const target = placing.current;
    if (!target) return;
    const list = lists[target.section];
    const found = list.map((item) => item.name).lastIndexOf(target.name);
    if (found < 0) return;
    placing.current = null;
    const index = target.section === 'tags' ? found : Math.min(target.index, found);
    const added = list[found];
    if (added && index < found) {
      void send(
        target.section === 'statuses'
          ? { type: 'moveStatus', status: added.id, index }
          : { type: 'moveProfile', profile: added.id, index },
      );
    }
    select(target.section, index);
  }, [workspace]);

  // ---- layout ---------------------------------------------------------------

  const hints = fitHints(
    settingsFooterFor(scope),
    Math.min(PANEL_COLUMNS, Math.floor(columns * 0.96)) - FOOTER_PADDING,
  );
  const active = SETTINGS_SECTIONS[SECTION_INDEX(section)]!;
  const data = snapshot.dataLocation.kind;

  return (
    <>
      <div className="settings__backdrop" onMouseDown={onClose} />
      <div
        ref={panel}
        className="settings"
        role="dialog"
        aria-label="settings"
        tabIndex={-1}
      >
        <div className="settings__panes">
          <fieldset
            className="pane settings__pane settings__pane--sections"
            data-focused={!inContent}
          >
            <legend className="pane__title">sections</legend>
            <div className="pane__body">
              <ul className="settings__list" role="listbox" aria-label="Sections">
                {SETTINGS_SECTIONS.map((entry, index) => (
                  <li
                    key={entry.id}
                    role="option"
                    aria-selected={entry.id === section}
                    className="row"
                    data-selected={entry.id === section}
                    data-focused={!inContent}
                    onClick={() => go(entry.id, false)}
                    onDoubleClick={() => go(entry.id, true)}
                  >
                    <span className="row__key">{index + 1}</span>
                    <span className="row__title">{entry.title}</span>
                  </li>
                ))}
              </ul>
            </div>
          </fieldset>
          <fieldset
            className="pane settings__pane settings__pane--content"
            data-focused={inContent}
          >
            <legend className="pane__title">{active.title.toLowerCase()}</legend>
            <div className="pane__body">
              <SectionNote section={section} snapshot={snapshot} dataKind={data} />
              {rows.length === 0 ? (
                <p className="pane__empty">
                  {section === 'tags' ? 'No tags yet · a adds one' : 'Nothing here'}
                </p>
              ) : (
                <ul className="settings__list" role="listbox" aria-label={active.title}>
                  {rows.map((item, index) => (
                    <li
                      key={item.id}
                      role="option"
                      aria-selected={index === at}
                      className="row"
                      data-selected={index === at}
                      data-focused={inContent}
                      onClick={() => {
                        select(section, index);
                        setInContent(true);
                      }}
                      onDoubleClick={() => {
                        select(section, index);
                        const entry = settingsEntryFor('Enter', section);
                        if (entry) handlers[entry.id]?.('Enter');
                      }}
                    >
                      {item.button ? (
                        <button
                          type="button"
                          className="button"
                          tabIndex={-1}
                          onMouseDown={(event) => event.preventDefault()}
                          onClick={(event) => {
                            event.stopPropagation();
                            select(section, index);
                            setInContent(true);
                            handlers[item.id]?.('Enter');
                          }}
                        >
                          {item.label}
                        </button>
                      ) : (
                        <span className="row__title">{item.label}</span>
                      )}
                      {item.detail && <span className="row__count">{item.detail}</span>}
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </fieldset>
        </div>
        <div className="footer settings__footer">
          <div className="footer__hints">
            {hints.map(({ entry, keys, label }) =>
              entry.id === 'jump' ? (
                <span key={entry.id} className="footer__hint">
                  <span className="footer__key">{keys}</span> <span>{label}</span>
                </span>
              ) : (
                <button
                  key={entry.id}
                  type="button"
                  className="footer__hint"
                  tabIndex={-1}
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => handlers[entry.id]?.(entry.keys[0]!)}
                >
                  <span className="footer__key">{keys}</span> <span>{label}</span>
                </button>
              ),
            )}
          </div>
        </div>
      </div>
      {popup?.type === 'prompt' && (
        <PromptPopup
          title={popup.title}
          initial={popup.initial}
          placeholder={popup.placeholder}
          onSubmit={popup.onSubmit}
          onClose={closePopup}
        />
      )}
      {popup?.type === 'confirm' && (
        <ConfirmPopup
          message={popup.message}
          onConfirm={() => {
            closePopup();
            popup.onConfirm();
          }}
          onClose={closePopup}
        />
      )}
      {popup?.type === 'list' && (
        <ListPopup
          title={popup.title}
          items={popup.items}
          initial={popup.initial}
          hint={popup.hint}
          onChoose={popup.onChoose}
          onClose={closePopup}
        />
      )}
      {popup?.type === 'help' && <SettingsHelp onClose={closePopup} />}
    </>
  );
}

const SERVICE: Partial<Record<DataLocationKind, string>> = {
  iCloudDrive: 'iCloud Drive',
  dropbox: 'Dropbox',
  oneDrive: 'OneDrive',
  googleDrive: 'Google Drive',
};

const isMac = () => typeof navigator !== 'undefined' && /Mac/i.test(navigator.userAgent);

/** Keeps both ends of a long path, which carry the meaning. */
function middleEllipsis(text: string, max: number): string {
  if (text.length <= max) return text;
  const keep = max - 1;
  const head = Math.ceil(keep / 2);
  return `${text.slice(0, head)}…${text.slice(text.length - (keep - head))}`;
}

/** What a section is about, above its rows. */
function SectionNote({
  section,
  snapshot,
  dataKind,
}: {
  section: SectionId;
  snapshot: Snapshot;
  dataKind: DataLocationKind;
}) {
  const service = SERVICE[dataKind];
  switch (section) {
    case 'theme':
      return <p className="settings__note">Colors of this computer.</p>;
    case 'statuses':
      return (
        <p className="settings__note">
          The steps tickets move through, shared by every profile. Their order is the order the{' '}
          {'<'} and {'>'} keys step through.
        </p>
      );
    case 'tags':
      return (
        <p className="settings__note">
          Labels for any ticket or sub-ticket, shared by every profile. Listed alphabetically.
        </p>
      );
    case 'profiles':
      return (
        <p className="settings__note">
          Profiles keep personal, work and client tabs apart. Each one opens in the browser you
          choose here.
        </p>
      );
    case 'data':
      return (
        <div className="settings__note" aria-label="Where your data lives">
          <p className={service ? 'settings__warning' : ''}>
            {dataKind === 'appData'
              ? `On this ${isMac() ? 'Mac' : 'computer'}`
              : service
                ? `In ${service}`
                : 'In a folder you chose'}
          </p>
          <p>
            {service
              ? 'Cloud folders are no longer supported. Move the file to a local folder.'
              : 'A local file. Changes save instantly.'}
          </p>
          <p title={snapshot.dataPath}>{middleEllipsis(snapshot.dataPath, 64)}</p>
        </div>
      );
    case 'import':
      return (
        <p className="settings__note">
          Bring in groups, folders and tabs from a Tabstage data file saved before version 0.5,
          such as a copy from another computer. You choose what becomes a status, a ticket or a
          note; nothing here is replaced.
        </p>
      );
  }
}

/** Every Settings key, grouped. */
function SettingsHelp({ onClose }: { onClose: () => void }) {
  const groups = [...new Set(SETTINGS_KEYMAP.map((entry) => entry.group))];
  return (
    <Popup
      title="settings keys"
      onClose={onClose}
      wide
      onKeyDown={(event) => {
        if (event.key === '?') {
          event.preventDefault();
          onClose();
        }
      }}
    >
      <div className="help">
        {groups.map((group) => (
          <section key={group} className="help__group" aria-label={group}>
            <h3 className="help__heading">{group}</h3>
            {SETTINGS_KEYMAP.filter((entry) => entry.group === group).map((entry) => (
              <div key={entry.id} className="help__row">
                <span className="help__label">{entry.label}</span>
                <kbd className="help__keys">{showKeys(entry)}</kbd>
              </div>
            ))}
          </section>
        ))}
      </div>
      <p className="popup__hint">? or Esc closes</p>
    </Popup>
  );
}
