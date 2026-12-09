//! Tests for [`AppService`], driven through a fake [`System`] and temporary
//! data and config files.

use std::cell::RefCell;
use std::fs;

use tabstage_browsers::{BrowserKind, Focus, Launch};

use super::*;
use crate::config::{AppConfig, load_config, save_config};

fn id(raw: &str) -> BrowserId {
    BrowserId::parse(raw).expect("id")
}

fn browser(raw: &str, name: &str) -> BrowserInfo {
    let id = id(raw);
    BrowserInfo {
        kind: BrowserKind::from_id(&id),
        id,
        name: name.to_owned(),
        launch: Launch::MacBundle,
    }
}

struct FakeSystem {
    installed: Vec<BrowserInfo>,
    default: Option<BrowserId>,
    focus: Focus,
    opened: RefCell<Vec<String>>,
}

impl FakeSystem {
    fn new(default: Option<&str>) -> Self {
        Self {
            installed: vec![
                browser("com.google.Chrome", "Google Chrome"),
                browser("org.mozilla.firefox", "Firefox"),
                browser("com.apple.Safari", "Safari"),
            ],
            default: default.map(id),
            focus: Focus::NotFound,
            opened: RefCell::default(),
        }
    }

    fn without(mut self, raw: &str) -> Self {
        self.installed.retain(|browser| browser.id.as_str() != raw);
        self
    }
}

impl Catalog for FakeSystem {
    fn installed(&self) -> tabstage_browsers::Result<Vec<BrowserInfo>> {
        Ok(self.installed.clone())
    }

    fn system_default(&self) -> tabstage_browsers::Result<Option<BrowserId>> {
        Ok(self.default.clone())
    }
}

impl Launcher for FakeSystem {
    fn open(&self, browser: &BrowserInfo, url: &TabUrl) -> tabstage_browsers::Result<()> {
        self.opened
            .borrow_mut()
            .push(format!("{} {url}", browser.id));
        Ok(())
    }
}

impl TabFocuser for FakeSystem {
    fn focus(&self, _: &BrowserInfo, _: &TabUrl) -> tabstage_browsers::Result<Focus> {
        Ok(self.focus)
    }
}

struct Fixture {
    dir: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("tempdir"),
        }
    }

    /// The default data file location.
    fn path(&self) -> PathBuf {
        self.dir.path().join("workspace.json")
    }

    fn config_path(&self) -> PathBuf {
        self.dir.path().join("config/config.json")
    }

    fn config(&self) -> AppConfig {
        load_config(&self.config_path())
    }

    fn start(&self, system: FakeSystem) -> AppService<FakeSystem> {
        self.start_on(system, Platform::Linux)
    }

    fn start_on(&self, system: FakeSystem, platform: Platform) -> AppService<FakeSystem> {
        AppService::start(
            system,
            FileStore::new(self.path()),
            self.config_path(),
            platform,
        )
        .expect("start")
    }
}

fn first_profile(service: &AppService<FakeSystem>) -> ProfileId {
    service.document.workspace.profiles()[0].id
}

fn add_profile(service: &mut AppService<FakeSystem>, name: &str) -> ProfileId {
    let snapshot = service
        .apply(Command::AddProfile {
            name: name.to_owned(),
        })
        .expect("add profile");
    snapshot
        .workspace
        .profiles()
        .iter()
        .find(|profile| profile.name == name)
        .expect("profile")
        .id
}

fn ticket_named(service: &AppService<FakeSystem>, title: &str) -> TicketId {
    service
        .document
        .workspace
        .profiles()
        .iter()
        .flat_map(|profile| &profile.tickets)
        .flat_map(|ticket| std::iter::once(ticket).chain(&ticket.children))
        .find(|ticket| ticket.title == title)
        .expect("ticket")
        .id
}

fn add_ticket_in(
    service: &mut AppService<FakeSystem>,
    place: TicketPlace,
    title: &str,
) -> TicketId {
    service
        .apply(Command::AddTicket {
            id: None,
            place,
            title: title.to_owned(),
            key: None,
            status: None,
            kind: None,
            tags: Vec::new(),
            url: None,
        })
        .expect("add ticket");
    ticket_named(service, title)
}

fn add_ticket(service: &mut AppService<FakeSystem>, title: &str) -> TicketId {
    let profile = first_profile(service);
    add_ticket_in(service, TicketPlace::Profile(profile), title)
}

fn set_url(service: &mut AppService<FakeSystem>, ticket: TicketId, url: &str) {
    service
        .apply(Command::SetTicketUrl {
            ticket,
            url: url.to_owned(),
        })
        .expect("url");
}

fn titles(snapshot: &Snapshot) -> Vec<String> {
    snapshot
        .workspace
        .profiles()
        .iter()
        .flat_map(|profile| &profile.tickets)
        .map(|ticket| ticket.title.clone())
        .collect()
}

fn ticket_document(title: &str) -> Document {
    let mut document = Document::default();
    let profile = document.workspace.profiles()[0].id;
    document
        .workspace
        .add_ticket(TicketPlace::Profile(profile), title, None)
        .expect("ticket");
    document
}

fn bind(service: &mut AppService<FakeSystem>, profile: ProfileId, browser: Option<&str>) {
    service
        .apply(Command::BindProfile {
            profile,
            browser: browser.map(id),
        })
        .expect("bind");
}

fn view(service: &AppService<FakeSystem>, profile: ProfileId) -> ProfileView {
    service
        .snapshot()
        .profiles
        .into_iter()
        .find(|view| view.profile == profile)
        .expect("profile view")
}

