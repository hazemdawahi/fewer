<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img src="assets/logo-light.svg" alt="Fewer" width="340">
  </picture>
</p>

<h3 align="center">Fewer tokens. Nothing forgotten.</h3>

<p align="center">
  <b>Get your Claude usage back: 86% fewer tokens, the same answers.</b>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-6366F1?style=flat-square" alt="License: Apache 2.0"></a>
  <img src="https://img.shields.io/badge/version-1.2.20-818CF8?style=flat-square" alt="Version 1.2.20">
</p>

<p align="center">
  <a href="#what-is-fewer">What is it</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#benchmark">Benchmark</a> ·
  <a href="#see-it">See it</a> ·
  <a href="#install">Install</a> ·
  <a href="#use">Use</a>
</p>

---

## What is Fewer?

Fewer makes Claude Code use **86% fewer tokens**, with the same answers. Your Claude usage lasts
longer. It's free.

Fewer itself is built with Fewer on.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-dark.svg">
    <img src="assets/how-it-works-light.svg" alt="Each time Claude replies, it reads your whole chat again. Fewer plugs into Claude Code: it reads ahead what you ask, makes long outputs short, and saves everything word for word in its memory, where Claude finds old details. After /clear, the new chat picks up where you left off." width="880">
  </picture>
</p>

## Benchmark

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/benchmark-dark.svg">
    <img src="assets/benchmark-light.svg" alt="Tokens used on the same tasks. Code tasks: Fewer 166,118 tokens (85% fewer than Claude Code alone, 1,122,500); web tasks: Fewer 42,473 (90% fewer than 407,892)." width="880">
  </picture>
</p>

9 tasks, run 12 times each with and without Fewer, on GitHub's clean Linux and Windows machines
(Claude Code 2.1.332, Opus 5.5). Every answer was right both ways. Each round: 87–93% fewer
tokens, and 84% less in dollars.

