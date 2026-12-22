import * as AlertDialog from '@radix-ui/react-alert-dialog';
import * as Dialog from '@radix-ui/react-dialog';
import * as ToggleGroup from '@radix-ui/react-toggle-group';
import { open } from '@tauri-apps/plugin-dialog';
import { type ReactNode, useState } from 'react';

import type { AppError, Command, DataFileInfo, DataLocationKind, Relocate, Snapshot } from '../api/types';
import type { SettingsSection } from '../state/selection';
import { NOTE_TEXT_DEFAULT, NOTE_TEXT_MAX, NOTE_TEXT_MIN, NOTE_TEXT_STEP, useNoteTextSize } from '../state/useNoteTextSize';
import { THEMES, type Theme } from '../state/useTheme';
import { currentOs } from '../lib/shortcuts';
import { Caps } from './Caps';
import { ProfilesEditor } from './ProfilesEditor';
import { OsBadge, ShortcutsList } from './ShortcutsList';
import { StatusEditor } from './StatusEditor';
import { TagEditor } from './TagEditor';

interface Props {
  snapshot: Snapshot;
  apply: (command: Command) => Promise<AppError | null>;
  inspectDataFolder: (folder: string) => Promise<DataFileInfo | null>;
  relocate: (folder: string, mode: Relocate) => Promise<void>;
  onRevealDataFile: () => void;
  /** The section to start in. */
  section: SettingsSection;
  /** Profile whose browser the user wants to choose. */
  focusProfile: string | null;
  /** Opens the import assistant for a file from before tickets. */
  onImport: (path: string) => void;
  theme: Theme;
  onThemeChange: (theme: Theme) => void;
  onClose: () => void;
  /** The section shown changed. */
  onSectionChange: (section: SettingsSection) => void;
}

interface Pending {
  folder: string;
  info: DataFileInfo;
}

const SECTIONS: { id: SettingsSection; label: string }[] = [
  { id: 'general', label: 'General' },
  { id: 'statuses', label: 'Statuses' },
  { id: 'tags', label: 'Tags' },
  { id: 'profiles', label: 'Profiles' },
  { id: 'data', label: 'Data' },
  { id: 'import', label: 'Import' },
  { id: 'shortcuts', label: 'Shortcuts' },
];

const THEME_LABELS: Record<Theme, string> = { dark: 'Dark', light: 'Light', system: 'System' };