// ---- first run and data file ----------------------------------------------

#[test]
fn first_start_binds_the_only_profile_and_waits_for_a_data_file() {
    let fixture = Fixture::new();

    let service = fixture.start(FakeSystem::new(Some("com.google.chrome")));

    let profile = first_profile(&service);
    let view = view(&service, profile);
    assert_eq!(view.browser, Some(id("com.google.Chrome")));
    assert!(view.is_bound);
    assert!(service.snapshot().needs_data_file);
    assert!(
        !fixture.path().exists(),
        "nothing written before the choice"
    );
}

#[test]
fn choosing_the_default_location_writes_the_file_there() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));

    let snapshot = service.choose_data_file(None).expect("choose");

    assert!(!snapshot.needs_data_file);
    assert!(fixture.path().exists());
    assert_eq!(fixture.config().data_path, None);
}

#[test]
fn a_known_data_file_never_asks_again() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    service.choose_data_file(None).expect("choose");
    drop(service);

    let restarted = fixture.start(FakeSystem::new(None));

    assert!(!restarted.snapshot().needs_data_file);
}

#[test]
fn a_chosen_folder_without_a_file_gets_one_on_start() {
    let fixture = Fixture::new();
    let folder = tempfile::tempdir().expect("tempdir");
    let path = config::data_file_in(folder.path());
    let config = AppConfig {
        data_path: Some(path.clone()),
        ..AppConfig::default()
    };
    save_config(&fixture.config_path(), &config).expect("config");
    let service = AppService::start(
        FakeSystem::new(None),
        FileStore::new(path.clone()),
        fixture.config_path(),
        Platform::Linux,
    )
    .expect("start");

    assert!(!service.snapshot().needs_data_file);
    assert!(path.exists());
}

#[test]
fn unknown_system_default_falls_back_to_first_installed() {
    let fixture = Fixture::new();

    let service = fixture.start(FakeSystem::new(Some("org.gnome.Epiphany")));

    assert_eq!(
        service.snapshot().system_browser,
        Some(id("com.google.Chrome"))
    );
}

#[test]
fn binding_a_profile_is_saved_in_this_machines_config_only() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    let work = add_profile(&mut service, "Trabajo");
    let data_before = fs::read_to_string(fixture.path()).expect("file");

    bind(&mut service, work, Some("com.google.Chrome"));

    assert_eq!(
        fs::read_to_string(fixture.path()).expect("file"),
        data_before
    );
    assert_eq!(
        fixture
            .config()
            .profiles
            .get(&work)
            .map(|b| b.browser.clone()),
        Some(id("com.google.Chrome"))
    );
    assert_eq!(view(&service, work).browser, Some(id("com.google.Chrome")));
}

#[test]
fn binding_no_browser_goes_back_to_the_system_browser() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    let work = add_profile(&mut service, "Trabajo");
    bind(&mut service, work, Some("com.google.Chrome"));

    bind(&mut service, work, None);

    let view = view(&service, work);
    assert!(!view.is_bound);
    assert_eq!(view.browser, Some(id("org.mozilla.firefox")));
    assert!(!fixture.config().profiles.contains_key(&work));
}

#[test]
fn binding_rejects_unknown_profiles_and_browsers() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let profile = first_profile(&service);
    let mut attempt = |profile, browser: &str| {
        service
            .apply(Command::BindProfile {
                profile,
                browser: Some(id(browser)),
            })
            .map(drop)
            .map_err(|e| e.code())
    };

    assert_eq!(attempt(profile, "com.brave.Browser"), Err("unknownBrowser"));
    assert_eq!(
        attempt(ProfileId::new(), "com.google.Chrome"),
        Err("notFound")
    );
}

#[test]
fn profile_color_can_be_changed() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let profile = first_profile(&service);
    let color = ProfileColor::new(11).expect("color");

    let snapshot = service
        .apply(Command::SetProfileColor { profile, color })
        .expect("color");

    assert_eq!(snapshot.workspace.profiles()[0].color, color);
}

#[test]
fn snapshot_reports_the_data_path() {
    let fixture = Fixture::new();

    let service = fixture.start(FakeSystem::new(None));

    assert_eq!(
        service.snapshot().data_path,
        fixture.path().display().to_string()
    );
}

#[test]
fn error_payload_has_code_and_full_message() {
    let error = AppError::from(WorkspaceError::EmptyName);

    let payload = ErrorPayload::from(&error);

    assert_eq!(payload.code, "invalid");
    assert_eq!(payload.message, "name is empty");
}

// ---- data file --------------------------------------------------------------

#[test]
fn choosing_a_local_folder_remembers_it_and_loads_data_already_there() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let folder = tempfile::tempdir().expect("tempdir");
    let path = config::data_file_in(folder.path());
    fs::write(&path, tabstage_store::to_json(&ticket_document("Kept"))).expect("write");

    let snapshot = service
        .choose_data_file(Some(path.clone()))
        .expect("choose");

    assert!(!snapshot.needs_data_file);
    assert_eq!(fixture.config().data_path, Some(path));
    assert_eq!(titles(&snapshot), ["Kept"]);
    assert!(!fixture.path().exists());
}

#[test]
fn cloud_folders_are_refused_for_the_data_file() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let icloud = PathBuf::from(
        "/Users/me/Library/Mobile Documents/com~apple~CloudDocs/Tabstage/workspace.json",
    );

    let chosen = service.choose_data_file(Some(icloud.clone()));
    let moved = service.relocate(icloud, Relocate::ReplaceWithMine);

    assert_eq!(chosen.map(drop).map_err(|e| e.code()), Err("cloudFolder"));
    assert_eq!(moved.map(drop).map_err(|e| e.code()), Err("cloudFolder"));
    assert!(service.snapshot().needs_data_file);
}

