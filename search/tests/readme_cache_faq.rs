//! The README's question on Claude Code's own cache-life switches (README.md, the paragraph that
//! names `CLAUDE_CODE_MESSAGES_PROMPT_CACHE_TTL`): it offers only the messages' switch and warns
//! against the all-5-minutes one (that one gives the shared start 5 minutes too, so runs 5 to 60
//! minutes apart write it again, and a person's own chat with the same start can pay for it as a
//! 1-hour write instead of a read); it names the waits that make a run with no person in it pay
//! again; it says whose dollars the saving is in; its figure is the messages-only one from the
//! records; and it wraps like the README around it. Nothing runs.

use std::path::Path;

fn entry() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let text = std::fs::read_to_string(root.join("README.md")).expect("README.md reads").replace("\r\n", "\n");
    let found: Vec<&str> = text.split("\n\n").filter(|p| p.contains("CLAUDE_CODE_MESSAGES_PROMPT_CACHE_TTL")).collect();
    assert_eq!(found.len(), 1, "one README paragraph names the messages' switch");
    found[0].to_string()
}

fn flat(e: &str) -> String {
    e.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_all_five_minutes_switch_is_only_warned_against() {
    let e = flat(&entry());
    assert_eq!(e.matches("CLAUDE_CODE_PROMPT_CACHE_TTL=5m").count(), 1, "{e}");
    assert!(e.contains("Do not use `CLAUDE_CODE_PROMPT_CACHE_TTL=5m`"), "{e}");
}

#[test]
fn the_waits_that_cost_again_are_named() {
    let e = flat(&entry());
    for wait in ["a person thinking", "a Bash over 5 minutes", "background work", "a workflow", "a long helper", "ScheduleWakeup"] {
        assert!(e.contains(wait), "{wait} not named: {e}");
    }
    // (with the messages' switch the shared start keeps its hour: a late wait writes the messages again, not the whole chat)
    assert!(!e.contains("whole chat"), "{e}");
}

#[test]
fn it_says_whose_dollars_the_saving_is_in() {
    let e = flat(&entry());
    for said in ["`total_cost_usd`", "already pays the 5-minute price", "flat fee", "is not checked"] {
        assert!(e.contains(said), "{said} not said: {e}");
    }
    assert!(!e.contains("? Yes"), "{e}");
}

#[test]
fn its_figure_is_the_messages_only_one() {
    // (the records, the shared start's writes kept at 2 times: 11.4% with Fewer, 11.7% without;
    // 10 to 12% took in all the writes, 12.5% without Fewer)
    let e = flat(&entry());
    assert!(e.contains("by about 11%"), "{e}");
    assert!(!e.contains("10 to 12%"), "{e}");
}

#[test]
fn it_wraps_like_the_readme_around_it() {
    for line in entry().lines() {
        assert!(line.chars().count() <= 101, "{} characters: {line}", line.chars().count());
    }
}
