import { NotebookText } from 'lucide-react';
import type { CSSProperties } from 'react';

import type { AppError, Command, Profile, Snapshot } from '../api/types';
import { profileColor } from '../lib/profileColors';
import { pinnedItems, profileSlug, statusCounts, ticketTotals, ticketsMentionedIn } from '../lib/workspace';
import type { ItemActions, Selection } from '../state/selection';
import { BrowserField } from './BrowserField';
import { ProfileColorButton } from './ProfileDot';
import { StatusDot } from './StatusPill';
import { shortcutText } from '../lib/shortcuts';

interface Props {
  snapshot: Snapshot;
  profile: Profile;
  apply: (command: Command) => Promise<AppError | null>;
  actions: ItemActions;
  onSelect: (selection: Selection) => void;
}

const plural = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

/** A profile at a glance: its browser, how many tickets are in each status, and its notes. */
export function ProfileOverview({ snapshot, profile, apply, actions, onSelect }: Props) {
  const { workspace } = snapshot;
  const totals = ticketTotals(profile);
  const counts = statusCounts(workspace, profile);
  const total = totals.tickets + totals.subTickets;
  const openable = profile.tickets.filter((ticket) => ticket.url || (ticket.children ?? []).some((child) => child.url));
  const openAll = () => {
    for (const ticket of openable) actions.openTicketAll(ticket.id);
  };
  const pinned = pinnedItems(workspace).filter((entry) => entry.profile.id === profile.id);

  return (
    <main className="detail" aria-labelledby="view-title">
      <nav className="crumbs" aria-label="Path">
        <b>{profileSlug(profile.name)}</b>
      </nav>
      <div className="ttl">
        <ProfileColorButton
          profile={profile}
          shape="monogram"
          onChange={(color) => void apply({ type: 'setProfileColor', profile: profile.id, color })}
        />
        <h1 id="view-title" className="ttl__name">
          {profile.name}
        </h1>
      </div>

      <div className="props">
        <div className="pn">browser</div>
        <div className="pv">
          <BrowserField snapshot={snapshot} profile={profile} note={null} onConfigure={() => actions.configureProfile(profile.id)} />
        </div>
        <div className="pn">tickets</div>
        <div className="pv">
          <span className="field">
            {plural(totals.tickets, 'ticket', 'tickets')} · {plural(totals.subTickets, 'sub-ticket', 'sub-tickets')}
          </span>
        </div>
        <div className="pn">notes</div>
        <div className="pv">
          <span className="field">{plural(profile.notes.length, 'note', 'notes')}</span>
        </div>
        {pinned.length > 0 && (
          <>
            <div className="pn">pinned</div>
            <div className="pv">
              <span className="field">{pinned.map((entry) => (entry.kind === 'ticket' ? (entry.item.key ?? entry.item.title) : entry.item.title)).join(', ')}</span>
            </div>
          </>
        )}
      </div>

      <div className="acts">
        <button type="button" className="ab ab--primary" onClick={() => actions.startAdding({ kind: 'ticket', status: null })}>
          <span className="ab__key" aria-hidden="true">{shortcutText('newTicket')}</span> new ticket
        </button>
        <button type="button" className="ab" onClick={() => actions.startAdding({ kind: 'note' })}>
          <span className="ab__key" aria-hidden="true">{shortcutText('newNote')}</span> new note
        </button>
        <button type="button" className="ab" disabled={openable.length === 0} onClick={openAll}>
          <span className="ab__key" aria-hidden="true">{shortcutText('openAll')}</span> open all
        </button>
      </div>

      <div className="dv">
        <span>by status</span>
        <i />
      </div>
      {workspace.statuses.length === 0 ? (
        <p className="muted">
          Statuses such as “In review” or “Done” sort tickets into groups.{' '}
          <button type="button" className="link-button" onClick={actions.editStatuses}>
            Add statuses
          </button>
        </p>
      ) : (
        <table className="stats" aria-label="Tickets by status">
          <thead>
            <tr>
              <th aria-hidden="true" />
              <th scope="col">STATUS</th>
              <th scope="col">TICKETS</th>
              <th scope="col">SUB</th>
              <th aria-hidden="true" />
            </tr>
          </thead>
          <tbody>
            {counts.map(({ status, tickets, subTickets }) => (
              <tr key={status?.id ?? 'none'}>
                <td>
                  <StatusDot color={status?.color} />
                </td>
                <td>{status?.name ?? 'No status'}</td>
                <td>{tickets}</td>
                <td className="muted">{subTickets}</td>
                <td>
                  <div className="bar" aria-hidden="true">
                    <i
                      style={
                        {
                          width: `${total === 0 ? 0 : ((tickets + subTickets) / total) * 100}%`,
                          background: status ? profileColor(status.color) : 'var(--muted)',
                        } as CSSProperties
                      }
                    />
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      <div className="dv">
        <span>notes</span>
        <i />
      </div>
      <section className="men" aria-label="Notes">
        {profile.notes.length === 0 ? (
          <p className="muted">Notes hold what is not a ticket: standups, plans, loose links in Markdown.</p>
        ) : (
          profile.notes.map((note) => (
            <button key={note.id} type="button" className="mr" onClick={() => onSelect({ kind: 'note', id: note.id })}>
              <NotebookText className="icon" aria-hidden="true" />
              {note.title}
              <span className="muted" aria-hidden="true">
                mentions {ticketsMentionedIn(workspace, note.body).length}
              </span>
            </button>
          ))
        )}
      </section>
    </main>
  );
}