#[test]
fn changes_are_saved_and_survive_a_restart() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    add_ticket(&mut service, "Work");
    drop(service);

    let restarted = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));

    assert_eq!(titles(&restarted.snapshot()), ["Work"]);
}

#[test]
fn change_on_disk_is_a_conflict_until_reload_or_force() {
    let fixture = Fixture::new();
    let mut laptop = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    add_ticket(&mut laptop, "Mine");
    let other = ticket_document("Theirs");
    fs::write(fixture.path(), tabstage_store::to_json(&other)).expect("external write");

    assert!(laptop.has_external_change().expect("check"));
    let conflict = laptop.apply(Command::AddProfile {
        name: "Otro".into(),
    });
    assert_eq!(conflict.map(drop).map_err(|e| e.code()), Err("conflict"));

    let reloaded = laptop.reload().expect("reload");
    assert_eq!(titles(&reloaded), ["Theirs"]);

    add_ticket(&mut laptop, "After reload");
    fs::write(fixture.path(), tabstage_store::to_json(&other)).expect("external write");
    let forced = laptop.force_save().expect("force");
    assert_eq!(titles(&forced).len(), 2);
    assert!(!laptop.has_external_change().expect("check"));
}

#[test]
fn data_location_is_this_machine_until_the_file_moves() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    assert_eq!(
        service.snapshot().data_location.kind,
        DataLocationKind::AppData
    );

    let local = tempfile::tempdir().expect("tempdir");
    let snapshot = service
        .relocate(config::data_file_in(local.path()), Relocate::UseExisting)
        .expect("relocate");

    assert_eq!(snapshot.data_location.kind, DataLocationKind::Folder);
    assert_eq!(
        snapshot.data_location.folder,
        local.path().display().to_string()
    );
}

#[test]
fn cloud_folders_are_recognized_from_their_path() {
    let kind = |path: &str| classify_location(Path::new(path), false);
    assert_eq!(
        kind("/Users/me/Library/Mobile Documents/com~apple~CloudDocs/Tabstage/workspace.json"),
        DataLocationKind::ICloudDrive
    );
    assert_eq!(
        kind("/Users/me/Dropbox/Tabstage/workspace.json"),
        DataLocationKind::Dropbox
    );
    assert_eq!(
        kind("/Users/me/Library/CloudStorage/OneDrive-Personal/workspace.json"),
        DataLocationKind::OneDrive
    );
    assert_eq!(
        kind("/Users/me/Library/CloudStorage/GoogleDrive-me@x.com/My Drive/workspace.json"),
        DataLocationKind::GoogleDrive
    );
    assert_eq!(
        kind("/home/me/sync/workspace.json"),
        DataLocationKind::Folder
    );
    assert_eq!(
        classify_location(Path::new("/anything/workspace.json"), true),
        DataLocationKind::AppData
    );
}

#[test]
fn relocate_moves_my_data_and_remembers_the_place() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    add_ticket(&mut service, "Mine");
    let local = tempfile::tempdir().expect("tempdir");
    let new_path = config::data_file_in(&local.path().join("Tabstage"));

    let snapshot = service
        .relocate(new_path.clone(), Relocate::UseExisting)
        .expect("relocate");
    add_ticket(&mut service, "After move");

    assert_eq!(snapshot.data_path, new_path.display().to_string());
    assert_eq!(fixture.config().data_path, Some(new_path.clone()));
    let moved = inspect_data_file(&new_path).expect("inspect");
    assert_eq!((moved.exists, moved.tickets), (true, 2));
    assert_eq!(
        inspect_data_file(&fixture.path()).expect("inspect").tickets,
        1
    );
}

#[test]
fn relocate_can_use_or_replace_the_data_already_there() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    add_ticket(&mut service, "Mine");
    let local = tempfile::tempdir().expect("tempdir");
    let new_path = config::data_file_in(local.path());
    fs::write(
        &new_path,
        tabstage_store::to_json(&ticket_document("Theirs")),
    )
    .expect("write");

    let used = service
        .relocate(new_path.clone(), Relocate::UseExisting)
        .expect("relocate");
    assert_eq!(titles(&used), ["Theirs"]);

    fs::write(&new_path, tabstage_store::to_json(&Document::default())).expect("write");
    service
        .relocate(new_path.clone(), Relocate::ReplaceWithMine)
        .expect("relocate");
    assert_eq!(inspect_data_file(&new_path).expect("inspect").tickets, 1);
}

#[test]
fn inspect_counts_tickets_and_notes_or_reports_missing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = config::data_file_in(dir.path());
    let missing = inspect_data_file(&path).expect("inspect");
    assert_eq!(
        (missing.exists, missing.tickets, missing.notes),
        (false, 0, 0)
    );

    let mut document = ticket_document("Parent");
    let profile = document.workspace.profiles()[0].id;
    let parent = document.workspace.profiles()[0].tickets[0].id;
    document
        .workspace
        .add_ticket(TicketPlace::Ticket(parent), "Child", None)
        .expect("child");
    document.workspace.add_note(profile, "Notes").expect("note");
    fs::write(&path, tabstage_store::to_json(&document)).expect("write");

    let found = inspect_data_file(&path).expect("inspect");
    assert_eq!((found.exists, found.tickets, found.notes), (true, 2, 1));
}

// ---- tickets --------------------------------------------------------------

