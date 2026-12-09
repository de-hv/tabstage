import type { Color } from '../api/types';
import { profileColor } from '../lib/profileColors';

/** A profile's filled circle, for places that only show it. */
export function ProfileDot({ color }: { color: Color }) {
  return (
    <span className="profile-dot" style={{ background: profileColor(color) }} aria-hidden="true" />
  );
}
