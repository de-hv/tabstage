import { Caps } from './Caps';

/** What the main area shows with no profile to show: how to start. */
export function EmptyState() {
  return (
    <main className="empty" aria-labelledby="empty-title">
      <p className="empty__prompt">
        <span className="muted">~/</span> <span className="empty__chevron">❯</span>
        <span className="empty__caret" aria-hidden="true" />
      </p>
      <h1 id="empty-title" className="empty__title">
        Nothing here yet
      </h1>
      <p>Create a profile to start.</p>
      <dl className="empty__keys">
        <dt>
          <Caps id="search" />
        </dt>
        <dd>search everything</dd>
        <dt>
          <Caps id="settings" />
        </dt>
        <dd>settings</dd>
        <dt>
          <Caps id="shortcuts" />
        </dt>
        <dd>all shortcuts</dd>
      </dl>
    </main>
  );
}
