//! Imports a real data file from before tickets without touching it: point
//! `TABSTAGE_DATA_FILE` at a copy and run
//!
//! ```sh
//! TABSTAGE_DATA_FILE=/tmp/copy.json cargo test -p tabstage-store --test real_file -- --ignored --nocapture
//! ```

use std::collections::HashMap;
use std::fs;

use tabstage_core::Workspace;

#[test]
#[ignore = "reads the file named by TABSTAGE_DATA_FILE"]
fn imports_a_real_data_file() {
    let path = std::env::var("TABSTAGE_DATA_FILE").expect("set TABSTAGE_DATA_FILE");
    let text = fs::read_to_string(&path).expect("read data file");

    let tree = tabstage_store::read_legacy(&text).expect("read old file");
    let mut workspace = Workspace::new();
    let summary =
        tabstage_store::import_legacy(&mut workspace, &tree, &HashMap::new()).expect("import");

    let status = |id| {
        workspace
            .statuses()
            .iter()
            .find(|status| Some(status.id) == id)
            .map_or("No status", |status| status.name.as_str())
    };
    for profile in workspace.profiles() {
        println!("profile {}", profile.name);
        for ticket in &profile.tickets {
            println!(
                "  [{:<16}] {:<10} {}",
                status(ticket.status),
                ticket.key.as_deref().unwrap_or("-"),
                ticket.title
            );
            for child in &ticket.children {
                println!(
                    "      └ {:<10} {}",
                    child.key.as_deref().unwrap_or("-"),
                    child.title
                );
            }
        }
        for note in &profile.notes {
            println!("  note: {}", note.title);
        }
    }
    println!(
        "statuses={} tickets={} notes={} links={}",
        summary.statuses, summary.tickets, summary.notes, summary.links
    );
    workspace.validate().expect("valid");
}

/// Opens a copy of `TABSTAGE_DATA_FILE` in a temp folder and saves it. An
/// older file must leave a byte-identical backup and reload to the same
/// document. The original is only read.
#[test]
#[ignore = "reads the file named by TABSTAGE_DATA_FILE"]
fn saving_a_real_file_keeps_an_exact_backup() {
    let source = std::env::var("TABSTAGE_DATA_FILE").expect("set TABSTAGE_DATA_FILE");
    let original = fs::read(&source).expect("read data file");
    let version = serde_json::from_slice::<serde_json::Value>(&original)
        .ok()
        .and_then(|value| value["version"].as_u64())
        .expect("a version number");

    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("workspace.json");
    fs::write(&path, &original).expect("copy");

    let mut store = tabstage_store::FileStore::new(&path);
    let loaded = store.load().expect("load").expect("document");
    store.save(&loaded).expect("save");

    if version < u64::from(tabstage_store::FORMAT_VERSION) {
        let backup = dir.path().join(format!("workspace.v{version}-backup.json"));
        assert_eq!(fs::read(backup).expect("backup"), original);
    } else {
        assert!(
            !dir.path()
                .join(format!("workspace.v{version}-backup.json"))
                .exists()
        );
    }
    let reloaded = tabstage_store::FileStore::new(&path)
        .load()
        .expect("reload")
        .expect("document");
    assert_eq!(reloaded, loaded);
    assert_eq!(fs::read(&source).expect("read data file"), original);
}
