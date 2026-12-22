import type { Command, Icon, Target, TextOwner, Ticket, TicketKind, TicketPlace, Uuid } from '../api/types';

/** What the main area shows: a profile's overview, a ticket or a note. */
export type Selection = { kind: 'profile'; id: Uuid } | { kind: 'ticket'; id: Uuid } | { kind: 'note'; id: Uuid };

/** A field the sidebar shows to add something to the active profile. */
export type Adding =
  | { kind: 'ticket'; status: Uuid | null }
  | { kind: 'subTicket'; parent: Uuid; ticketKind: TicketKind }
  | { kind: 'note' };

/** What the new ticket form collects. */
export interface NewTicket {
  place: TicketPlace;
  title: string;
  /** Id in the tracker, such as `PROJ-123`. */
  key?: string;
  url?: string;
  status: Uuid | null;
  kind?: TicketKind;
}

/** Sections of the Settings panel. */
export type SettingsSection = 'general' | 'statuses' | 'tags' | 'profiles' | 'data' | 'import' | 'shortcuts';

/** Actions the sidebar and the main area share; the app implements them. */
export interface ItemActions {
  /** Opens a ticket's own address. */
  openTicket: (ticket: Uuid) => void;
  /** Opens a ticket's address and its sub-tickets' addresses. */
  openTicketAll: (ticket: Uuid) => void;
  /** Copies an address to the clipboard and says so. */
  copyLink: (url: string) => void;
  /** Copies the addresses of several tickets, one per line, and says so. */
  copyLinks: (tickets: Ticket[]) => void;
  /** Copies a ticket id to the clipboard and says so. */
  copyId: (id: string) => void;
  /** Opens an address, such as a link in a note, in a profile's browser. */
  openUrl: (profile: Uuid, url: string) => void;
  /** Adds a ticket and shows it. Resolves to the error message to show, or `null` once added. */
  newTicket: (ticket: NewTicket) => Promise<string | null>;
  /** Adds a note and shows it. */
  newNote: (profile: Uuid, title: string) => Promise<boolean>;
  /** Shows the sidebar field to add a ticket, sub-ticket or note. */
  startAdding: (adding: Adding) => void;
  /** Deletes, asking first when it holds sub-tickets. */
  requestDelete: (target: Target) => void;
  /** Deletes after asking, even when it holds nothing. */
  confirmDelete: (target: Target) => void;
  setIcon: (target: Target, icon: Icon | null) => void;
  /** Shows a ticket or note and starts editing its text. */
  editText: (owner: TextOwner) => void;
  configureProfile: (profile: Uuid) => void;
  /** Pins an item to the top of the sidebar, or unpins it. */
  togglePin: (target: Target) => void;
  select: (selection: Selection) => void;
  /** Applies a change that moves rows, and puts the focus back on the shown one. */
  organize: (command: Command) => void;
  /** Opens Settings at the statuses. */
  editStatuses: () => void;
  /** Opens Settings at the tags. */
  editTags: () => void;
  openSettings: (section: SettingsSection) => void;
}
