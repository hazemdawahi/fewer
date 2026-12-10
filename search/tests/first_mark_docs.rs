//! The first request's cache mark as the docs tell it (README.md's `first_mark` row, the plugin's
//! README and the plugin's own comment) against what the plugin does (plugin/hooks/fewer.mjs):
//! the betas-off variable, not the command line, decides where Claude Code's mark sits (W8_FACTS),
//! and the second request is marked again past FIRST_MARK_REACH blocks, so not every later request
//! goes as it came. No Claude Code runs.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_docs_tell_the_first_mark_as_the_plugin_does_it() {
    let plugin = read("plugin/hooks/fewer.mjs");
    let reach = plugin.lines().find_map(|l| l.strip_prefix("export const FIRST_MARK_REACH = ")).expect("FIRST_MARK_REACH").trim().to_string();
    // (README.md's entry: from its name in bold to the next switch's name)
    let readme = read("README.md");
    let row = readme.split("**`first_mark = off`**").nth(1).and_then(|s| s.split("\n**`").next()).expect("README.md's first_mark entry").replace('\n', " ");
    let own = read("plugin/README.md");
    let section = own.split("## The first request's cache mark").nth(1).and_then(|s| s.split("\n## ").next()).expect("the plugin README's section").replace('\n', " ");
    let comment = plugin.split("// The first mark: the chat's first request with one more cache mark").nth(1).and_then(|s| s.split("export const FIRST_MARK_DIR").next()).expect("the plugin's comment").replace("\n// ", " ");
    for (name, text) in [("README.md", row.as_str()), ("plugin/README.md", section.as_str()), ("fewer.mjs", comment.as_str())] {
        // (the cause: the betas off, not the message on the command line)
        assert!(text.contains("CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1"), "{name}: {text}");
        assert!(!text.to_lowercase().contains("started with its message on the command line") && !text.contains("as SlopCodeBench and Fewer's own benchmark start it"), "{name}: {text}");
        // (a run cut short after its first reply is not seen)
        assert!(text.contains("--max-turns 1"), "{name}: {text}");
    }
    // (the second request marked again past FIRST_MARK_REACH blocks: no doc says every later
    // request goes as it came)
    for (name, text) in [("README.md", row.as_str()), ("plugin/README.md", section.as_str())] {
        assert!(text.contains(&format!("more than {reach} blocks")), "{name}: {text}");
        assert!(!text.contains("every later request go"), "{name}: {text}");
    }
}