#[test]
fn invalid_urls_are_rejected_and_nothing_changes() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let ticket = add_ticket(&mut service, "Work");
    let before = fs::read_to_string(fixture.path()).expect("file");

    let text = service.apply(Command::SetTicketUrl {
        ticket,
        url: "not a url".into(),
    });
    let own = service.apply(Command::SetTicketUrl {
        ticket,
        url: "file:///etc/passwd".into(),
    });

    assert_eq!(text.map(drop).map_err(|e| e.code()), Err("invalidUrl"));
    assert_eq!(own.map(drop).map_err(|e| e.code()), Err("invalidUrl"));
    assert_eq!(fs::read_to_string(fixture.path()).expect("file"), before);
}

#[test]
fn dropping_a_ticket_in_another_lane_moves_it_and_changes_its_status() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let profile = first_profile(&service);
    service
        .apply(Command::AddStatus {
            name: "In TEST".into(),
            color: ProfileColor::new(0).expect("color"),
        })
        .expect("status");
    let status = service.document.workspace.statuses()[0].id;
    add_ticket(&mut service, "First");
    let second = add_ticket(&mut service, "Second");

    service
        .apply(Command::MoveTicket {
            ticket: second,
            place: TicketPlace::Profile(profile),
            index: 0,
            lane: Some(Lane {
                status: Some(status),
            }),
        })
        .expect("move");
    assert_eq!(titles(&service.snapshot()), ["Second", "First"]);
    assert_eq!(
        service
            .document
            .workspace
            .ticket(second)
            .expect("ticket")
            .ticket
            .status,
        Some(status)
    );

    service
        .apply(Command::MoveTicket {
            ticket: second,
            place: TicketPlace::Profile(profile),
            index: 0,
            lane: Some(Lane { status: None }),
        })
        .expect("move to no status");
    assert_eq!(
        service
            .document
            .workspace
            .ticket(second)
            .expect("ticket")
            .ticket
            .status,
        None
    );
}

#[test]
fn removing_a_profile_moves_its_tickets_and_forgets_its_binding() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    let first = first_profile(&service);
    let work = add_profile(&mut service, "Trabajo");
    bind(&mut service, work, Some("com.google.Chrome"));
    add_ticket_in(&mut service, TicketPlace::Profile(work), "Kept");

    service
        .apply(Command::RemoveProfile {
            profile: work,
            move_items_to: first,
        })
        .expect("remove");

    assert_eq!(titles(&service.snapshot()), ["Kept"]);
    assert!(!fixture.config().profiles.contains_key(&work));
}

#[test]
fn tickets_open_in_their_profiles_browser() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    let work = add_profile(&mut service, "Trabajo");
    bind(&mut service, work, Some("com.google.Chrome"));
    let ticket = add_ticket_in(&mut service, TicketPlace::Profile(work), "CAR-1");
    let child = add_ticket_in(&mut service, TicketPlace::Ticket(ticket), "CAR-2");
    let bare = add_ticket_in(&mut service, TicketPlace::Ticket(ticket), "CAR-3");
    set_url(&mut service, ticket, "https://jira.dev/CAR-1");
    set_url(&mut service, child, "https://jira.dev/CAR-2");

    service.open_ticket(ticket).expect("ticket");
    let all = service.open_ticket_all(ticket).expect("all");

    assert_eq!(all.opened, 2);
    assert_eq!(
        *service.system().opened.borrow(),
        [
            "com.google.Chrome https://jira.dev/CAR-1",
            "com.google.Chrome https://jira.dev/CAR-1",
            "com.google.Chrome https://jira.dev/CAR-2",
        ]
    );
    assert_eq!(
        service.open_ticket(bare).map(drop).map_err(|e| e.code()),
        Err("invalid"),
        "a ticket without its own address has nothing to open"
    );
    assert!(matches!(
        service.open_url(work, "file:///etc/passwd"),
        Err(AppError::Url(_))
    ));
}

#[test]
fn unbound_profile_opens_in_the_system_browser_and_says_so() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    let qa = add_profile(&mut service, "QA");

    service.open_url(qa, "https://a.dev/").expect("open");

    assert_eq!(
        *service.system().opened.borrow(),
        ["org.mozilla.firefox https://a.dev/"]
    );
    let view = view(&service, qa);
    assert!(!view.is_bound);
    assert_eq!(view.browser, Some(id("org.mozilla.firefox")));
}

#[test]
fn open_ticket_focuses_an_existing_tab_on_macos() {
    let fixture = Fixture::new();
    let mut system = FakeSystem::new(Some("com.google.Chrome"));
    system.focus = Focus::Focused;
    let mut service = fixture.start_on(system, Platform::MacOs);
    let ticket = add_ticket(&mut service, "Work");
    set_url(&mut service, ticket, "https://a.dev/");

    assert_eq!(
        service.open_ticket(ticket).expect("open"),
        Opened::FocusedExisting
    );
    assert!(service.system().opened.borrow().is_empty());
}

