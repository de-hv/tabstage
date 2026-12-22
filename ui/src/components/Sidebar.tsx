import { PanelLeftClose, Plus, Search, Settings } from 'lucide-react';
import { type CSSProperties, useEffect, useState } from 'react';

import type { AppError, Command, Note, Profile, Snapshot, Target, Ticket } from '../api/types';
import { laneHeaderHit, noteRowHit, targetHit, ticketRowHit } from '../lib/dnd';
import { parseTicketLine, plainText } from '../lib/markdown';
import { noteMenu, ticketMenu } from '../lib/menus';
import type { ClickModifier } from '../lib/multiSelect';
import { pressable } from '../lib/pressable';
import { type Lane, findStatus, lanes, subProgress, tagsOf } from '../lib/workspace';
import { kindInfo } from '../lib/ticketKinds';
import type { Adding, ItemActions, Selection } from '../state/selection';
import { useTreeState } from '../state/useTreeState';
import { useDrag, useDrop } from './DragDrop';
import { IconPicker } from './IconPicker';
import { InlineInput } from './InlineInput';
import { type ItemKind, ItemIcon } from './ItemIcon';
import { NewTicketForm } from './NewTicketForm';
import { openPalette } from './Palette';
import { PinnedSection } from './PinnedSection';
import { ProfileSwitcher } from './ProfileSwitcher';
import { SidebarRail } from './SidebarRail';
import { StatusDot } from './StatusPill';
import { Tip } from './Tooltip';
import { shortcutText } from '../lib/shortcuts';
import { TreeRow } from './TreeRow';

interface Props {
  snapshot: Snapshot;
  /** The profile the sidebar lists; `undefined` when there are none. */
  profile: Profile | undefined;
  selection: Selection | null;
  /** The tickets selected together; empty without such a selection. */
  marked: Ticket[];
  onModifiedClick: (ticket: string, modifier: ClickModifier) => void;
  settingsOpen: boolean;
  onSelect: (selection: Selection) => void;
  onSwitchProfile: (profile: string) => void;
  onOpenSettings: () => void;
  onManageProfiles: () => void;
  apply: (command: Command) => Promise<AppError | null>;
  actions: ItemActions;
  /** What the sidebar is asked to add; its field shows while set. */
  adding: Adding | null;
  onStopAdding: () => void;
  /** Collapsed to a rail of icons. */
  collapsed: boolean;
  onCollapse: (collapsed: boolean) => void;
  /** Expands the sidebar scrolled to a status group (from the rail). */
  onExpandToStatus: (status: string | null) => void;
  /** The group to scroll to once the sidebar is expanded: a status id, `null` for "No status", `undefined` for none. */
  reveal: string | null | undefined;
  onRevealed: () => void;
}

interface TreeContext {
  snapshot: Snapshot;
  selection: Selection | null;
  marked: Ticket[];
  onModifiedClick: (ticket: string, modifier: ClickModifier) => void;
  tree: ReturnType<typeof useTreeState>;
  adding: Adding | null;
  onStopAdding: () => void;
  onSelect: (selection: Selection) => void;
  apply: (command: Command) => Promise<AppError | null>;
  actions: ItemActions;
}

/** Width, in characters, that fits the longest ticket key of a profile, so keys are never cut and titles line up. */
function keyWidth(profile: Profile | undefined): number {
  const keys = (profile?.tickets ?? []).flatMap((ticket) => [ticket.key, ...(ticket.children ?? []).map((child) => child.key)]);
  return Math.max(4, ...keys.map((key) => key?.length ?? 0));
}

/** Key of a lane's expanded state in the tree state. */
function laneKey(profile: string, status: string | null): string {
  return `lane:${profile}:${status ?? 'none'}`;
}