/** Settings as a panel over the window: a list of sections on the left, the chosen one on the right. */
export function Settings({
  snapshot,
  apply,
  inspectDataFolder,
  relocate,
  onRevealDataFile,
  section: initialSection,
  focusProfile,
  onImport,
  theme,
  onThemeChange,
  onClose,
  onSectionChange,
}: Props) {
  const [section, setSection] = useState(initialSection);
  const [pending, setPending] = useState<Pending | null>(null);
  const os = currentOs();

  const chooseImport = async () => {
    const file = await open({ title: 'Tabstage data file to import', filters: [{ name: 'Tabstage data', extensions: ['json'] }] });
    if (typeof file === 'string') {
      onClose();
      onImport(file);
    }
  };

  const chooseFolder = async () => {
    const folder = await open({ directory: true, title: 'Folder for Tabstage data' });
    if (typeof folder !== 'string') return;
    const info = await inspectDataFolder(folder);
    if (!info) return;
    if (info.exists) setPending({ folder, info });
    else await relocate(folder, 'useExisting');
  };

  return (
    <Dialog.Root open onOpenChange={(isOpen) => !isOpen && onClose()}>
      <Dialog.Portal>
        <Dialog.Overlay className="dialog__overlay" />
        <Dialog.Content className="settings" aria-describedby={undefined}>
          <Dialog.Title className="visually-hidden">Settings</Dialog.Title>
          <nav className="settings__nav" aria-label="Settings sections">
            <p className="settings__nav-title">SETTINGS</p>
            {SECTIONS.map(({ id, label }) => (
              <button
                key={id}
                type="button"
                className="settings__nav-item"
                aria-current={section === id ? 'page' : undefined}
                onClick={() => {
                  setSection(id);
                  onSectionChange(id);
                }}
              >
                {label}
              </button>
            ))}
            <p className="settings__nav-hint">esc to close</p>
          </nav>
          <div className="settings__body">
            {section === 'general' && <General theme={theme} onThemeChange={onThemeChange} />}
            {section === 'statuses' && (
              <Section title="Statuses" help="Shared by every profile. Their order is the order of the sidebar groups.">
                <StatusEditor workspace={snapshot.workspace} apply={apply} />
              </Section>
            )}
            {section === 'tags' && (
              <Section title="Tags" help="Label any ticket or sub-ticket with any number of tags, shared by every profile. They are listed alphabetically.">
                <TagEditor workspace={snapshot.workspace} apply={apply} />
              </Section>
            )}
            {section === 'profiles' && (
              <Section title="Profiles" help="Each profile opens its links in the browser you choose here.">
                <ProfilesEditor snapshot={snapshot} apply={apply} focus={focusProfile} />
              </Section>
            )}
            {section === 'data' && (
              <Section title="Data" help="Everything lives in a single JSON file that you control.">
                <DataLocationCard snapshot={snapshot} onReveal={onRevealDataFile} onMove={() => void chooseFolder()} />
              </Section>
            )}
            {section === 'import' && (
              <Section
                title="Import"
                help="Bring in groups, folders and tabs from a Tabstage data file saved before version 0.5, such as a copy from another computer."
              >
                <div className="dropzone">
                  <b>Choose a legacy file</b>
                  <span>You choose what becomes a status, a ticket or a note; nothing here is replaced.</span>
                  <button type="button" className="button button--accent" onClick={() => void chooseImport()}>
                    Choose a data file…
                  </button>
                </div>
              </Section>
            )}
            {section === 'shortcuts' && (
              <section aria-labelledby="settings-section-title">
                <div className="settings__title-row">
                  <h2 id="settings-section-title" className="settings__heading">
                    Shortcuts
                  </h2>
                  <OsBadge os={os} />
                </div>
                <p className="settings__help">
                  Only your current system is listed. Open this page anywhere with <Caps id="shortcuts" />.
                </p>
                <ShortcutsList os={os} />
              </section>
            )}
          </div>

          <AlertDialog.Root open={pending !== null} onOpenChange={(isOpen) => !isOpen && setPending(null)}>
            <AlertDialog.Portal>
              <AlertDialog.Overlay className="dialog__overlay" />
              <AlertDialog.Content className="dialog">
                <AlertDialog.Title className="dialog__title">That folder already has Tabstage data</AlertDialog.Title>
                <AlertDialog.Description className="dialog__text">
                  It has {pending?.info.tickets} tickets and {pending?.info.notes} notes. Use that data, or replace it with
                  the data you have now.
                </AlertDialog.Description>
                <div className="dialog__actions">
                  <AlertDialog.Cancel className="button">Cancel</AlertDialog.Cancel>
                  <AlertDialog.Action
                    className="button"
                    onClick={() => pending && void relocate(pending.folder, 'replaceWithMine')}
                  >
                    Replace with my current data
                  </AlertDialog.Action>
                  <AlertDialog.Action
                    className="button button--accent"
                    onClick={() => pending && void relocate(pending.folder, 'useExisting')}
                  >
                    Use that data
                  </AlertDialog.Action>
                </div>
              </AlertDialog.Content>
            </AlertDialog.Portal>
          </AlertDialog.Root>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

function Section({ title, help, children }: { title: string; help: string; children: ReactNode }) {
  return (
    <section aria-labelledby="settings-section-title">
      <h2 id="settings-section-title" className="settings__heading">
        {title}
      </h2>
      <p className="settings__help">{help}</p>
      {children}
    </section>
  );
}

function General({ theme, onThemeChange }: { theme: Theme; onThemeChange: (theme: Theme) => void }) {
  const [size, setSize] = useNoteTextSize();
  return (
    <Section title="General" help="Appearance shared by every profile.">
      <div className="setting">
        <div className="setting__label">
          <b>Theme</b>
          <span>Dark is the default.</span>
        </div>
        <ToggleGroup.Root
          type="single"
          className="segmented"
          aria-label="Theme"
          value={theme}
          onValueChange={(next) => next && onThemeChange(next as Theme)}
        >
          {THEMES.map((option) => (
            <ToggleGroup.Item key={option} value={option} className="segmented__item">
              {THEME_LABELS[option]}
            </ToggleGroup.Item>
          ))}
        </ToggleGroup.Root>
      </div>
      <div className="setting">
        <div className="setting__label">
          <b>Text size</b>
          <span>Applies to the note editor and rendered notes.</span>
        </div>
        <div className="stepper" role="group" aria-label="Text size">
          <button type="button" className="button" aria-label="Smaller text" disabled={size <= NOTE_TEXT_MIN} onClick={() => setSize(size - NOTE_TEXT_STEP)}>
            A−
          </button>
          <button type="button" className="stepper__value" aria-label={`Text size ${size}%, reset`} onClick={() => setSize(NOTE_TEXT_DEFAULT)}>
            {size}%
          </button>
          <button type="button" className="button" aria-label="Larger text" disabled={size >= NOTE_TEXT_MAX} onClick={() => setSize(size + NOTE_TEXT_STEP)}>
            A+
          </button>
        </div>
      </div>
    </Section>
  );
}

const SERVICE: Partial<Record<DataLocationKind, string>> = {
  iCloudDrive: 'iCloud Drive',
  dropbox: 'Dropbox',
  oneDrive: 'OneDrive',
  googleDrive: 'Google Drive',
};

const isMac = () => typeof navigator !== 'undefined' && /Mac/i.test(navigator.userAgent);

/** "Where your data lives": plain words first, the path as a detail. */
function DataLocationCard({
  snapshot,
  onReveal,
  onMove,
}: {
  snapshot: Snapshot;
  onReveal: () => void;
  onMove: () => void;
}) {
  const { kind } = snapshot.dataLocation;
  const service = SERVICE[kind];
  const title = kind === 'appData' ? `On this ${isMac() ? 'Mac' : 'computer'}` : service ? `In ${service}` : 'In a folder you chose';
  const detail = service
    ? `Cloud folders are no longer supported. Move the file to a local folder.`
    : 'A local file. Changes save instantly.';

  return (
    <section className="card" aria-labelledby="data-location" data-warning={service ? true : undefined}>
      <p id="data-location" className="card__label">
        Where your data lives
      </p>
      <p className="card__path" title={snapshot.dataPath}>
        {middleEllipsis(snapshot.dataPath, 64)}
      </p>
      <p className="card__meta">
        <b>{title}</b> · {detail}
      </p>
      <div className="card__actions">
        <button type="button" className="button" onClick={onReveal}>
          {isMac() ? 'Show in Finder' : 'Show in folder'}
        </button>
        <button type="button" className="button" onClick={onMove}>
          Move to another folder…
        </button>
      </div>
    </section>
  );
}

/** Keeps both ends of a long path, which carry the meaning. */
function middleEllipsis(text: string, max: number): string {
  if (text.length <= max) return text;
  const keep = max - 1;
  const head = Math.ceil(keep / 2);
  return `${text.slice(0, head)}…${text.slice(text.length - (keep - head))}`;
}