#[test]
fn commands_deserialize_from_ui_json() {
    let parse = |json: &str| serde_json::from_str::<Command>(json).expect(json);
    let ticket = "00000000-0000-0000-0000-000000000001";
    let profile = "00000000-0000-0000-0000-0000000000c1";

    assert!(matches!(
        parse(&format!(
            r#"{{"type":"moveTicket","ticket":"{ticket}","place":{{"profile":"{profile}"}},"index":0,"lane":{{"status":null}}}}"#
        )),
        Command::MoveTicket {
            lane: Some(Lane { status: None }),
            ..
        }
    ));
    assert!(matches!(
        parse(&format!(
            r#"{{"type":"moveTicket","ticket":"{ticket}","place":{{"ticket":"{ticket}"}},"index":1}}"#
        )),
        Command::MoveTicket { lane: None, .. }
    ));
    assert!(matches!(
        parse(&format!(
            r#"{{"type":"setText","owner":{{"note":"{ticket}"}},"text":"hi"}}"#
        )),
        Command::SetText {
            owner: TextOwner::Note(_),
            ..
        }
    ));
    assert!(matches!(
        parse(r#"{"type":"addStatus","name":"Done","color":7}"#),
        Command::AddStatus { .. }
    ));
    assert!(matches!(
        parse(
            r##"{"type":"setStatusColor","status":"00000000-0000-0000-0000-000000000001","color":"#ff6a3d"}"##
        ),
        Command::SetStatusColor { .. }
    ));
    assert!(matches!(
        parse(&format!(
            r#"{{"type":"setTicketKind","ticket":"{ticket}","kind":"bug"}}"#
        )),
        Command::SetTicketKind {
            kind: TicketKind::Bug,
            ..
        }
    ));
}

// ---- files from before tickets ----------------------------------------------

const OLD_FILE: &str = r#"{"app":"tabstage-desktop","version":4,"settings":{},"workspace":{"profiles":[
  {"id":"00000000-0000-0000-0000-0000000000c1","name":"Arrive","color":3,"items":[
    {"type":"group","id":"g1","name":"In STG","color":5,"children":[
      {"type":"tab","id":"t1","url":"https://jira.dev/CAR-6100","title":"CSUI GQL to REST","ticketId":"CAR-6100"}]}]}]}}"#;

#[test]
fn an_old_file_is_set_aside_and_offered_for_import() {
    let fixture = Fixture::new();
    fs::write(fixture.path(), OLD_FILE).expect("old file");

    let mut service = fixture.start(FakeSystem::new(Some("com.google.Chrome")));

    let backup = fixture.dir.path().join("workspace.v4-backup.json");
    assert_eq!(fs::read_to_string(&backup).expect("backup"), OLD_FILE);
    assert!(fixture.path().exists(), "a new, empty file takes its place");
    let snapshot = service.snapshot();
    assert!(!snapshot.needs_data_file);
    assert_eq!(snapshot.legacy_backup, Some(backup.display().to_string()));
    assert!(titles(&snapshot).is_empty());

    let preview = service
        .preview_import(None, &HashMap::new())
        .expect("preview");
    assert_eq!(preview.tree.profiles[0].name, "Arrive");
    assert_eq!(preview.summary.roles["g1"], Role::Status);
    assert_eq!(preview.preview.statuses()[0].name, "In STG");
    assert!(
        titles(&service.snapshot()).is_empty(),
        "a preview changes nothing"
    );

    let imported = service.import(None, &HashMap::new()).expect("import");
    assert_eq!(titles(&imported), ["CSUI GQL to REST"]);
    assert_eq!(imported.legacy_backup, None);
    assert_eq!(fixture.config().legacy_backup, None);
    assert!(backup.exists(), "the old file is kept");
    drop(service);

    let restarted = fixture.start(FakeSystem::new(Some("com.google.Chrome")));
    assert_eq!(titles(&restarted.snapshot()), ["CSUI GQL to REST"]);
}

#[test]
fn the_import_can_be_dismissed_and_run_later_from_any_file() {
    let fixture = Fixture::new();
    fs::write(fixture.path(), OLD_FILE).expect("old file");
    let mut service = fixture.start(FakeSystem::new(None));

    let dismissed = service.dismiss_import().expect("dismiss");
    assert_eq!(dismissed.legacy_backup, None);
    assert_eq!(
        service
            .preview_import(None, &HashMap::new())
            .map(drop)
            .map_err(|e| e.code()),
        Err("notFound")
    );

    let other = tempfile::tempdir().expect("tempdir");
    let copy = other.path().join("tabstage-backup.json");
    fs::write(&copy, OLD_FILE).expect("copy");
    let chosen = HashMap::from([("g1".to_owned(), Role::Unwrap)]);
    let imported = service.import(Some(copy), &chosen).expect("import");
    assert_eq!(titles(&imported), ["CSUI GQL to REST"]);
    assert!(imported.workspace.statuses().is_empty());
}

#[test]
fn a_backup_name_already_taken_gets_a_number() {
    let fixture = Fixture::new();
    fs::write(fixture.dir.path().join("workspace.v4-backup.json"), "older").expect("taken");
    fs::write(fixture.path(), OLD_FILE).expect("old file");

    fixture.start(FakeSystem::new(None));

    assert!(
        fixture
            .dir
            .path()
            .join("workspace.v4-backup-2.json")
            .exists()
    );
    assert_eq!(
        fs::read_to_string(fixture.dir.path().join("workspace.v4-backup.json")).expect("kept"),
        "older"
    );
}

fn tag_cmd(name: &str, ticket: Option<TicketId>) -> Command {
    Command::AddTag {
        id: None,
        name: name.into(),
        color: ProfileColor::new(2).expect("color"),
        ticket,
    }
}