/** The library of the active profile: pinned items, its tickets by status, and its notes. */
export function Sidebar(props: Props) {
  const { snapshot, profile, selection, settingsOpen, onSelect, apply, actions, adding } = props;
  const tree = useTreeState();
  const [addingProfile, setAddingProfile] = useState(false);
  const { workspace } = snapshot;
  const { collapsed, reveal, onRevealed } = props;

  // A sub-ticket added under a collapsed ticket would be out of sight.
  const treeSet = tree.set;
  const addingParent = adding?.kind === 'subTicket' ? adding.parent : null;
  const addingStatus = adding?.kind === 'ticket' ? adding.status : undefined;
  useEffect(() => {
    if (addingParent) treeSet(addingParent, true);
  }, [addingParent, treeSet]);

  useEffect(() => {
    if (collapsed || reveal === undefined || !profile) return undefined;
    treeSet(laneKey(profile.id, reveal), true);
    const frame = requestAnimationFrame(() => {
      document.querySelector(`[data-lane-id="${reveal ?? 'none'}"]`)?.scrollIntoView?.({ block: 'start' });
    });
    onRevealed();
    return () => cancelAnimationFrame(frame);
  }, [collapsed, reveal, profile, treeSet, onRevealed]);

  if (collapsed) {
    return (
      <SidebarRail
        workspace={workspace}
        profile={profile}
        selection={selection}
        settingsOpen={settingsOpen}
        onSelect={onSelect}
        onSwitchProfile={props.onSwitchProfile}
        onOpenSettings={props.onOpenSettings}
        onExpand={() => props.onCollapse(false)}
        onExpandToStatus={props.onExpandToStatus}
      />
    );
  }

  const ctx: TreeContext = {
    snapshot,
    selection: settingsOpen ? null : selection,
    marked: settingsOpen ? [] : props.marked,
    onModifiedClick: props.onModifiedClick,
    tree,
    adding,
    onStopAdding: props.onStopAdding,
    onSelect,
    apply,
    actions,
  };
  const showingProfile = !settingsOpen && selection?.kind === 'profile' && selection.id === profile?.id;

  return (
    <nav className="sidebar" aria-label="Library">
      <div className="sidebar__header">
        <span className="sidebar__brand">tabstage</span>
        <Tip label="Collapse sidebar" keys={shortcutText('sidebar')}>
          <button type="button" className="icon-button" aria-label="Collapse sidebar" onClick={() => props.onCollapse(true)}>
            <PanelLeftClose className="icon" aria-hidden="true" />
          </button>
        </Tip>
        <Tip label="Search" keys={shortcutText('search')}>
          <button type="button" className="search-button" aria-label="Search" onClick={openPalette}>
            <Search className="icon" aria-hidden="true" />
            {shortcutText('search')}
          </button>
        </Tip>
      </div>
      <ProfileSwitcher
        workspace={workspace}
        active={profile}
        isShown={showingProfile}
        onSwitch={props.onSwitchProfile}
        onNewProfile={() => setAddingProfile(true)}
        onManageProfiles={props.onManageProfiles}
      />
      {addingProfile && (
        <div className="sidebar__form">
          <InlineInput
            label="Profile name"
            placeholder="Work, Client X…"
            onCancel={() => setAddingProfile(false)}
            onSubmit={async (name) => {
              const failure = await apply({ type: 'addProfile', name });
              if (!failure) setAddingProfile(false);
              return !failure;
            }}
          />
        </div>
      )}
      <div className="sidebar__scroll">
        {adding?.kind === 'ticket' && profile && (
          <NewTicketForm
            key={addingStatus ?? 'none'}
            workspace={workspace}
            profileName={profile.name}
            initialStatus={addingStatus ?? null}
            onCreate={async (ticket) => {
              const failure = await actions.newTicket({ place: { profile: profile.id }, ...ticket });
              if (failure === null) props.onStopAdding();
              return failure;
            }}
            onCancel={props.onStopAdding}
          />
        )}
        <div
          className="sidebar__tree"
          role="tree"
          aria-label="Tickets and notes"
          aria-multiselectable="true"
          data-dimmed={adding?.kind === 'ticket'}
          style={{ '--key-width': `${keyWidth(profile)}ch` } as CSSProperties}
        >
          <PinnedSection
            workspace={workspace}
            activeProfile={profile?.id}
            selection={ctx.selection}
            expanded={tree.isExpanded('pinned', true)}
            onToggle={() => tree.set('pinned', !tree.isExpanded('pinned', true))}
            onSelect={onSelect}
            apply={(command) => void apply(command)}
          />
          {profile && <ProfileTree ctx={ctx} profile={profile} />}
        </div>
      </div>
      <div className="sidebar__footer">
        <button type="button" className="footer-button" onClick={() => setAddingProfile(true)}>
          + profile
        </button>
        <button
          type="button"
          className="footer-button footer-button--end"
          aria-label="Settings"
          aria-current={settingsOpen ? 'page' : undefined}
          onClick={props.onOpenSettings}
        >
          <Settings className="icon" aria-hidden="true" />
          settings
          <kbd>{shortcutText('settings')}</kbd>
        </button>
      </div>
    </nav>
  );
}

