# Contributing to Fewer

Small pull requests with a test are welcome.

## Build

Fewer is two programs: the Rust CLI in `search/` and the Claude Code plugin in `plugin/`.

```sh
cargo build --release            # at the root
cd search && cargo build --release
```

Use `FEWER_DEV=1` when you run what you built, so it never touches your own `~/.claude` or `~/.fewer`.

## Test

```sh
cd search && cargo test          # about 3 minutes
claude plugin test               # the plugin (needs Claude Code)
python3 bench/pictures.py --check
```

The checks in `search/checks/` run on made-up data, each with a made-up home folder
(`safe_env.py`). Each file starts with what it runs and what it needs:

- `install_check.py`: needs only the built `fewer`. Run it when `install.rs`, `savers.rs` or `hook.rs` change.
- `plugin_check.py`, `short_report_check.py`, `start_check.py`, `oldchat_check.py`: need a real Claude Code program (version in the file's top) and a made-up API. Run `plugin_check.py` when `plugin/` changes.
- `add_check.py`, `catalog_check.py`, `dna_check.py`, `mcp_check.py`, `memory_check.py`, `readonly_check.py`: need copies of the Loghub `*_2k` logs.
- The others (`hooks_check.py`, `tokens_check.py`, `web_check.py`, ...) need only the built programs.
- `plugin_windows_check.py`: Windows only, run by GitHub.

New Rust code must also compile for Windows.

## Rules a change keeps

- It never makes any job's savings worse, and never makes an answer wrong.
- A published number comes only from `bench/bench.py` run on GitHub's machines.
- A number nobody measured is not written.
- A test is edited only when the behaviour it holds is meant to change.
- Nothing leaves the person's computer.

## Benchmark

See [bench/README.md](bench/README.md). It uses your Claude usage, so try it small first.

## Report a problem

Open an issue and paste:

- the output of `fewer --version`
- your system (for example macOS 15, Ubuntu 24.04, Windows 11)
- the command you ran and what it printed

Never paste a chat's words or a secret.
