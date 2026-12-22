import * as Popover from '@radix-ui/react-popover';
import * as ToggleGroup from '@radix-ui/react-toggle-group';
import { Check } from 'lucide-react';
import { useState } from 'react';

import type { Color, Profile } from '../api/types';
import { usePreference } from '../state/usePreference';
import { ColorPicker } from './ColorPicker';
import { PROFILE_COLOR_NAMES, isCustomColor, parseHexColor, profileColor } from '../lib/profileColors';

/** A color's filled square, for places that only show it. */
export function ProfileDot({ color }: { color: Color }) {
  return <span className="profile-dot" style={{ background: profileColor(color) }} aria-hidden="true" />;
}

export type MonogramSize = 'small' | 'medium' | 'large';

/** A profile's initial on its color. */
export function Monogram({ profile, size }: { profile: Pick<Profile, 'name' | 'color'>; size: MonogramSize }) {
  return (
    <span className="monogram" data-size={size} style={{ background: profileColor(profile.color) }} aria-hidden="true">
      {profile.name.trim().charAt(0).toUpperCase() || '?'}
    </span>
  );
}

const RECENT_KEY = 'tabstage.recentColors';
const RECENT_MAX = 6;

/**
 * The 20 palette colors as radio items, the custom colors used recently, and
 * "custom…", which opens an in-app picker below. `value` is the checked one.
 */
export function Swatches({ value, onPick }: { value: Color | undefined; onPick: (color: Color) => void }) {
  const [saved, setSaved] = usePreference<string>(RECENT_KEY, '');
  const [customOpen, setCustomOpen] = useState(false);
  const recent = saved.split(',').filter((color) => parseHexColor(color) === color).slice(0, RECENT_MAX);

  const pick = (color: Color) => {
    if (isCustomColor(color)) setSaved([color, ...recent.filter((other) => other !== color)].slice(0, RECENT_MAX).join(','));
    onPick(color);
  };

  return (
    <>
      {/* Arrow keys move between colors; Enter or Space picks one. */}
      <ToggleGroup.Root
        type="single"
        className="swatches__grid"
        aria-label="Palette colors"
        value={typeof value === 'number' ? String(value) : ''}
        loop={false}
      >
        {PROFILE_COLOR_NAMES.map((name, index) => {
          const checked = index === value;
          return (
            <ToggleGroup.Item
              key={name}
              value={String(index)}
              aria-label={name}
              title={name}
              className="swatch"
              style={{ background: profileColor(index) }}
              onClick={() => pick(index)}
            >
              {checked && <Check className="swatch__check" aria-hidden="true" />}
            </ToggleGroup.Item>
          );
        })}
      </ToggleGroup.Root>
      {recent.length > 0 && (
        <div className="swatches__recent" role="group" aria-label="Recent custom colors">
          {recent.map((color) => (
            <button
              key={color}
              type="button"
              className="swatch"
              aria-label={`Recent color ${color}`}
              title={color}
              data-checked={value === color || undefined}
              style={{ background: color }}
              onClick={() => pick(color)}
            >
              {value === color && <Check className="swatch__check" aria-hidden="true" />}
            </button>
          ))}
        </div>
      )}
      <button type="button" className="swatches__custom-toggle" aria-expanded={customOpen} onClick={() => setCustomOpen(!customOpen)}>
        {customOpen ? 'custom ▾' : 'custom…'}
      </button>
      {customOpen && <ColorPicker initial={isCustomColor(value) ? value : '#ff6a3d'} onApply={pick} />}
    </>
  );
}

interface ColorProps {
  profile: Pick<Profile, 'name' | 'color'>;
  /** What the button shows: the color alone, or the profile's initial on it. */
  shape: 'swatch' | 'monogram';
  onChange: (color: Color) => void;
  /** Controlled open state, so a menu item can open the picker too. */
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}

/** The color as a button; it opens the 20 palette colors and a custom one. */
export function ProfileColorButton({ profile, shape, onChange, open, onOpenChange }: ColorProps) {
  const [ownOpen, setOwnOpen] = useState(false);
  const isOpen = open ?? ownOpen;
  const setOpen = onOpenChange ?? setOwnOpen;
  return (
    <Popover.Root open={isOpen} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button type="button" className="profile-dot-button" aria-label={`Color of ${profile.name}`}>
          {shape === 'monogram' ? <Monogram profile={profile} size="large" /> : <ProfileDot color={profile.color} />}
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content className="swatches" align="start" sideOffset={6} aria-label="Profile color">
          <Swatches
            value={profile.color}
            onPick={(color) => {
              setOpen(false);
              if (color !== profile.color) onChange(color);
            }}
          />
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