#[test]
fn add_tag_creates_and_assigns_atomically_and_rejects_duplicates() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let ticket = add_ticket(&mut service, "First");

    service.apply(tag_cmd("urgent", Some(ticket))).expect("add");
    let workspace = &service.document.workspace;
    let tag = workspace.tags()[0].id;
    assert_eq!(workspace.ticket(ticket).expect("t").ticket.tags, [tag]);

    let duplicate = service.apply(tag_cmd("URGENT", Some(ticket)));
    assert_eq!(duplicate.map(drop).map_err(|e| e.code()), Err("invalid"));

    let before = fs::read_to_string(fixture.path()).expect("file");
    let missing = service.apply(tag_cmd("later", Some(TicketId::new())));
    assert_eq!(missing.map(drop).map_err(|e| e.code()), Err("notFound"));
    assert_eq!(service.document.workspace.tags().len(), 1);
    assert_eq!(fs::read_to_string(fixture.path()).expect("file"), before);
}

#[test]
fn tag_commands_rename_recolor_toggle_and_remove() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let ticket = add_ticket(&mut service, "First");
    let child = add_ticket_in(&mut service, TicketPlace::Ticket(ticket), "Child");
    service.apply(tag_cmd("urgent", None)).expect("add");
    let tag = service.document.workspace.tags()[0].id;

    for target in [ticket, child, child] {
        service
            .apply(Command::SetTicketTag {
                ticket: target,
                tag,
                on: true,
            })
            .expect("on");
    }
    service
        .apply(Command::RenameTag {
            tag,
            name: "Urgent".into(),
        })
        .expect("rename");
    service
        .apply(Command::SetTagColor {
            tag,
            color: ProfileColor::new(5).expect("color"),
        })
        .expect("color");
    let found = service.document.workspace.tag(tag).expect("tag");
    assert_eq!(found.name, "Urgent");
    let workspace = &service.document.workspace;
    assert_eq!(workspace.ticket(child).expect("c").ticket.tags, [tag]);

    service.apply(Command::RemoveTag { tag }).expect("remove");
    let workspace = &service.document.workspace;
    assert!(workspace.tags().is_empty());
    assert!(workspace.ticket(ticket).expect("t").ticket.tags.is_empty());
    assert!(workspace.ticket(child).expect("c").ticket.tags.is_empty());

    let unknown = service.apply(Command::SetTicketTag {
        ticket,
        tag,
        on: true,
    });
    assert_eq!(unknown.map(drop).map_err(|e| e.code()), Err("notFound"));
}

#[test]
fn tag_commands_parse_from_the_ui_json() {
    let id = "00000000-0000-0000-0000-000000000001";
    let parse = |text: String| serde_json::from_str::<Command>(&text).expect("command");
    assert!(matches!(
        parse(r#"{"type":"addTag","name":"x","color":3}"#.into()),
        Command::AddTag {
            id: None,
            ticket: None,
            ..
        }
    ));
    assert!(matches!(
        parse(format!(
            r#"{{"type":"addTag","id":"{id}","name":"x","color":3,"ticket":"{id}"}}"#
        )),
        Command::AddTag {
            id: Some(_),
            ticket: Some(_),
            ..
        }
    ));
    assert!(matches!(
        parse(format!(
            r#"{{"type":"setTicketTag","ticket":"{id}","tag":"{id}","on":false}}"#
        )),
        Command::SetTicketTag { on: false, .. }
    ));
    for text in [
        format!(r#"{{"type":"renameTag","tag":"{id}","name":"y"}}"#),
        format!(r#"{{"type":"setTagColor","tag":"{id}","color":4}}"#),
        format!(r#"{{"type":"removeTag","tag":"{id}"}}"#),
    ] {
        parse(text);
    }
}

#[test]
fn bound_browser_missing_here_falls_back_and_is_flagged() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(Some("org.mozilla.firefox")));
    let work = add_profile(&mut service, "Trabajo");
    bind(&mut service, work, Some("com.google.Chrome"));
    let ticket = add_ticket_in(&mut service, TicketPlace::Profile(work), "Work");
    set_url(&mut service, ticket, "https://a.dev/");
    drop(service);

    let service =
        fixture.start(FakeSystem::new(Some("org.mozilla.firefox")).without("com.google.Chrome"));
    service.open_ticket(ticket).expect("open");

    assert_eq!(
        *service.system().opened.borrow(),
        ["org.mozilla.firefox https://a.dev/"]
    );
    let view = view(&service, work);
    assert!(view.is_bound && view.is_fallback);
}

#[test]
fn a_ticket_can_be_added_with_the_id_and_key_the_ui_chose() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let profile = first_profile(&service);
    let id: TicketId = "00000000-0000-0000-0000-000000000123".parse().expect("id");
    let add = || Command::AddTicket {
        id: Some(id),
        place: TicketPlace::Profile(profile),
        title: "Decouple".into(),
        key: Some("CAR-6210".into()),
        status: None,
        kind: None,
        tags: Vec::new(),
        url: None,
    };

    service.apply(add()).expect("add");
    let found = service
        .document
        .workspace
        .ticket(id)
        .expect("ticket")
        .ticket;
    assert_eq!(found.key.as_deref(), Some("CAR-6210"));
    assert_eq!(
        service.apply(add()).map(drop).map_err(|e| e.code()),
        Err("invalid")
    );
}

#[test]
fn restore_replaces_the_workspace_and_rejects_an_invalid_one() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let before = service.document.workspace.clone();
    let ticket = add_ticket(&mut service, "First");
    service
        .apply(Command::RemoveTicket { ticket })
        .expect("remove");

    let snapshot = service
        .apply(Command::Restore {
            workspace: before.clone(),
        })
        .expect("restore");
    assert_eq!(snapshot.workspace, before);

    let invalid = Workspace::from_parts(Vec::new(), Vec::new());
    let error = service
        .apply(Command::Restore { workspace: invalid })
        .expect_err("no profiles");
    assert_eq!(error.code(), "invalid");
    assert_eq!(service.document.workspace, before);
}