**Check it:** [round 1](https://github.com/hazemdawahi/fewer/actions/runs/45949722161) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/45953716593) · [raw results](bench/results) · [rerun it yourself](bench/README.md)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-tasks-dark.svg">
    <img src="assets/bench-tasks-light.svg" alt="Each task, Claude Code alone then with Fewer: review 20 files one by one (a long chat) 642,263 then 21,481 (97% fewer); find two status codes in a web page 327,105 then 19,810 (94%); fix a bug, then run its test 102,028 then 40,423 (60%); read 13 files and answer 5 questions 91,691 then 25,398 (72%); add up the totals in a CSV file 91,490 then 19,615 (79%); count the errors in a log 81,415 then 20,163 (75%); a web search: when Rust 1.0 came out 80,786 then 22,663 (72%); explain the last commit 65,666 then 19,418 (70%); find why the tests fail 47,945 then 19,618 (59%). All 9 tasks: 1,530,392 then 208,591 (86%)." width="880">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-models-dark.svg">
    <img src="assets/bench-models-light.svg" alt="The same 9 tasks on every Claude model, Claude Code alone then with Fewer: Opus 5.5 1,530,392 then 208,591 (86% fewer); Sonnet 5.5 1,089,131 then 176,784 (84%); Haiku 5.5 3,184,582 then 177,022 (94%); Fable 5.2 1,012,647 then 176,768 (83%). Sonnet, Haiku and Fable on GitHub's clean Linux machine." width="880">
  </picture>
</p>

On Sonnet, Haiku and Fable: 79–95% less in dollars.

**Check it:** [Sonnet 5.5](https://github.com/hazemdawahi/fewer/actions/runs/46343993110) · [Haiku 5.5](https://github.com/hazemdawahi/fewer/actions/runs/46344529398) · [Fable 5.2](https://github.com/hazemdawahi/fewer/actions/runs/46345089057) · [rerun it yourself](bench/README.md)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-workday-dark.svg">
    <img src="assets/bench-workday-light.svg" alt="A long workday in one chat: 9 tasks, 45 messages, run twice. Claude Code alone 15,679,789 tokens; Fewer, never typing /clear, 7,320,818 (53% fewer); Fewer with /clear at each new task, 2,508,081 (84% fewer). Every answer was right." width="880">
  </picture>
</p>

**Check it:** [round 1](https://github.com/hazemdawahi/fewer/actions/runs/46611084238) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/46611096862) · [rerun it yourself](bench/README.md)

## See it

`fewer analyze` shows where your Claude Code tokens go, and what to switch on to save more. Mine,
from building Fewer, last 30 days:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/fewer-map-dark.png">
    <img src="assets/fewer-map-light.png" alt="The Fewer map of my last 30 days: 35.9B tokens. Helpers and workflows 23.0B (1,346 agents, up to 37 at once), builds and logs 4.1B, chat replies 3.1B, fixing code 2.1B, searching 1.6B, reading code 1.3B, testing 657.4M, web 59.6M." width="720">
  </picture>
</p>

## Install

Works on macOS, Linux and Windows. All you need is [Claude Code](https://claude.com/claude-code).

```sh
curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1 | iex
```

It shows every change it will make, then asks you. It also adds Fewer's plugin (a line above the
prompt with what Fewer saved, and fresh chats when one grows long; `--no-plugin` skips it). Then
open a new Claude Code chat.

Or with Homebrew (macOS, Linux): `brew install hazemdawahi/fewer/fewer`, then `fewer install`.

Or paste this into Claude Code:

```text
Install Fewer for me: curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh -s -- --yes
```

Or start with the plugin, in a chat: `/plugin marketplace add hazemdawahi/fewer`, then
`/plugin install fewer@fewer`; its `/fewer-install` installs Fewer after asking you
([plugin/README.md](plugin/README.md)).

**Update:** `fewer update` &nbsp;·&nbsp; **Remove:** `fewer uninstall`

## Use

Use Claude Code as usual, in any project: it uses Fewer by itself. These are for you:

| Command | What it does |
|---|---|
| `fewer tokens` | How much Fewer saved you, and how many agents you run for the price of one |
| `fewer analyze` | The Fewer map: where your tokens go, what Fewer saved, what could save more |
| `fewer memory` | What Fewer saved, its size, and delete what you want |
| `fewer off` / `fewer on` | Turn Fewer off or on |
| `fewer subagents claude-md on` / `off` | Subagents, workflows and helpers start with your CLAUDE.md files, or not (the default) |
| `fewer tools` / `fewer tools all` | Which Claude Code tools Fewer leaves out of a chat's start, or every tool back |
| `fewer autoclear off` / `on` | Long chats: your next message goes to a fresh chat by itself, where you were carried over; long helpers and workflow agents forget their old outputs, elephant memory (Fewer's plugin; on by default) |
| `fewer threads off` / `on` | Turn Claude Code's message threads off, or back on, so elephant memory can work on long helpers. Opt-in: Fewer never sets it by itself |

In a Claude Code chat: `/fewer-tokens`, `/fewer-analyze`, `/fewer-memory`, `/fewer-off`, `/fewer-on`, `/fewer-subagents-claude-md` (and its `-on`, `-off`). With Fewer's plugin they cost no reply of Claude's.

A smaller start, on by default: every step re-reads each tool's description, so Fewer leaves out
the Claude Code tools your chats of the last 30 days never used (ScheduleWakeup for `/loop`,
ReportFindings for `/code-review`, ListAgents, and Workflow once you have 10 chats). It says which
when it turns on. To keep them all: `fewer tools all`.

When you switch tasks, type `/clear`: Fewer carries over where you were, and the new chat costs
far less than a long one. With Fewer's plugin, a long chat does it by itself: once it re-reads
80K tokens a reply, your next message goes to a fresh chat (`fewer autoclear off` to stop).

## License

Apache 2.0. See [LICENSE](LICENSE).

---

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img src="assets/logo-light.svg" alt="Fewer" width="200">
  </picture>
</p>

<p align="center"><b>Saved you tokens?</b> A star helps other Claude Code users find Fewer.</p>