function isCurrent(ctx: TreeContext, kind: Selection['kind'], id: string): boolean {
  return ctx.selection?.kind === kind && ctx.selection.id === id;
}

function menuContext(ctx: TreeContext) {
  return { workspace: ctx.snapshot.workspace, actions: ctx.actions, apply: (command: Command) => void ctx.apply(command), marked: ctx.marked };
}

function ProfileTree({ ctx, profile }: { ctx: TreeContext; profile: Profile }) {
  const addingNote = ctx.adding?.kind === 'note';
  const shown = lanes(ctx.snapshot.workspace, profile).filter((lane) => lane.tickets.length > 0);
  const empty = profile.tickets.length === 0 && profile.notes.length === 0 && !ctx.adding;

  return (
    <ul className="tree-list" role="group">
      {shown.map((lane) => (
        <LaneNode key={lane.status?.id ?? 'none'} ctx={ctx} profile={profile} lane={lane} />
      ))}
      {(profile.notes.length > 0 || addingNote) && <NotesNode ctx={ctx} profile={profile} adding={addingNote} />}
      {empty && (
        <li className="tree-empty" role="none">
          No tickets yet. Press <kbd>{shortcutText('newTicket')}</kbd> to add one.
        </li>
      )}
    </ul>
  );
}

/**
 * A status group: its header, then its tickets. A click on the header
 * collapses or expands the group. Dropping a ticket on the header gives it
 * the status; dragging the header reorders the statuses.
 */
function LaneNode({ ctx, profile, lane }: { ctx: TreeContext; profile: Profile; lane: Lane }) {
  const status = lane.status?.id ?? null;
  const key = laneKey(profile.id, status);
  const expanded = ctx.tree.isExpanded(key, true);
  const drag = useDrag({ kind: 'status', status: status ?? '' });
  const drop = useDrop((item, at) => laneHeaderHit(ctx.snapshot.workspace, item, { profile: profile.id, status }, at));
  const name = lane.status?.name ?? 'No status';
  const toggle = () => ctx.tree.set(key, !expanded);
  return (
    <li className="lane" role="none" data-lane-id={status ?? 'none'}>
      <div
        className="lane__head"
        role="treeitem"
        aria-level={1}
        aria-selected={false}
        aria-expanded={expanded}
        aria-label={`${profile.name}: ${name}`}
        data-header="lane"
        {...drop}
        {...(lane.status ? drag : {})}
      >
        <div
          {...pressable(toggle)}
          className="lane__toggle"
          aria-expanded={expanded}
          aria-label={`${expanded ? 'Collapse' : 'Expand'} ${name}`}
          title={expanded ? `Collapse ${name}` : `Expand ${name}`}
          onClick={toggle}
        >
          <span className="lane__caret" aria-hidden="true">
            {expanded ? '▾' : '▸'}
          </span>
          <StatusDot color={lane.status?.color} />
          <span className="lane__name">{name}</span>
        </div>
        <span className="lane__line" aria-hidden="true" />
        <Tip label={`New ticket in ${name}`}>
          <button
            type="button"
            className="icon-button lane__add"
            aria-label={`New ticket in ${name}`}
            onClick={() => ctx.actions.startAdding({ kind: 'ticket', status })}
          >
            <Plus className="icon" aria-hidden="true" />
          </button>
        </Tip>
        <span className="lane__count">{lane.tickets.length}</span>
      </div>
      {expanded && (
        <ul className="tree-list" role="group">
          {lane.tickets.map((ticket) => (
            <TicketNode key={ticket.id} ctx={ctx} profile={profile} ticket={ticket} />
          ))}
        </ul>
      )}
    </li>
  );
}

