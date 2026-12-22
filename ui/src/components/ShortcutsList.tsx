import { Keyboard } from 'lucide-react';

import { Fragment } from 'react';

import { type Os, SHORTCUTS, type ShortcutGroup, shortcutDisplay } from '../lib/shortcuts';

const COLUMNS: ShortcutGroup[][] = [
  ['Global', 'Move & organize'],
  ['Navigate', 'Edit & open'],
];

/** Key caps of one chord: `⌘` `K`, or `Ctrl` + `K` on Linux. */
function Chord({ keys, os }: { keys: string[]; os: Os }) {
  return (
    <span className="shortcut__chord">
      {keys.map((key, index) => (
        <Fragment key={`${index}-${key}`}>
          {os === 'linux' && index > 0 && <span className="shortcut__plus">+</span>}
          <kbd>{key}</kbd>
        </Fragment>
      ))}
    </span>
  );
}

/** The shortcuts of the current system, grouped, as Settings shows them. */
export function ShortcutsList({ os }: { os: Os }) {
  return (
    <div className="shortcuts">
      {COLUMNS.map((groups) => (
        <div key={groups.join()} className="shortcuts__column">
          {groups.map((group) => (
            <section key={group} aria-label={group}>
              <h3 className="shortcuts__group">{group}</h3>
              <dl className="shortcuts__list">
                {SHORTCUTS.filter((shortcut) => shortcut.group === group).map((shortcut) => (
                  <div key={shortcut.id} className="shortcut">
                    <dt>{shortcut.label}</dt>
                    <dd>
                      {shortcutDisplay(shortcut.id, os).map((variant, index) => (
                        <Fragment key={index}>
                          {index > 0 && <span className="shortcut__sep">/</span>}
                          {variant.map((keys, alternative) => (
                            <Fragment key={alternative}>
                              {alternative > 0 && <span className="shortcut__sep">or</span>}
                              <Chord keys={keys} os={os} />
                            </Fragment>
                          ))}
                        </Fragment>
                      ))}
                    </dd>
                  </div>
                ))}
              </dl>
            </section>
          ))}
        </div>
      ))}
    </div>
  );
}

export function OsBadge({ os }: { os: Os }) {
  return (
    <span className="shortcuts__badge">
      <Keyboard className="icon" aria-hidden="true" />
      Showing {os === 'mac' ? 'macOS' : 'Linux'} shortcuts
    </span>
  );
}
