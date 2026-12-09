<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img src="assets/logo-light.svg" alt="Fewer: an elephant holding up a goldfish in its bowl." width="340">
  </picture>
</p>

<h3 align="center">Fewer, an elephant's memory for Claude Code: up to <!--n:t9-tokens-->97%<!--/n--> fewer tokens, up to <!--n:t9-sessions-->30<!--/n--> Claude Code sessions for the price of 1 (in API dollars). Same answers, nothing forgotten.</h3>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-6366F1?style=flat-square" alt="License: Apache 2.0"></a>
  <img src="https://img.shields.io/badge/version-1.3.0-818CF8?style=flat-square" alt="Version 1.3.0">
</p>

<!-- The hero picture goes here once it exists: assets/cartoon/hero-light.svg and assets/cartoon/hero-dark.svg, light and dark as the logo above, width 880. -->
<!-- The cartoon GIF goes here once it exists: assets/cartoon.gif, centered, width 720. -->

## Install

Works on macOS, Linux and Windows. All you need is [Claude Code](https://claude.com/claude-code).

```sh
curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh
```

It shows every change it will make, then asks you. Then open a new Claude Code chat.

Nothing leaves your computer. To remove it: `fewer uninstall`.

<details>
<summary>Windows, Homebrew and other ways</summary>

On Windows, in PowerShell:

```powershell
irm https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1 | iex
```

With Homebrew (macOS, Linux): `brew install hazemdawahi/fewer/fewer`, then `fewer install`.

Or paste this into Claude Code:

```text
Install Fewer for me: curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh -s -- --yes
```

Or start with the plugin, in a chat: `/plugin marketplace add hazemdawahi/fewer`, then
`/plugin install fewer@fewer`; its `/fewer-install` installs Fewer after asking you
([plugin/README.md](plugin/README.md)).

The install also adds Fewer's plugin (a line above the prompt with what Fewer saved, and fresh
chats when one grows long; `--no-plugin` skips it).

</details>

## Benchmark

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/headline-dark.svg">
    <img src="assets/headline-light.svg" alt="Fewer in numbers: up to 97% fewer tokens on a long review; on the 9 everyday jobs together 86% fewer tokens, 84% less in dollars, 70% less time; 216 of 216 answers right. Claude Opus 5.5, Claude Code 2.1.332, measured on GitHub's machines: 216 real runs." width="880">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/benchmark-dark.svg">
    <img src="assets/benchmark-light.svg" alt="Tokens used on the same tasks. Code tasks: Fewer 166,118 tokens (85% fewer than Claude Code alone, 1,122,500); web tasks: Fewer 42,473 (90% fewer than 407,892)." width="880">
  </picture>
</p>

<!--n:tasks-count-->9<!--/n--> tasks, run <!--n:runs-each-->12<!--/n--> times each with and without Fewer, on GitHub's clean Linux and Windows machines
(Claude Code <!--n:claude-code-version-->2.1.332<!--/n-->, <!--n:model-name-->Opus 5.5<!--/n-->). Every answer was right both ways. Each round: <!--n:rounds-tokens-->87–93%<!--/n--> fewer
tokens, and <!--n:dollars-less-->84%<!--/n--> less in dollars.

Short coding tasks save the least, and they are shown too: fixing a bug and running its test,
<!--n:t6-tokens-->60%<!--/n--> fewer tokens; finding why the tests fail, <!--n:t1-tokens-->59%<!--/n-->.

