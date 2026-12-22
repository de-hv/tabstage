import { PanelLeftOpen, Settings } from 'lucide-react';
import type { Profile, Workspace } from '../api/types';
import { pinnedItems, statusCounts } from '../lib/workspace';
import type { Selection } from '../state/selection';
import { useDrop } from './DragDrop';
import { ItemIcon } from './ItemIcon';
import { Monogram } from './ProfileDot';
import { StatusDot } from './StatusPill';
import { Tip } from './Tooltip';
import { shortcutText } from '../lib/shortcuts';

interface Props {
  workspace: Workspace;
  profile: Profile | undefined;
  selection: Selection | null;
  settingsOpen: boolean;
  onSelect: (selection: Selection) => void;
  onSwitchProfile: (profile: string) => void;
  onOpenSettings: () => void;
  onExpand: () => void;
  onExpandToStatus: (status: string | null) => void;
}

const plural = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

/**
 * The collapsed sidebar: the profiles as colored squares, how many tickets
 * the active one has in each status, pinned items as tiles, and Settings.
 */
export function SidebarRail({ workspace, profile, selection, settingsOpen, onSelect, onSwitchProfile, onOpenSettings, onExpand, onExpandToStatus }: Props) {
  const pinned = pinnedItems(workspace);
  const counts = profile ? statusCounts(workspace, profile) : [];
  const isCurrent = (kind: Selection['kind'], id: string) => !settingsOpen && selection?.kind === kind && selection.id === id;

  return (
    <nav className="sidebar sidebar--rail" aria-label="Library">
      <div className="rail__header">
        <Tip label="Expand sidebar" keys={shortcutText('sidebar')} side="right">
          <button type="button" className="rail__status" aria-label="Expand sidebar" onClick={onExpand}>
            <PanelLeftOpen className="icon" aria-hidden="true" />
          </button>
        </Tip>
      </div>
      <div className="rail__group" role="group" aria-label="Profiles">
        {workspace.profiles.map((candidate) => (
          <RailProfile
            key={candidate.id}
            profile={candidate}
            active={candidate.id === profile?.id}
            onSwitch={() => onSwitchProfile(candidate.id)}
          />
        ))}
      </div>
      {counts.length > 0 && <div className="rail__separator" />}
      <div className="rail__group" role="group" aria-label="Statuses">
        {counts.map(({ status, tickets, subTickets }) => {
          const name = status?.name ?? 'No status';
          const detail = [plural(tickets, 'ticket', 'tickets'), ...(subTickets > 0 ? [plural(subTickets, 'sub-ticket', 'sub-tickets')] : [])].join(' · ');
          return (
            <Tip key={status?.id ?? 'none'} label={name} detail={detail} side="right">
              <button
                type="button"
                className="rail__status"
                data-empty={tickets === 0}
                aria-label={`${name}: ${detail}`}
                onClick={() => onExpandToStatus(status?.id ?? null)}
              >
                <StatusDot color={status?.color} />
                {tickets}
              </button>
            </Tip>
          );
        })}
      </div>
      {pinned.length > 0 && <div className="rail__separator" />}
      <div className="rail__group rail__scroll" role="group" aria-label="Pinned">
        {pinned.map((entry) => (
          <Tip key={`${entry.kind}-${entry.item.id}`} label={entry.item.title} side="right">
            <button
              type="button"
              className="rail__tile"
              aria-label={`Pinned: ${entry.item.title}`}
              aria-current={isCurrent(entry.kind, entry.item.id) ? 'page' : undefined}
              onClick={() => onSelect({ kind: entry.kind, id: entry.item.id })}
            >
              <ItemIcon icon={entry.item.icon} kind={entry.kind === 'ticket' ? (entry.item.kind ?? 'ticket') : 'note'} />
            </button>
          </Tip>
        ))}
      </div>
      <div className="rail__footer">
        <Tip label="Settings" keys={shortcutText('settings')} side="right">
          <button
            type="button"
            className="rail__status"
            aria-label="Settings"
            aria-current={settingsOpen ? 'page' : undefined}
            onClick={onOpenSettings}
          >
            <Settings className="icon" aria-hidden="true" />
          </button>
        </Tip>
      </div>
    </nav>
  );
}

function RailProfile({ profile, active, onSwitch }: { profile: Profile; active: boolean; onSwitch: () => void }) {
  const drop = useDrop({ kind: 'profile', profile: profile.id });
  return (
    <Tip label={profile.name} side="right">
      <button
        type="button"
        className="rail__profile"
        data-active={active}
        aria-label={profile.name}
        aria-current={active ? 'true' : undefined}
        onClick={onSwitch}
        {...drop}
      >
        <Monogram profile={profile} size="large" />
      </button>
    </Tip>
  );
}
