//! The profiles pane, the profiles popup and reordering with J/K.

use tabstage_app::{AppService, Command, System};
use tabstage_core::{StatusId, TicketPlace};

use super::App;
use crate::popup::{Choice, Item, List, Popup};
use crate::tree::RowId;

fn digit(index: usize) -> Option<char> {
    u32::try_from(index + 1)
        .ok()
        .filter(|number| *number <= 9)
        .and_then(|number| char::from_digit(number, 10))
}

impl App {
    /// Lists the profiles in a popup: the pane that does it is not on screen.
    pub(super) fn open_profiles_list(&mut self) {
        let items: Vec<Item> = self
            .snapshot
            .workspace
            .profiles()
            .iter()
            .enumerate()
            .map(|(at, profile)| {
                Item::new(digit(at), profile.name.clone(), Choice::Profile(profile.id))
                    .colored(profile.color)
                    .current(at == self.profile)
            })
            .collect();
        let index = List::at_current(&items);
        self.popup = Some(Popup::List(List::new(
            "profiles",
            "j/k move · 1–9 switch · Esc close",
            None,
            items,
            index,
        )));
    }

    /// Moves the active profile one place in the list of profiles.
    pub(super) fn reorder_profile<S: System>(&mut self, delta: isize, service: &mut AppService<S>) {
        let Some(profile) = self.profile_ref().map(|profile| profile.id) else {
            return;
        };
        let count = self.snapshot.workspace.profiles().len();
        let Some(index) = self
            .profile
            .checked_add_signed(delta)
            .filter(|index| *index < count)
        else {
            self.notify(if delta < 0 {
                "Already the first profile"
            } else {
                "Already the last profile"
            });
            return;
        };
        if self.apply(service, Command::MoveProfile { profile, index }) {
            self.profile = index;
        }
    }

    /// J/K in the tree: moves the selected row up or down among its
    /// neighbours of the same list (its status lane, its siblings, the notes).
    pub(super) fn reorder_item<S: System>(&mut self, delta: isize, service: &mut AppService<S>) {
        let rows = self.rows();
        let Some(id) = self.selected_id(&rows) else {
            return;
        };
        let way = if delta < 0 { "first" } else { "last" };
        let workspace = &self.snapshot.workspace;
        let command = match id.clone() {
            RowId::Lane(_) => {
                self.notify("Select a ticket or note to reorder it");
                return;
            }
            RowId::Note(note) => {
                let Some((profile, _)) = workspace.note(note) else {
                    return;
                };
                let at = profile.notes.iter().position(|item| item.id == note);
                let Some(neighbor) = neighbor(at, delta, profile.notes.len()) else {
                    self.notify(format!("Already {way} in notes"));
                    return;
                };
                Command::MoveNote {
                    note,
                    profile: profile.id,
                    index: neighbor,
                }
            }
            RowId::Ticket(ticket) => {
                let Some(found) = workspace.ticket(ticket) else {
                    return;
                };
                if let Some(parent) = found.parent {
                    let at = parent.children.iter().position(|item| item.id == ticket);
                    let Some(neighbor) = neighbor(at, delta, parent.children.len()) else {
                        self.notify(format!("Already {way}"));
                        return;
                    };
                    Command::MoveTicket {
                        ticket,
                        place: TicketPlace::Ticket(parent.id),
                        index: neighbor,
                        lane: None,
                    }
                } else {
                    let status = |status: Option<StatusId>| {
                        status.filter(|status| workspace.status(*status).is_some())
                    };
                    let own = status(found.ticket.status);
                    let lane: Vec<usize> = found
                        .profile
                        .tickets
                        .iter()
                        .enumerate()
                        .filter(|(_, item)| status(item.status) == own)
                        .map(|(index, _)| index)
                        .collect();
                    let at = found
                        .profile
                        .tickets
                        .iter()
                        .position(|item| item.id == ticket)
                        .and_then(|index| lane.iter().position(|member| *member == index));
                    let Some(neighbor) = neighbor(at, delta, lane.len()) else {
                        let name = own
                            .and_then(|status| workspace.status(status))
                            .map_or("No status", |status| status.name.as_str());
                        self.notify(format!("Already {way} in {name}"));
                        return;
                    };
                    Command::MoveTicket {
                        ticket,
                        place: TicketPlace::Profile(found.profile.id),
                        index: lane[neighbor],
                        lane: None,
                    }
                }
            }
        };
        self.select(id);
        self.apply(service, command);
    }
}

/// The position of the neighbour `delta` places away, if there is one.
/// Removing the item and inserting it at that position puts it on the far
/// side of the neighbour in both directions.
fn neighbor(at: Option<usize>, delta: isize, len: usize) -> Option<usize> {
    at?.checked_add_signed(delta).filter(|next| *next < len)
}
