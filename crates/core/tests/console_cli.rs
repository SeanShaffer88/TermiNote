use std::{
    path::Path,
    process::{Command, Output},
};

fn cli(notebook: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_terminote-cli"))
        .env("TERMINOTE_DATA", notebook)
        .args(args)
        .output()
        .expect("run console executable")
}

#[test]
fn console_cli_returns_piped_json_without_opening_the_desktop() {
    let temp = tempfile::tempdir().unwrap();
    let notebook = temp.path().join("notes with spaces");
    let help = cli(&notebook, &["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--json"));
    assert!(!notebook.exists());

    let unknown = cli(&notebook, &["not-a-command"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    assert!(!notebook.exists());

    let added = cli(&notebook, &["add", "Planning", "--body", "meeting notes"]);
    assert!(added.status.success(), "{added:?}");
    let report = cli(&notebook, &["search", "meeting notes", "--json"]);
    assert!(report.status.success(), "{report:?}");
    assert!(report.stderr.is_empty());
    let notes: serde_json::Value = serde_json::from_slice(&report.stdout).unwrap();
    assert_eq!(notes.as_array().unwrap().len(), 1);
    assert_eq!(notes[0]["title"], "Planning");
    assert_eq!(notes[0]["body"], "meeting notes");

    let lock = terminote_core::acquire_data_lock(&notebook).unwrap();
    let blocked = cli(&notebook, &["list", "--json"]);
    assert_eq!(blocked.status.code(), Some(1));
    assert!(blocked.stdout.is_empty());
    drop(lock);
    assert!(cli(&notebook, &["list", "--json"]).status.success());
}