// ---- importing and merging data files ---------------------------------------

fn sample_v7() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/workspace-v7.json")
}

fn source_workspace() -> Workspace {
    read_upgraded(&sample_v7())
        .expect("sample")
        .document
        .workspace
}

fn color(index: u8) -> ProfileColor {
    ProfileColor::new(index).expect("color")
}

/// A workspace that already has a status, a tag and a profile of the sample
/// under another case, with other colors, and a ticket of its own.
fn overlapping(service: &mut AppService<FakeSystem>) -> ProfileId {
    let profile = first_profile(service);
    for command in [
        Command::RenameProfile {
            profile,
            name: "trabajo".to_owned(),
        },
        Command::SetProfileColor {
            profile,
            color: color(11),
        },
        Command::AddStatus {
            name: "to do".to_owned(),
            color: color(3),
        },
        Command::AddTag {
            id: None,
            name: "FRONTEND".to_owned(),
            color: color(4),
            ticket: None,
        },
        Command::AddTicket {
            id: None,
            place: TicketPlace::Profile(profile),
            title: "Mine".to_owned(),
            key: None,
            status: None,
            kind: None,
            tags: Vec::new(),
            url: None,
        },
    ] {
        service.apply(command).expect("setup");
    }
    profile
}

fn count_all(workspace: &Workspace) -> (usize, usize) {
    let profiles = workspace.profiles();
    (
        profiles
            .iter()
            .flat_map(|profile| &profile.tickets)
            .map(count_tickets)
            .sum(),
        profiles.iter().map(|profile| profile.notes.len()).sum(),
    )
}

/// Checks that `source`'s ticket is in `merged` with every field, its status
/// and tags matched by name.
fn assert_ticket_present(source: &Workspace, merged: &Workspace, ticket: &Ticket) {
    let found = merged
        .ticket(ticket.id)
        .unwrap_or_else(|| panic!("{} is missing", ticket.title))
        .ticket;
    let status_name = |workspace: &Workspace, status: Option<StatusId>| {
        status.map(|id| workspace.status(id).expect("status").name.to_lowercase())
    };
    let tag_names = |workspace: &Workspace, tags: &[TagId]| -> Vec<String> {
        tags.iter()
            .map(|id| workspace.tag(*id).expect("tag").name.to_lowercase())
            .collect()
    };
    assert_eq!(found.title, ticket.title);
    assert_eq!(found.key, ticket.key);
    assert_eq!(found.url, ticket.url);
    assert_eq!(found.kind, ticket.kind);
    assert_eq!(found.icon, ticket.icon);
    assert_eq!(found.note, ticket.note);
    assert_eq!(
        status_name(merged, found.status),
        status_name(source, ticket.status)
    );
    assert_eq!(
        tag_names(merged, &found.tags),
        tag_names(source, &ticket.tags)
    );
    assert_eq!(found.children.len(), ticket.children.len());
    for child in &ticket.children {
        assert_ticket_present(source, merged, child);
    }
}

#[test]
fn merging_a_v7_file_matches_by_name_and_keeps_every_field() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let profile = overlapping(&mut service);
    let source = source_workspace();
    let (source_tickets, source_notes) = count_all(&source);
    let statuses_before = service.document.workspace.statuses().len();
    let tags_before = service.document.workspace.tags().len();

    let snapshot = service
        .apply(Command::Merge {
            source: source.clone(),
        })
        .expect("merge");
    let merged = &snapshot.workspace;

    let (tickets, notes) = count_all(merged);
    assert_eq!(tickets, source_tickets + 1);
    assert_eq!(notes, source_notes);
    // Same names are reused, so only the other statuses and tags are added.
    assert_eq!(
        merged.statuses().len(),
        statuses_before + source.statuses().len() - 1
    );
    assert_eq!(merged.tags().len(), tags_before + source.tags().len() - 1);
    assert_eq!(
        merged
            .statuses()
            .iter()
            .filter(|status| status.name.to_lowercase() == "to do")
            .count(),
        1
    );
    // The existing ones keep their own color.
    assert_eq!(merged.statuses()[0].color, color(3));
    assert_eq!(merged.profiles().len(), source.profiles().len());
    assert_eq!(merged.profiles()[0].id, profile);
    assert_eq!(merged.profiles()[0].color, color(11));
    assert_eq!(merged.profiles()[0].tickets[0].title, "Mine");
    for source_profile in source.profiles() {
        for ticket in &source_profile.tickets {
            assert_ticket_present(&source, merged, ticket);
        }
        for note in &source_profile.notes {
            let (_, found) = merged.note(note.id).expect("note");
            assert_eq!(found, note);
        }
    }
    for target in source.pinned() {
        assert!(merged.pinned().contains(target));
    }
    merged.validate().expect("valid");
}

#[test]
fn merging_the_same_file_twice_changes_nothing_the_second_time() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    overlapping(&mut service);
    let source = source_workspace();
    let first = service
        .apply(Command::Merge {
            source: source.clone(),
        })
        .expect("merge")
        .workspace;

    let second = service
        .apply(Command::Merge { source })
        .expect("merge again")
        .workspace;

    assert_eq!(second, first);
}

