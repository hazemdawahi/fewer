//! What Fewer saved (1.3, src/saved.rs) through the program: `fewer tokens --json` holds the
//! card's count, and with no chat in the last days it says there is none to count (never a saving
//! it did not count). The count itself is the unit tests' (src/saved.rs), and end to end on
//! made-up chats against a count of its own in Python: checks/saved_check.py, which this test
//! holds to the card's words and the plugin's marks.
//!
//! The store and Claude Code's folder live in the target folder's tmp/ (CARGO_TARGET_TMPDIR),
//! never the home folder; each command gets an environment built from nothing, with HOME a folder
//! there.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn the_card_counts_what_fewer_saved_and_its_check_does_too() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("saved-cli-{}", std::process::id()));
    let (home, store, claude) = (root.join("home"), root.join("store"), root.join("claude"));
    for d in [&home, &store, &claude.join("projects")] {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(store.join("config"), "dna = off\nsessions = on\nsavers.on = 2026-11-23T18:00:00\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fewer"))
        .args(["tokens", "--json"])
        .current_dir(&home)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("FEWER_HOME", &store)
        .env("FEWER_CLAUDE_DIR", &claude)
        .env("FEWER_TEST_NO_PACK", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && text.contains("\"saved\":{\"days\":7,\"used\":0,\"saved\":0,\"lost\":0,") && text.contains("\"chats\":0"), "{out:?}");
    let _ = fs::remove_dir_all(&root);
    // the check against Python's own count looks for the card's first line, the plugin's marks and
    // Claude Code's line for the message Fewer's own /clear held back
    let check = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("search/checks/saved_check.py")).unwrap();
    assert!(check.contains("fewer saved you") && check.contains("saved-marks.jsonl") && check.contains("Prompt dropped by a hook: Fewer: this chat re-reads"), "checks/saved_check.py does not count what saved.rs counts");
}