interface TicketNodeProps {
  ctx: TreeContext;
  profile: Profile;
  ticket: Ticket;
  /** The parent of a sub-ticket. */
  parent?: Ticket;
}

function TicketNode({ ctx, profile, ticket, parent }: TicketNodeProps) {
  const { workspace } = ctx.snapshot;
  const children = ticket.children ?? [];
  const adding = ctx.adding?.kind === 'subTicket' && ctx.adding.parent === ticket.id ? ctx.adding : null;
  const expanded = ctx.tree.isExpanded(ticket.id, true);
  const status = findStatus(workspace, ticket.status);
  const target: Target = { ticket: ticket.id };
  const tags = tagsOf(workspace, ticket);
  const tagNames = tags.map((tag) => tag.name).join(', ');
  const progress = subProgress(workspace, ticket);
  return (
    <li role="none">
      <TreeRow
        kind="ticket"
        itemId={ticket.id}
        level={parent ? 3 : 2}
        ticketKind={ticket.kind}
        name={ticket.title}
        ticketKey={ticket.key}
        subTicket={parent !== undefined}
        statusColor={status?.color}
        title={[
          ticket.key && `${ticket.key} ${ticket.title}`,
          !ticket.key && ticket.title,
          status && `Status: ${status.name}`,
          tags.length > 0 && `Tags: ${tagNames}`,
          ticket.note && plainText(ticket.note),
        ]
          .filter(Boolean)
          .join('\n')}
        description={tags.length > 0 ? `Tags: ${tagNames}` : undefined}
        progress={parent ? undefined : progress}
        expanded={children.length > 0 ? expanded : undefined}
        onToggle={() => ctx.tree.set(ticket.id, !expanded)}
        onCollapseParent={parent ? () => ctx.tree.set(parent.id, false) : undefined}
        parentName={parent?.title}
        current={isCurrent(ctx, 'ticket', ticket.id)}
        marked={ctx.marked.some((candidate) => candidate.id === ticket.id)}
        onActivate={() => ctx.onSelect({ kind: 'ticket', id: ticket.id })}
        onModifiedClick={(modifier) => ctx.onModifiedClick(ticket.id, modifier)}
        onOpen={ticket.url ? () => ctx.actions.openTicket(ticket.id) : undefined}
        drag={{ kind: 'ticket', ticket: ticket.id }}
        drop={(item, at) => ticketRowHit(workspace, item, { ticket: ticket.id, expanded: expanded && children.length > 0 }, at)}
        onRename={async (name) => !(await ctx.apply({ type: 'rename', target, name }))}
        leading={(open, setOpen) => (
          <IconButton ctx={ctx} name={ticket.title} kind={ticket.kind ?? 'ticket'} target={target} icon={ticket.icon} open={open} onOpenChange={setOpen} />
        )}
        menu={(row) => ticketMenu(ticket.id, row, menuContext(ctx))}
      />
      {(children.length > 0 || adding) && expanded && (
        <ul className="tree-list tree-list--children" role="group">
          {children.map((child) => (
            <TicketNode key={child.id} ctx={ctx} profile={profile} ticket={child} parent={ticket} />
          ))}
          {adding && (
            <li className="tree-form" role="none">
              <InlineInput
                label={`${kindInfo(adding.ticketKind).label} title`}
                placeholder="CAR-6021 Matches legacy money card"
                onCancel={ctx.onStopAdding}
                onSubmit={async (text) => {
                  const { key, title } = parseTicketLine(text);
                  const failure = await ctx.actions.newTicket({
                    place: { ticket: ticket.id },
                    title,
                    ...(key ? { key } : {}),
                    status: ticket.status ?? null,
                    ...(adding.ticketKind === 'ticket' ? {} : { kind: adding.ticketKind }),
                  });
                  if (failure === null) ctx.onStopAdding();
                  return failure === null;
                }}
              />
            </li>
          )}
        </ul>
      )}
    </li>
  );
}

