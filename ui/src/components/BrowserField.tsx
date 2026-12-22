import { Globe } from 'lucide-react';

import type { Profile, Snapshot } from '../api/types';
import { profileBrowser, profileView } from '../lib/browsers';

interface Props {
  snapshot: Snapshot;
  profile: Profile;
  /** What follows the browser when it is set: "profile default" on a ticket. */
  note: string | null;
  onConfigure: () => void;
}

/**
 * The browser a profile opens in on this computer. With none chosen, or one
 * that is not installed, it says so and where the tabs go meanwhile.
 */
export function BrowserField({ snapshot, profile, note, onConfigure }: Props) {
  const view = profileView(snapshot, profile.id);
  const browser = profileBrowser(snapshot, profile.id)?.name ?? 'the system browser';
  const needsChoice = !view || !view.isBound || view.isFallback;
  if (!needsChoice) {
    return (
      <>
        <span className="field">
          <Globe className="icon" aria-hidden="true" />
          {browser}
        </span>
        {note && <span className="muted small">{note}</span>}
      </>
    );
  }
  const explanation = view?.isFallback
    ? `The browser chosen for “${profile.name}” is not installed on this computer. For now its tabs open in ${browser}.`
    : `“${profile.name}” has no browser chosen on this computer. For now its tabs open in ${browser}.`;
  return (
    <span role="note" className="field" title={explanation}>
      <Globe className="icon" aria-hidden="true" />
      <span className="muted">{view?.isFallback ? 'not installed' : 'not set'} ·</span>
      <button type="button" className="link-button" onClick={onConfigure}>
        choose…
      </button>
      <span className="muted small">opens in {browser}</span>
    </span>
  );
}