#[test]
fn an_id_already_here_is_kept_as_it_is_and_only_new_children_come_in() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let profile = first_profile(&service);
    let mut source = Workspace::new();
    let source_profile = source.profiles()[0].id;
    let id = TicketId::new();
    source
        .add_ticket_as(id, TicketPlace::Profile(source_profile), "Theirs", None)
        .expect("ticket");
    let child = source
        .add_ticket(TicketPlace::Ticket(id), "New child", None)
        .expect("child");
    service
        .apply(Command::AddTicket {
            id: Some(id),
            place: TicketPlace::Profile(profile),
            title: "Mine".to_owned(),
            key: None,
            status: None,
            kind: None,
            tags: Vec::new(),
            url: None,
        })
        .expect("mine");

    let merged = service
        .apply(Command::Merge { source })
        .expect("merge")
        .workspace;

    let tickets = &merged.profiles()[0].tickets;
    assert_eq!(tickets.len(), 1);
    assert_eq!(tickets[0].title, "Mine");
    assert_eq!(tickets[0].children.len(), 1);
    assert_eq!(tickets[0].children[0].id, child);
}

#[test]
fn merging_an_older_copy_of_the_same_data_changes_nothing() {
    let fixture = Fixture::new();
    let current = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/workspace.json");
    fs::copy(&current, fixture.path()).expect("copy");
    let mut service = fixture.start(FakeSystem::new(None));
    let before = service.document.workspace.clone();

    let after = service
        .apply(Command::Merge {
            source: source_workspace(),
        })
        .expect("merge")
        .workspace;

    assert_eq!(after, before);
}

#[test]
fn inspecting_a_file_reads_it_in_memory_and_says_what_it_is() {
    let before = fs::read(sample_v7()).expect("sample");

    let ImportKind::Tickets(summary) = inspect_import(&sample_v7()).expect("inspect") else {
        panic!("a v7 file has tickets");
    };

    assert_eq!(summary.version, 7);
    assert_eq!(
        (summary.profiles, summary.statuses, summary.tags),
        (3, 7, 8)
    );
    assert_eq!(
        summary.describe(),
        format!(
            "Format 7 · 3 profiles · {} tickets · {} notes · 7 statuses · 8 tags",
            summary.tickets, summary.notes
        )
    );
    assert_eq!(fs::read(sample_v7()).expect("sample"), before);
}

#[test]
fn inspecting_tells_legacy_files_and_bad_files_apart() {
    let fixture = Fixture::new();
    let path = fixture.dir.path().join("x.json");
    let write = |text: &str| fs::write(&path, text).expect("write");

    write(r#"{"app":"tabstage","version":4,"workspace":{"profiles":[]}}"#);
    assert_eq!(inspect_import(&path).expect("legacy"), ImportKind::Legacy);

    write("nope");
    let error = inspect_import(&path).expect_err("not json");
    assert_eq!(
        ErrorPayload::from(&error).message,
        "file is not a Tabstage data file"
    );

    write(r#"{"app":"tabstage","version":99,"workspace":{}}"#);
    let message = ErrorPayload::from(&inspect_import(&path).expect_err("newer")).message;
    assert!(
        message.contains("newer than this app supports"),
        "{message}"
    );

    let message =
        ErrorPayload::from(&inspect_import(&fixture.dir.path().join("none.json")).expect_err("io"))
            .message;
    assert!(message.starts_with("could not access"), "{message}");
}

#[test]
fn opening_another_file_upgrades_it_on_save_and_keeps_the_original() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let other = fixture.dir.path().join("elsewhere");
    fs::create_dir_all(&other).expect("dir");
    let file = other.join("real-data.json");
    fs::copy(sample_v7(), &file).expect("copy");
    let original = fs::read(&file).expect("read");

    let snapshot = service
        .relocate(file.clone(), Relocate::UseExisting)
        .expect("relocate");
    assert_eq!(
        fs::read(&file).expect("read"),
        original,
        "opening writes nothing"
    );
    assert_eq!(snapshot.workspace, source_workspace());
    assert_eq!(fixture.config().data_path, Some(file.clone()));

    let profile = first_profile(&service);
    service
        .apply(Command::AddNote {
            id: None,
            profile,
            title: "After".to_owned(),
        })
        .expect("save");

    assert_eq!(
        fs::read(other.join("real-data.v7-backup.json")).expect("backup"),
        original
    );
    let saved = fs::read_to_string(&file).expect("read");
    assert!(saved.contains(r#""version": 8"#));
    let reloaded = FileStore::new(&file).load().expect("load").expect("doc");
    assert_eq!(
        reloaded.workspace.profiles()[0].notes.len(),
        source_workspace().profiles()[0].notes.len() + 1
    );
}

#[test]
fn add_ticket_carries_kind_tags_and_link_and_fails_whole() {
    let fixture = Fixture::new();
    let mut service = fixture.start(FakeSystem::new(None));
    let profile = first_profile(&service);
    service.apply(tag_cmd("urgent", None)).expect("tag");
    let tag = service.document.workspace.tags()[0].id;
    let add = |url: &str| Command::AddTicket {
        id: None,
        place: TicketPlace::Profile(profile),
        title: "Full".into(),
        key: Some("PAY-1".into()),
        status: None,
        kind: Some(TicketKind::Bug),
        tags: vec![tag],
        url: Some(url.into()),
    };

    let before = service.document.workspace.clone();
    assert!(service.apply(add("nope")).is_err());
    assert_eq!(service.document.workspace, before, "nothing half added");

    service.apply(add("https://example.com/x")).expect("add");
    let id = ticket_named(&service, "Full");
    let found = service.document.workspace.ticket(id).expect("ticket");
    assert_eq!(found.ticket.kind, TicketKind::Bug);
    assert_eq!(found.ticket.tags, [tag]);
    assert_eq!(
        found.ticket.url.as_ref().map(TabUrl::as_str),
        Some("https://example.com/x")
    );
}