function NotesNode({ ctx, profile, adding }: { ctx: TreeContext; profile: Profile; adding: boolean }) {
  const key = `notes:${profile.id}`;
  const expanded = ctx.tree.isExpanded(key, true);
  const drop = useDrop((item) => targetHit(ctx.snapshot.workspace, item, { kind: 'notes', profile: profile.id }));
  const toggle = () => ctx.tree.set(key, !expanded);
  return (
    <li className="lane lane--notes" role="none">
      <div
        className="lane__head"
        role="treeitem"
        aria-level={1}
        aria-selected={false}
        aria-expanded={expanded}
        aria-label={`${profile.name}: Notes`}
        data-header="notes"
        {...drop}
      >
        <div
          {...pressable(toggle)}
          className="lane__toggle"
          aria-expanded={expanded}
          aria-label={`${expanded ? 'Collapse' : 'Expand'} Notes`}
          onClick={toggle}
        >
          <span className="lane__caret" aria-hidden="true">
            {expanded ? '▾' : '▸'}
          </span>
          <ItemIcon kind="note" />
          <span className="lane__name">Notes</span>
        </div>
        <span className="lane__line" aria-hidden="true" />
        <Tip label="New note">
          <button
            type="button"
            className="icon-button lane__add"
            aria-label={`New note in ${profile.name}`}
            onClick={() => ctx.actions.startAdding({ kind: 'note' })}
          >
            <Plus className="icon" aria-hidden="true" />
          </button>
        </Tip>
        <span className="lane__count">{profile.notes.length}</span>
      </div>
      {(expanded || adding) && (
        <ul className="tree-list" role="group">
          {adding && (
            <li className="tree-form" role="none">
              <InlineInput
                label="Note title"
                placeholder="Standup notes"
                onCancel={ctx.onStopAdding}
                onSubmit={async (title) => {
                  const saved = await ctx.actions.newNote(profile.id, title);
                  if (saved) ctx.onStopAdding();
                  return saved;
                }}
              />
            </li>
          )}
          {expanded && profile.notes.map((note) => <NoteNode key={note.id} ctx={ctx} profile={profile} note={note} />)}
        </ul>
      )}
    </li>
  );
}

function NoteNode({ ctx, profile, note }: { ctx: TreeContext; profile: Profile; note: Note }) {
  const target: Target = { note: note.id };
  return (
    <li role="none">
      <TreeRow
        kind="note"
        itemId={note.id}
        level={2}
        name={note.title}
        subTicket={false}
        title={[note.title, note.body && plainText(note.body)].filter(Boolean).join('\n')}
        current={isCurrent(ctx, 'note', note.id)}
        marked={false}
        onActivate={() => ctx.onSelect({ kind: 'note', id: note.id })}
        drag={{ kind: 'note', note: note.id }}
        drop={(item, at) => noteRowHit(ctx.snapshot.workspace, item, { profile: profile.id, note: note.id }, at)}
        onRename={async (name) => !(await ctx.apply({ type: 'rename', target, name }))}
        leading={(open, setOpen) => (
          <IconButton ctx={ctx} name={note.title} kind="note" target={target} icon={note.icon} open={open} onOpenChange={setOpen} />
        )}
        menu={(row) => noteMenu(note.id, row, menuContext(ctx))}
      />
    </li>
  );
}

interface IconButtonProps {
  ctx: TreeContext;
  name: string;
  kind: ItemKind;
  target: Target;
  icon: Ticket['icon'];
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

function IconButton({ ctx, name, kind, target, icon, open, onOpenChange }: IconButtonProps) {
  return (
    <IconPicker name={name} icon={icon} open={open} onOpenChange={onOpenChange} onChange={(next) => ctx.actions.setIcon(target, next)}>
      <button type="button" className="tree-row__icon" aria-label={`Icon of ${name}`}>
        <ItemIcon icon={icon} kind={kind} />
      </button>
    </IconPicker>
  );
}
