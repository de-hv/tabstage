import * as Menu from '@radix-ui/react-dropdown-menu';
import { Check } from 'lucide-react';

import type { Profile, Workspace } from '../api/types';
import { profileSlug, ticketTotals } from '../lib/workspace';
import { Monogram } from './ProfileDot';

interface Props {
  workspace: Workspace;
  /** The profile the sidebar shows; `undefined` when there are none. */
  active: Profile | undefined;
  /** The profile's overview is what the main area shows. */
  isShown: boolean;
  onSwitch: (profile: string) => void;
  onNewProfile: () => void;
  onManageProfiles: () => void;
}

/** `~/northwind ▾` at the top of the sidebar: the one profile the sidebar lists, and a menu to change it. */
export function ProfileSwitcher({ workspace, active, isShown, onSwitch, onNewProfile, onManageProfiles }: Props) {
  const { profiles } = workspace;
  const position = active ? profiles.findIndex((profile) => profile.id === active.id) + 1 : 0;

  return (
    <Menu.Root modal={false}>
      <Menu.Trigger asChild>
        <button
          type="button"
          className="switcher"
          data-current={isShown}
          aria-label={`Profile: ${active?.name ?? 'none'}`}
        >
          {active ? <Monogram profile={active} size="small" /> : <span className="monogram" data-size="small" data-none="true" aria-hidden="true">?</span>}
          <span className="switcher__name">~/{active ? profileSlug(active.name) : ''}</span>
          <span className="muted" aria-hidden="true">
            ▾
          </span>
          <span className="switcher__position muted">
            {position}/{profiles.length}
          </span>
        </button>
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Content className="menu switcher__menu" align="start" sideOffset={4} collisionPadding={8}>
          <Menu.Label className="menu__heading">Profiles</Menu.Label>
          {profiles.map((profile) => (
            <Menu.Item key={profile.id} className="menu__item" onSelect={() => onSwitch(profile.id)}>
              <Monogram profile={profile} size="small" />
              <span className="menu__item-label">{profile.name}</span>
              <span className="muted small">
                {ticketTotals(profile).tickets}
              </span>
              <span className="menu__check">{profile.id === active?.id && <Check className="icon" aria-hidden="true" />}</span>
            </Menu.Item>
          ))}
          <Menu.Separator className="separator" />
          <Menu.Item className="menu__item" onSelect={onNewProfile}>
            + new profile
          </Menu.Item>
          <Menu.Item className="menu__item" onSelect={onManageProfiles}>
            manage profiles…
          </Menu.Item>
        </Menu.Content>
      </Menu.Portal>
    </Menu.Root>
  );
}