**Check it:** [round 1](https://github.com/hazemdawahi/fewer/actions/runs/45949722161) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/45953716593) · [raw results](bench/results) · [rerun it yourself](bench/README.md)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/before-after-dark.svg">
    <img src="assets/before-after-light.svg" alt="One job, before and after: review 20 files one by one (a long chat). Claude Code alone: 633,204 tokens, $1.90, 39.7 s, 40 tool calls; With Fewer: 18,807 tokens, $0.062, 6.4 s, 0 tool calls. Same answer under both." width="880">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-models-dark.svg">
    <img src="assets/bench-models-light.svg" alt="The same 9 tasks on every Claude model, Claude Code alone then with Fewer: Opus 5.5 1,530,392 then 208,591 (86% fewer); Sonnet 5.5 1,089,131 then 176,784 (84%); Haiku 5.5 3,184,582 then 177,022 (94%); Fable 5.2 1,012,647 then 176,768 (83%). Sonnet, Haiku and Fable on GitHub's clean Linux machine." width="880">
  </picture>
</p>

On Sonnet, Haiku and Fable: 79–95% less in dollars.

**Check it:** [Sonnet 5.5](https://github.com/hazemdawahi/fewer/actions/runs/46343993110) · [Haiku 5.5](https://github.com/hazemdawahi/fewer/actions/runs/46344529398) · [Fable 5.2](https://github.com/hazemdawahi/fewer/actions/runs/46345089057)

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-dark.svg">
    <img src="assets/how-it-works-light.svg" alt="Each time Claude replies, it reads your whole chat again. Fewer plugs into Claude Code: it reads ahead what you ask, makes long outputs short, and saves everything word for word in its memory, where Claude finds old details. After /clear, the new chat picks up where you left off." width="880">
  </picture>
</p>

1. Every reply, Claude Code reads your whole chat again, so a long chat costs the most.
2. Fewer gives Claude short versions of long output, and reads ahead what your message names.
3. The full text stays on your computer, word for word: Claude finds it when it needs it, and a
   fresh chat picks up where you left off.

## Use

Nothing to do: use Claude Code as usual, in any project. It uses Fewer by itself. These are for you:

| Command | What it does |
|---|---|
| `fewer tokens` | How much Fewer saved you, and how many agents you run for the price of one |
| `fewer analyze` | The Fewer map: where your tokens go, what Fewer saved, what could save more |
| `fewer off` / `fewer on` | Turn Fewer off or on |

To show your own number: `fewer badge` makes a badge for your README from your own measured saving. It runs only when you ask, and nothing is sent anywhere.

<details>
<summary>More commands</summary>

| Command | What it does |
|---|---|
| `fewer memory` | What Fewer saved, its size, and delete what you want |
| `fewer update` | Get the new version |
| `fewer subagents claude-md on` / `off` | Subagents, workflows and helpers start with your CLAUDE.md files, or not (the default) |
| `fewer tools` / `fewer tools all` | Which Claude Code tools Fewer leaves out of a chat's start, or every tool back |
| `fewer autoclear off` / `on` | Long chats: your next message goes to a fresh chat by itself, where you were carried over; long helpers and workflow agents forget their old outputs, elephant memory (Fewer's plugin; on by default) |
| `fewer threads off` / `on` | New in 1.3. Turn Claude Code's message threads off, or back on, so elephant memory can work on long helpers. Opt-in: Fewer never sets it by itself |
| `fewer notes KEY` | New in 1.3. The notes a helper wrote on its job's files, where `short_report = on` kept them out of the main chat. KEY: as the helper's report says |

In a Claude Code chat: `/fewer-tokens`, `/fewer-analyze`, `/fewer-memory`, `/fewer-off`, `/fewer-on`, `/fewer-subagents-claude-md` (and its `-on`, `-off`). With Fewer's plugin they cost no reply of Claude's.

</details>

<details>
<summary>Switches, new in 1.3</summary>

Each one is a line you add to Fewer's config, `~/.fewer/config`.

| Line | What it does | Unless you set it |
|---|---|---|
| `remember = on` | A helper's notes on the files it read are kept, and the next helper with the same job gets them in place of the unchanged files | Off |
| `short_report = on` | The main chat gets a helper's report without its notes on each file; `fewer notes KEY` prints them | Off |
| `learn = on` | The python3 program a helper ran with success is kept, and offered to the next helper with the same kind of job | Off |
| `pick = on` | A helper that only reads gets, of its job's files, the lines the job asks about; the rest are named, with the command that shows them | Off |
| `review_jobs = on` | A helper told "do not edit any file" or "change no files" counts as one that only reads, so it gets the parts of its files its job asks about | Off, but for a workflow's agents |
| `review_jobs = off` | A workflow's agent told "do not edit any file" or "change no files" counts as one that may change files, so none of its files' text is read ahead for it (as before 1.3; with `whole_reads = off` too, nothing at all) | On for a workflow's agents |
| `whole_reads = off` | A helper or workflow agent whose job asks for its files whole no longer gets, at the end of what is read ahead for it, the `fewer read` commands that read them all in one step. Without the line it gets them only when its files are too big to be read ahead whole for it and past one output together, each fits in one, five commands or fewer read them all, and `pick = on` gave it no lines | On |
| `workflow_card = off` | A message that asks for a workflow ("run one workflow", "with the Workflow tool"; not GitHub's or another tool's, as Temporal's or Airflow's) no longer gets a short card of a Workflow script's shape. Without the line Claude gets it with the message, so it writes the script in its first reply without loading the workflow-authoring guide | On |
| `ahead = off` | Nothing is read ahead, for your messages or your helpers: no `fewer read` commands and no workflow card either | On |
| `compact_tools = on` | Claude Code's own tool descriptions go in shorter at a chat's start: the same tools (Fewer's plugin) | Off |
| `helper_model = haiku` | Fewer's helpers and workflow agents run on the model you name (an alias, or a model's id), from your next `fewer on` | Off |
| `handoff_at = off` | A long helper hands its job to a fresh one at 60K tokens, or 40K past its own start where that is more. `off` stops that; a number (30000 or more) sets the point for every helper | On, at that point |

</details>

## Details

<details>
<summary>Each task</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-tasks-dark.svg">
    <img src="assets/bench-tasks-light.svg" alt="Each task, Claude Code alone then with Fewer: review 20 files one by one (a long chat) 642,263 then 21,481 (97% fewer); find two status codes in a web page 327,105 then 19,810 (94%); fix a bug, then run its test 102,028 then 40,423 (60%); read 13 files and answer 5 questions 91,691 then 25,398 (72%); add up the totals in a CSV file 91,490 then 19,615 (79%); count the errors in a log 81,415 then 20,163 (75%); a web search: when Rust 1.0 came out 80,786 then 22,663 (72%); explain the last commit 65,666 then 19,418 (70%); find why the tests fail 47,945 then 19,618 (59%). All 9 tasks: 1,530,392 then 208,591 (86%)." width="880">
  </picture>
</p>

</details>

<details>
<summary>A long workday in one chat</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-workday-dark.svg">
    <img src="assets/bench-workday-light.svg" alt="A long workday in one chat: 9 tasks, 45 messages, run twice. Claude Code alone 15,679,789 tokens; Fewer, never typing /clear, 7,320,818 (53% fewer); Fewer with /clear at each new task, 2,508,081 (84% fewer). Every answer was right." width="880">
  </picture>
</p>

**Check it:** [round 1](https://github.com/hazemdawahi/fewer/actions/runs/46611084238) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/46611096862)

</details>

<details>
<summary>The Fewer map</summary>

Fewer itself is built with Fewer on. My own map, from building it, last 30 days:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/fewer-map-dark.png">
    <img src="assets/fewer-map-light.png" alt="The Fewer map of my last 30 days: 35.9B tokens. Helpers and workflows 23.0B (1,346 agents, up to 37 at once), builds and logs 4.1B, chat replies 3.1B, fixing code 2.1B, searching 1.6B, reading code 1.3B, testing 657.4M, web 59.6M." width="720">
  </picture>
</p>

</details>

<details>
<summary>A smaller start</summary>

On by default: every step re-reads each tool's description, so Fewer leaves out the Claude Code
tools your chats of the last 30 days never used (ScheduleWakeup for `/loop`, ReportFindings for
`/code-review`, ListAgents, and Workflow once you have 10 chats). It says which when it turns on.
To keep them all: `fewer tools all`.

</details>

## FAQ

**Is my code sent anywhere?** No. Fewer has no server, no account and no telemetry: what it saves
stays in a folder on your computer (`~/.fewer`). Claude Code talks to Anthropic as it always does;
Fewer only makes what it sends shorter. `fewer --help all` lists what Fewer itself reads from the
network: the web pages and web questions Claude asks it for, and its own update.

**How do I remove it?** `fewer uninstall` takes Fewer out of Claude Code and removes its programs.
It asks before it deletes what Fewer saved.

**Why are my numbers different from the benchmark's?** The benchmark runs the same 9 tasks on
clean machines; your chats are your own mix of work. Your numbers are the ones the token card
(`fewer tokens`) and the Fewer map (`fewer analyze`) count on your computer, from your own chats.

**What about pure coding?** It saves the least there. The benchmark shows those rows too,
[under its first picture](#benchmark).

**Why not just `/clear`?** Do, when you switch tasks: Fewer carries over where you were, and the
new chat costs far less than a long one. With Fewer's plugin, a long chat does it by itself: once
it re-reads 80K tokens a reply, your next message goes to a fresh chat (`fewer autoclear off` to
stop).

<!-- A question to add after the measuring: "How is it different from Caveman or RTK?", with the picture of Fewer and the other tools. -->

## License

Free and open source, Apache 2.0: see [LICENSE](LICENSE).

---

<p align="center">If Fewer saved you tokens, a ⭐ helps others find it.</p>
