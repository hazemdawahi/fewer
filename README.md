<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img src="assets/logo-light.svg" alt="Fewer: an elephant holding up one page with its trunk, one line on the page lit." width="340">
  </picture>
</p>

<h3 align="center">Fewer, an elephant's memory for Claude Code: up to <!--n:t9-tokens-->97%<!--/n--> fewer tokens, up to <!--n:t9-sessions-->30<!--/n--> Claude Code sessions for the price of 1 (in API dollars). Same answers, nothing forgotten.</h3>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-6366F1?style=flat-square" alt="License: Apache 2.0"></a>
  <img src="https://img.shields.io/badge/version-1.3.0-818CF8?style=flat-square" alt="Version 1.3.0">
</p>

<p align="center">
  <a href="#install">Install</a> · <a href="#benchmark">Benchmark</a> · <a href="#how-it-works">How it works</a> · <a href="#use">Use</a> · <a href="#faq">FAQ</a>
</p>

<p align="center">
  <img src="assets/race.gif" alt="The same job in two terminals, replayed from two measured benchmark runs. Above the left pane, Claude Code alone, drawn as a little terminal whose glass head holds a goldfish for a brain, beside its Claude Code name tag; above the right pane, the elephant, Fewer. Claude Code alone is still counting tokens long after Claude Code with Fewer has finished, and both give the same answer." width="800">
</p>

<p align="center">One real job, a long review, run both ways. Same answer.</p>

## Install

Works on macOS, Linux and Windows. All you need is [Claude Code](https://claude.com/claude-code).

```sh
curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh
```

1. Run it. It shows every change it will make, then asks you.
2. Open a new Claude Code chat and work as usual: Claude Code uses Fewer by itself.
3. After a few chats, `fewer tokens` shows what it saved.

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

A long chat is where Fewer saves the most: the two terminals at the top are one long review.

| Job | Fewer tokens | In dollars |
|---|---|---|
| <!--n:tasks-count-->9<!--/n--> everyday jobs | <!--n:rounds-tokens-->89–94%<!--/n--> | <!--n:dollars-less-->83–91%<!--/n--> less |
| Short job: failing tests | <!--n:t1-tokens-->62–66%<!--/n--> | |
| Short job: fix a bug | <!--n:t6-tokens-->39–70%<!--/n--> | |
| Pure coding, without the plugin: SlopCodeBench | <!--n:scb-5-tokens-->36% and 65%<!--/n--> | <!--n:scb-5-dollars-->3% more and 28% less<!--/n--> |

Short jobs save the least. SlopCodeBench is not our test.
In VS Code, `fewer web` cannot run, so web jobs save less (numbers under More).

Each job ran <!--n:runs-each-->12<!--/n--> times with and without Fewer, on GitHub's clean Linux and Windows machines, in Claude Code <!--n:claude-code-version-->2.1.332<!--/n--> with <!--n:model-name-->Opus 5.5<!--/n-->. We checked each answer. <!--n:main-right-->Every answer was right both ways<!--/n-->.

**Check it:** [round 1](https://github.com/hazemdawahi/fewer/actions/runs/48390968201) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/48390974180) · [raw results](bench/results) · [rerun it yourself](bench/README.md)

<details>
<summary>More: one job before and after, every Claude model, the VS Code way</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/headline-dark.svg">
    <img src="assets/headline-light.svg" alt="Fewer in numbers: up to 97% fewer tokens on a long review; on the 9 everyday jobs together, each round, 89–94% fewer tokens, 83–91% less in dollars, 64–69% less time; 216 of 216 answers right. Claude Opus 5.5, Claude Code 2.1.332, measured on GitHub's machines: 216 real runs." width="880">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/benchmark-dark.svg">
    <img src="assets/benchmark-light.svg" alt="Tokens used on the same tasks. Code tasks: Fewer 141,476 tokens against 1,545,108 alone (each round 88–94% fewer); web tasks: Fewer 34,259 against 378,099 (each round 89–93% fewer)." width="880">
  </picture>
</p>

Fewer with its plugin, installed as you install it, used the same tokens within <!--n:plugin-within-->1%<!--/n-->, with <!--n:plugin-right-->every answer right<!--/n-->.

**Web jobs.** The saving holds where your settings already let Claude Code's WebFetch read the site without asking: Fewer reads a page itself only then. The rounds shown ran before Fewer held its own web reading to those rules; its new rounds give both sides WebFetch and WebSearch for every site (Claude Code alone by `--allowedTools`, Fewer by the same rules in its settings). With no such rule (Claude Code's default; a "Yes" given once saves none), Claude uses Claude Code's own WebFetch and the web saving is about what the VS Code rows below show (not measured in a terminal).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/before-after-dark.svg">
    <img src="assets/before-after-light.svg" alt="One job, before and after: review 20 files one by one (a long chat). Claude Code alone: 1,116,089 tokens, $1.97, 24.1 s, 39 tool calls; With Fewer: 15,948 tokens, $0.060, 5.1 s, 0 tool calls. Same answer under both." width="880">
  </picture>
</p>

These are the same two runs as the two terminals at the top.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-models-dark.svg">
    <img src="assets/bench-models-light.svg" alt="The same 9 tasks on every Claude model, Claude Code alone then with Fewer, each round's saving: Opus 5.5 1,620,196 then 148,141 (89–92% fewer); Sonnet 5.5 1,302,817 then 148,010 (88.1–88.5%); Haiku 5.5 3,442,389 then 157,191 (95–96%); Fable 5.2 990,708 then 147,888 (85%, one round). Every answer right but: Sonnet 5.5 alone, 53 of 54; Haiku 5.5 with Fewer, 53 of 54." width="880">
  </picture>
</p>

Each model's rounds, in tokens: Sonnet 5.5 <!--n:sonnet-tokens-->88.1–88.5%<!--/n--> fewer, Haiku 5.5 <!--n:haiku-tokens-->95–96%<!--/n-->,
Fable 5.2 <!--n:fable-tokens-->85%<!--/n--> from <!--n:fable-rounds-->one round<!--/n--> (the second round stopped at our plan's weekly Fable limit, and
is left out). In dollars: <!--n:models-dollars-->82–96%<!--/n--> less. Haiku with Fewer had <!--n:haiku-right-->53 of 54<!--/n--> answers right.

**Check it:** Sonnet 5.5 [round 1](https://github.com/hazemdawahi/fewer/actions/runs/48381857745) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/48381883257) · Haiku 5.5 [round 1](https://github.com/hazemdawahi/fewer/actions/runs/48381865120) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/48381889490) · Fable 5.2 [round 1](https://github.com/hazemdawahi/fewer/actions/runs/48381871064)

**Started the way the VS Code extension starts Claude Code.** Most people run Claude Code in VS Code. There, a long chat with work in the background saves the most tokens, but little in dollars.

<!--n:vscode-->

| Job, the VS Code way | Fewer tokens, each round | Less in dollars, each round | Runs a round | Answers right |
|---|---|---|---|---|
| One person's way of working: a long chat, a command and a helper in the background, 11 short questions (one on the web), with the fresh chat while work runs (`busy = fresh`) | 64% and 64% | 5% and 3% | 1 (two rounds) | 2 of 2 alone, 2 of 2 with Fewer |
| One person's way of working: a long chat, a command and a helper in the background, 11 short questions (one on the web), Fewer 1.3 before its new default | 42% and 42% | 6% and 6% | 1 (two rounds) | 2 of 2 alone, 2 of 2 with Fewer |
| A web search: when Rust 1.0 came out | 19% and 19% | 53% and 23% | 3 (two rounds) | 6 of 6 alone, 6 of 6 with Fewer |
| Find two status codes in a web page | 14% and 14% | 37% and 22% | 3 (two rounds) | 6 of 6 alone, 6 of 6 with Fewer |

<!--/n-->

</details>

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-dark.svg">
    <img src="assets/how-it-works-light.svg" alt="Without Fewer, Claude Code (a little terminal with a goldfish for a brain) is buried in chat papers, because every reply it rereads the whole chat. With Fewer, the elephant hands Claude Code a short version instead, and the full text stays on your computer, word for word." width="880">
  </picture>
</p>

Claude Code sends the whole chat again with every reply: every file it opened, every test log, every web page. In a long chat, that re-reading is most of what you spend. Fewer cuts it four ways:

- **Short versions.** A long output (a test run, a log, a file, a web page) reaches Claude in short. The full text stays on your computer, word for word, and Claude gets any part back when it needs it.
- **Read-ahead.** The files your message names are read before Claude asks, so it often answers in one step.
- **Fresh chats.** With Fewer's plugin, once a chat re-reads 80K tokens a reply, your next message goes to a fresh chat that picks up where you left off.
- **Lighter helpers.** A helper that runs long hands its job to a fresh one, so it does not drag its whole history along.

<details>
<summary>The cartoon: the goldfish and the elephant</summary>

<p align="center">
  <img src="assets/cartoon.gif" alt="A cartoon: chat papers pile up on Claude Code, a small terminal whose glass head holds a goldfish for a brain; the goldfish goes dizzy and asks: wait, what were we doing? The elephant, Fewer, vacuums the papers up, and when the terminal asks for one page, sneezes back exactly that page; the goldfish is happy. Fewer tokens. Nothing forgotten." width="720">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/cartoon/hero-dark.svg">
    <img src="assets/cartoon/hero-light.svg" alt="Claude Code, drawn as a small terminal whose head is a glass dome shaped like a brain with a goldfish swimming in it, is buried in chat papers under a name tag that says Claude Code, while the elephant, Fewer, holds out the one exact page it needs." width="880">
  </picture>
</p>

<p align="center">The goldfish: a chat that reads everything again at every reply. The elephant: Fewer, which keeps it all and hands back the exact page.</p>

</details>

## Use

Nothing to do: use Claude Code as usual, in any project. It uses Fewer by itself. These are for you:

| Command | What it does |
|---|---|
| `fewer tokens` | What Fewer saved you, counted from your own chats |
| `fewer tokens --why` | The same, with every count: where your tokens go, and how the saving is counted |
| `fewer analyze` | The Fewer map: where your tokens go, what Fewer saved, what could save more |
| `fewer off` / `fewer on` | Turn Fewer off or on |

To show your own number: `fewer badge` makes a badge for your README from your own measured saving. It runs only when you ask, and nothing is sent anywhere.

<details>
<summary>More commands</summary>

| Command | What it does |
|---|---|
| `fewer memory` | What Fewer saved, its size, and delete what you want |
| `fewer update` | Get the new version, and update Fewer's plugin in Claude Code if you have it (`--no-plugin` leaves it) |
| `fewer claude-md on` / `off` | Helpers and workflow agents read your CLAUDE.md files (the default), or start without them |
| `fewer tools` / `fewer tools all` | Which Claude Code tools Fewer leaves out of a chat's start, or every tool back |
| `fewer autoclear off` / `on` | Long chats: your next message goes to a fresh chat by itself, where you were carried over; long helpers and workflow agents forget their old outputs, elephant memory (Fewer's plugin; on by default) |
| `fewer threads off` / `on` | New in 1.3. Turn Claude Code's message threads off, or back on, so elephant memory can work on long helpers. Opt-in: Fewer never sets it by itself |
| `fewer notes KEY` | New in 1.3. The notes a helper wrote on its job's files, where `short_report = on` kept them out of the main chat. KEY: as the helper's report says |

In a Claude Code chat: `/fewer-tokens`, `/fewer-analyze`, `/fewer-memory`, `/fewer-off`, `/fewer-on`, `/fewer-claude-md` (and its `-on`, `-off`; the old names `fewer subagents claude-md` and `/fewer-subagents-claude-md` still work). With Fewer's plugin they cost no reply of Claude's.

</details>

<details>
<summary>Switches, new in 1.3</summary>

Each one is a line you add to Fewer's config, `~/.fewer/config`. Most people need none of them.

**Off unless you add the line:**

- `remember = on`: keeps a helper's notes on the files it read, and gives them to the next helper with the same job in place of the unchanged files.
- `short_report = on`: the main chat gets a helper's report without its notes on each file. `fewer notes KEY` prints them.
- `learn = on`: keeps the python3 program a helper ran with success, and offers it to the next helper with the same kind of job.
- `pick = on`: a helper that only reads gets, of its job's files, just the lines the job asks about. The rest are named, with the command that shows them.
- `review_jobs = on`: a helper told "do not edit any file" or "change no files" counts as one that only reads, so it gets the parts of its files its job asks about. Already on for a workflow's agents.
- `skills = all`: every skill keeps its description in Claude's start. Without the line, Fewer lists skills by name only.
- `safe_skills = part`: `fewer skill` gives a SKILL.md past 12,000 bytes in part (its start, headings, steps, rules and the sections closest to the job), and names each piece it left out.
- `defer_tools = on`: Claude Code's Agent tool goes by name only until a job needs it. Being measured.
- `helper_model = haiku`: Fewer's helpers and workflow agents run on the model you name, from your next `fewer on`.
- `ahead_small_first = on`: when a table your message names finds no room in the read-ahead beside a big file, tables under 8 KB go in whole first. This can push other files out.
- `machine_line = tables`: every message that names a CSV or TSV gets the two lines on what the machine has, whatever it asks.
- `helper_window = 200000`: a workflow's agents use Claude Code's own compaction at that many tokens (100000 or more), from your next `fewer on`. Not measured yet.
- `one_message = on`: asks Claude to make a job's changes to several files in one message, with the command that checks them last. Being measured.
- `one_copy = on`: asks Claude to change a program it wrote in its own file, not as a copy under a new name. Being measured.
- `main_memory = on`: deep mode. In one long turn, the main chat's old tool outputs are left out of what Claude reads once the chat reads 40,000 tokens. Only with `fewer threads off`.
- `main_memory_beta = on`: with deep mode on, the plugin sends the context-management beta itself where Claude Code sends none. On Anthropic's own API only.
- `main_thinking = N`: with deep mode on, old thinking is left out too, keeping the N newest thinking turns. Not proven yet.

**On unless you add the line (each of these turns something off):**

- `review_jobs = off`: a workflow's agent told "do not edit any file" counts as one that may change files, so none of its files' text is read ahead for it.
- `whole_reads = off`: a helper whose job asks for its files whole no longer gets the `fewer read` commands that read them all in one step.
- `workflow_card = off`: a message that asks for a workflow no longer gets a short card of a Workflow script's shape.
- `ahead = off`: nothing is read ahead, for your messages or your helpers.
- `web_note = off`: a message that asks the web, where no rule lets Claude Code read that site without asking, no longer gets the line saying `fewer web` cannot read it there.
- `compact_tools = off`: Claude Code's own tool descriptions go whole again, as Claude Code wrote them. Without the line, Fewer's plugin sends them shorter.
- `safe_skills = off`: `fewer skill` cuts a long skill as before: past 6,000 bytes, its start and the sections closest to the job. A step the job needs can be left out.
- `short_filtered = off`: a long build, test, lint or install output that the command's own `tail` let through still long comes to Claude whole. Without the line it comes in short.
- `first_mark = off`: every request goes as Claude Code wrote it. Without the line, where Claude Code's experimental betas are off, the first request of a job that changes the project gets one more cache mark.
- `defer_list = off`: while Agent goes by name only (`defer_tools = on`), the list of agent types stays in the chat's first message, as Claude Code sends it. Being measured.
- `number_forms = off`: `fewer table` no longer adds the line that names the columns shown as text although most of their values are numbers.
- `fold_not_text = off`: `fewer read` given two or more files that are not text (pictures, PDFs, archives) shows a line for each again, in place of one line for all.
- `look_hint = off`: when `fewer look` cannot answer, its error no longer ends with the line that says to use Claude Code's own Read tool.
- `ahead_fit_whole = off`: when the files your message names do not all fit in the read-ahead, a file shown by its first lines no longer goes in whole where the room left holds it.
- `ahead_braces = off`: a path written with one brace group, such as `paper{1-3}.pdf`, is no longer read ahead as the files it stands for.
- `ahead_folder_lines = off`: a folder your message names whose files are not all read ahead no longer gets a line saying what was left out.
- `machine_line = off`: a message that names a spreadsheet, an Office file, a PDF, a picture, sound or video no longer gets the two lines on what the machine has (python3, data packages, programs).
- `handoff_at = off`: a long helper no longer hands its job to a fresh one. A number (30000 or more) sets the point; without the line it is 60K tokens, or 40K past the helper's own start where that is more.

<details>
<summary>The full wording of every switch</summary>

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
| `web_note = off` | A message that asks the web, in a session where no rule lets Claude Code's WebFetch read that site (or WebSearch search) without asking, no longer gets the line that says `fewer web` cannot read it there. Claude may then try `fewer web` first, which is refused after Claude Code asks you about the command, and WebFetch asks again | On |
| `skills = all` | Every skill keeps its description in Claude's start: Fewer lists none by name only, and your next `fewer on` (or `fewer update`) takes back the ones it listed so. Those you set under `skillOverrides` yourself stay as you set them | Off: skills listed by name only |
| `compact_tools = off` | Claude Code's own tool descriptions go in shorter at every chat's start, a helper's and a workflow agent's too: the same tools, each with its name and inputs as Claude Code wrote them. What asks for your yes, guards your files, account and secrets, destructive commands, git, limits and what a tool returns stay word for word; MCP and plugin tools, and any description Fewer does not know exactly, go as they came (the plugin's log says which, once a session). It knows Claude Code's words for Claude Opus 5.5, Fable 5.2, Sonnet 5.5 and Haiku 5.5 and the other ones it has for Sonnet 5, Sonnet 4.5 and Haiku 4.5. `off` sends them all as Claude Code wrote them from the next request; `on` again starts with the next session (Fewer's plugin) | On |
| `safe_skills = off` | `fewer skill NAME "the job"`, the way Fewer's rules have Claude read a skill, cuts a long one as before: past 6,000 bytes, its start and the sections that share the most words with the job, so a step the job needs can be left out. Without the line a SKILL.md comes whole, whatever its size | On |
| `safe_skills = part` | `fewer skill NAME "the job"` gives a SKILL.md past 12,000 bytes in part: in its own order and word for word, its start, every heading, every block of steps (under a heading such as Workflow, Steps or Usage, and every numbered list of three items or more, their code with them), every line that says MUST, NEVER, ALWAYS, IMPORTANT and the like, every line that names another of the skill's files, and the sections that share the most words with the job; each piece left out is named in its place, with its size and `fewer skill NAME --all`. A step written in another shape (bullets under a heading of its own, a rule in lower case, a table) can be left out, so it is not the default | Off |
| `short_filtered = off` | A long output of a build, test, lint or install run that the command's own `tail` after a pipe let through still long (past 40 lines or 4,000 bytes) comes to Claude whole, as before. Without the line Claude gets its short view, as for any long output: its problems, warnings, summary lines and end, every line one call away, under a first line that names the tail. After a `head` or any other filter, such as `grep` or `sed`, with a search such as `zgrep` or `xargs grep` anywhere in the pipeline, or for a pipeline with no build, test, lint or install run in it (a log, a file's or a query's rows, a diff), an output always comes whole | On |
| `first_mark = off` | With Claude Code's experimental betas off (`CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1`, as SlopCodeBench's harness and some gateways and providers' setups set it), Claude Code's cache mark sits on the message, and its own attachments and what Fewer read ahead come after it, paid in full in the first request and written to the cache by the second. When the read-ahead found that the message surely asks for a change in the project (so a second request follows), the first request gets one more mark, a copy of Claude Code's own, at its end, and the second reads that part from the cache; the second request is marked on that block again only when the first reply put more than 16 blocks after it, past where the API looks back. With the betas on (`claude -p` as it comes, the VS Code extension) Claude Code's mark is at the end already and nothing changes. A question, an order whose answer is a reply ("show me the diff only", "or tell me there is none"), a helper's, a workflow agent's and every other request go as they came. A run cut short after its first reply (`--max-turns 1`) cannot be seen and pays more with the mark: `off` there. A request refused with the mark goes once more as Claude Code wrote it, and none is marked again that session. `off` sends every request as Claude Code wrote it (Fewer's plugin) | On |
| `defer_tools = on` | Claude Code's Agent tool goes by name only, behind Claude Code's own ToolSearch, as its other rarely used tools do: Claude loads it when a job needs it, and the first request names it. It stays whole where your chats of the last 30 days called it (from the next chat once a chat calls it), and in a chat whose first message asks for helpers (a helper, subagent, workflow, multi-agent or Explore agent, the Agent tool, or several agents at once). Workflow always goes whole: its own words say to start one only when you ask. Each chat decides as it starts: a change counts from the next chat or /clear, and a resumed chat keeps how it began while the switch is on. Nothing is removed: where Claude Code's tool search is off, every tool goes whole (Fewer's plugin; being measured) | Off |
| `defer_list = off` | While Agent goes by name only (`defer_tools = on`), Claude Code's list of agent types for the Agent tool stays in the chat's first message, as Claude Code sends it. Without this line the list rides with the tool: it is left out of the first message, where every request reads it again, and stands at the end of Agent's description, word for word, so Claude reads it the moment it loads Agent. Only a list of Claude Code's own agent types, in Claude Code's own words, and Fewer's four moves: with an agent of your own, your project's or a plugin's in it (one that takes the name of a type of Claude Code's too), the list stays in the first message, whole. A later list (an agent added since) comes as Claude Code wrote it. A resumed chat keeps the list where it began, whatever this line says by then (with `defer_tools = off` or Fewer off since, the plugin does nothing, and Claude Code writes the list into that chat's first message again); a chat resumed as a fork gets the list in its first message. Where Agent goes whole (tool search off or set to `auto`, a model Claude Code sends without it) nothing changes. One case Fewer cannot know beforehand: an endpoint that refuses deferred tools, where Claude Code sends the request again with every tool whole, has the list at the end of whole Agent's description instead of in the first message, the same words (Fewer's plugin; being measured) | On |
| `helper_model = haiku` | Fewer's helpers and workflow agents run on the model you name (an alias, or a model's id), from your next `fewer on` | Off |
| `number_forms = off` | `fewer table` no longer adds, after the columns, the one line that names the columns shown as text although most of their values are numbers written with a decimal comma (18,6) or in e-notation (1.2110e+02), whose sums and ranges it does not work out (a comma that may part thousands, as in 1,234, and codes such as 12e4 do not count) | On |
| `fold_not_text = off` | `fewer read` given two files or more that are not text (pictures, PDFs, archives) in one call, the read-ahead too, shows a line for each of them again, in place of one line with their count, kinds, size and names (the folder they share said once) | On |
| `look_hint = off` | When `fewer look` cannot answer (not logged in, or another failure), its error no longer ends with the line that says to read the file with Claude Code's own Read tool | On |
| `ahead_fit_whole = off` | When the files your message names do not all fit in what is read ahead for its first reply, a file shown by its first lines and definitions no longer goes in whole where the room left holds it (the smallest first, within the same limit) | On |
| `ahead_braces = off` | A path your message writes with one brace group, as a shell would (`paper{1-3}.pdf`, `{a,b}.csv`: 20 names at most), is no longer read ahead as the files it stands for that are there (each under the same checks as a path named plainly) | On |
| `ahead_small_first = on` | When a table your message names is left out of what is read ahead for its first reply for want of room beside a big file, the tables it names under 8 KB go in whole first, before every other file and command your message names, code and test runs included, which can push those out | Off |
| `ahead_folder_lines = off` | A folder your message names whose files are not all read ahead (past 300, below three levels down, or beside the ones git holds in it but not held by git) no longer gets a line at the end of what is read ahead saying what was left out of it, nor do files past the 300 read ahead for one message, as before 1.3; git is then not asked for the files it does not hold | On |
| `machine_line = off` | A message that names a spreadsheet, a Word or PowerPoint file, a PDF, a picture, a capture, sound or video, or that surely orders a change (a sentence that begins with fix, edit, update, replace or the like and says what to change, with nothing asked for in the reply and no change ruled out) and names a CSV or TSV Fewer reads as a table, no longer gets two lines after what is read ahead for it: which python3 is first on PATH (a venv named as one), which of 14 data packages are found in its package folders (the folders named; on a layout Fewer knows only), whether `pip install` there needs --break-system-packages, and which of 10 programs (pdftotext, tesseract, soffice, ffmpeg, ...) are on PATH. Fewer finds them by looking in those folders, running nothing, and only where your permission rules let it read them (outside the project: where a Read allow rule covers them, or in bypassPermissions mode). Any other message about a table alone gets none: a question, which the table's summary answers, and a job Fewer cannot tell from one by its words ("Add up ...", "Write a script that ...", "Plot ...") | On |
| `machine_line = tables` | Every message that names a CSV or TSV Fewer reads as a table gets the two lines of `machine_line`, whatever it asks: a job that writes or runs a program on the table in words Fewer is not sure of, and a question too, which then carries two lines it does not need. For a setup whose messages are such jobs | Off |
| `handoff_at = off` | A long helper hands its job to a fresh one at 60K tokens, or 40K past its own start where that is more. `off` stops that; a number (30000 or more) sets the point for every helper | On, at that point |
| `helper_window = 200000` | A workflow's agents get a type of Fewer's own, `fewer-flow`, with Claude Code's own compaction at that many tokens (100000 or more), from your next `fewer on`. Helpers started with the Agent tool keep Fewer's handoff and no compaction point. Not yet measured with a real model, so not a default | Off |
| `one_message = on` | Off unless set; being measured. The main chat's rules already ask for a change's Edits to one file in one message, with the command that checks them last; this asks the same of changes to several files, unless the job asks otherwise (one fix at a time, when asked, stays), and tells Claude how Claude Code runs such a message: the call after an Edit or a Write starts only when that one has ended, and if an Edit fails the command after it still runs, on the old file; and that the Write tool makes missing folders (no mkdir before a Write). One sentence, about 78 tokens a request, from your next `fewer on`; a helper's and a workflow agent's rules never change | Off |
| `one_copy = on` | Off unless set; being measured. The main chat's rules ask Claude to change a program it wrote in that chat in its own file, never as a copy under a new name, unless the job asks for one or the old one is still running. A data file's new version under a new name, when the job asks for one, is untouched by it. One sentence, about 47 tokens a request, from your next `fewer on`; a helper's and a workflow agent's rules never change | Off |
| `main_memory = on` | Deep mode (Fewer's plugin): in one long turn, the main chat's old tool outputs are left out of what Claude reads, as a helper's are, once its chat reads 40,000 tokens; `main_memory_at = N` sets that point (20000 to 900000; any other value: 40,000, with one note in the plugin's log). Only where Claude Code sends the whole chat (`fewer threads off`), and only where Claude Code sends the context-management beta: where it sends none (you or your company turned its experimental betas off, CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1), nothing is left out, and the plugin's log says so once, unless you add `main_memory_beta = on` (next row); if the API refuses the edit once, none in the main chat for the rest of the session (the helpers' memory goes on) | Off |
| `main_memory_beta = on` | With deep mode on, where Claude Code sends no context-management beta (its experimental betas turned off, by you or your company), the plugin sends that one beta itself, with the main chat's requests that leave out old tool outputs: on Anthropic's own API (api.anthropic.com) alone (also behind a forward proxy, HTTPS_PROXY; Bedrock, Vertex, a gateway or a proxy set as ANTHROPIC_BASE_URL get none). Where Claude Code sends the beta itself, it changes nothing; a helper's requests never get it. `main_memory_beta = off`, or no line, turns it off | Off |
| `main_thinking = N` | New, off unless set, and not proven yet: with deep mode on, each request that leaves out the main chat's old tool outputs also asks the API to leave out its old thinking: the thinking of the steps whose tool outputs are left out, the N newest thinking turns kept at least (a whole number from 1), so the cache holds between batches. Whether the API takes that in the middle of one long turn, and whether Claude's later work stays right without its earlier thinking, is not measured yet. If the API refuses it once, the thinking stays for the rest of the session (old tool outputs are still left out); no line, or any other value, turns it off | Off |

</details>

</details>

## Details

<details>
<summary>Each task</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-tasks-dark.svg">
    <img src="assets/bench-tasks-light.svg" alt="Each task, Claude Code alone then with Fewer (each round's saving): review 20 files one by one (a long chat) 1,116,262 then 18,708 (97–99% fewer); find two status codes in a web page 299,202 then 17,041 (93–95%); fix a bug, then run its test 100,094 then 34,960 (39–70%); read 13 files and answer 5 questions 79,453 then 19,950 (69–77%); a web search: when Rust 1.0 came out 78,897 then 17,218 (77–80%); count the errors in a log 75,171 then 17,415 (79–80%); explain the last commit 63,895 then 16,645 (73–75%); add up the totals in a CSV file 63,452 then 16,952 (73–84%); find why the tests fail 46,780 then 16,845 (62–66%). All 9 tasks: 1,923,207 then 175,735 (89–94%). Every answer was right both ways." width="880">
  </picture>
</p>

The two web rows stand for a person whose settings allow Claude Code's WebFetch for every site.
Their rounds ran before Fewer's web gate: Claude Code alone had its web tools allowed for every
site (`--allowedTools`), Fewer's side had no WebFetch rule, and Fewer then read pages without one.
The benchmark now gives both sides those rules; with no WebFetch rule for a site, Fewer reads
nothing ahead and Claude Code asks first.

</details>

<details>
<summary>Fable with Fewer, against Opus alone</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-fable-dark.svg">
    <img src="assets/bench-fable-light.svg" alt="The same 9 everyday jobs in dollars: Fable 5.2 alone $5.29; Opus 5.5 alone $2.68; Fable 5.2 + Fewer $0.929; Opus 5.5 + Fewer $0.445. Fable 5.2 with Fewer, one round: 64–67% less than Opus 5.5 alone ($0.929 against $2.79 and $2.55)." width="880">
  </picture>
</p>

</details>

<details>
<summary>Long jobs with helpers</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-agents-dark.svg">
    <img src="assets/bench-agents-light.svg" alt="Long jobs with helpers, Claude Code alone then with Fewer's plugin (each round's saving): one helper reads 40 files, one at a time 5,487,260 then 1,799,902 (67–68% fewer); an Explore agent reviews 20 files 651,262 then 127,566 (80–81%); four helpers at once review 20 files 437,516 then 92,176 (78.9–79.0%); a workflow of four agents reviews 20 files 336,274 then 248,836 (11–40%). All 4 jobs: 6,912,313 then 2,268,480 (66–68%). Right answers: 6 of 8 alone, 8 of 8 with Fewer's plugin." width="880">
  </picture>
</p>

Fewer's plugin is installed as you install it; every helper's tokens are counted, both ways. The answers
not counted right: Claude Code alone's Explore agent in both rounds, and the workflow with Fewer's plugin in round 1.

1.3's handoff (a long helper hands its job to a fresh one at 60K tokens, or 40K past its own start
where that is more) against the old point at 100K, on the long helper job (fix 10 bugs, then review
40 files), three runs a round, each round's median tokens: <!--n:a1-plugin-->146K and 132K<!--/n-->
against <!--n:a1-handoff100-->278K and 294K<!--/n-->; at the old point, <!--n:a1-tokens-->91% and 123% more<!--/n--> in tokens and <!--n:a1-dollars-->1% less and 13% more<!--/n--> in
dollars; <!--n:a1-right-->6 of 6 answers right against 5 of 6<!--/n-->.

**Check it:** helpers [round 1](https://github.com/hazemdawahi/fewer/actions/runs/48399341523) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/48399354925) · the handoff [round 1](https://github.com/hazemdawahi/fewer/actions/runs/48400740289) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/48400765045)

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
To keep them all: `fewer tools all`. TaskStop always stays: Claude Code names it to stop a
command it moved to the background (its name alone in a step, or about 210 tokens where Claude
Code loads every tool in full).

It also lists skills by name only: yours in Claude Code's folder and Claude Code's own (14 in
2.1.332). Claude Code's own are known from your newest chat; before your first chat only for
Claude Code 2.1.332, the one version Fewer knows them for (with another version, the `fewer
update` or `fewer on` after your first chat lists them). Each still loads by its name, with the
Skill tool and as `/name`, but its description, which tells Claude when to reach for it by
itself, is not in the listing. Of Claude Code's own, these lose such a line: `claude-api`
(questions on the Claude API, its models, prices and parameters, answered from its reference
rather than from memory), `dataviz` (any chart), `update-config` ("from now on when X" made a
hook), `loop` (a check that repeats), `schedule` (a reminder for later), `run` (launching your
app, a screenshot), `keybindings-help` and `plugin-authoring`; and `code-review` its line that
keeps the max level for when you ask for it. If you build on the Claude API or make charts, keep
those two whole: set one to `"on"` under `skillOverrides` in Claude Code's settings.json (Fewer
leaves a skill you set alone). To keep every skill whole: `skills = all` in Fewer's config, and
your next `fewer on` takes back the ones Fewer listed by name only. `fewer off` takes them all
back.

</details>

## FAQ

**Is my code sent anywhere?** No. Fewer has no server, no account and no telemetry. What it saves stays in a folder on your computer (`~/.fewer`).

**How do I remove it?** `fewer uninstall`. It asks before it deletes what Fewer saved.

**Why are my numbers different from the benchmark's?** The benchmark runs the same jobs on clean machines. Your chats are your own mix of work, and `fewer tokens` counts those.

**Why not just `/clear`?** Do, when you switch tasks: Fewer carries over where you were. With Fewer's plugin, a long chat moves to a fresh one by itself.

**Does Fewer read a web page that Claude Code would ask me about?** No. Fewer reads a site by itself only where your settings already let Claude Code read it without asking. Otherwise Claude Code asks you, as always.

**What about pure coding?** It saves less there, because coding has little long output to shrink. The SlopCodeBench row in the table above is that case.

**How is it different from Caveman or RTK?** Each was measured on the same jobs, in the same runs as Fewer. The picture is in the long answers below.

<details>
<summary>The long answers, and three more questions</summary>

**Is my code sent anywhere?** No. Fewer has no server, no account and no telemetry: what it saves
stays in a folder on your computer (`~/.fewer`). Claude Code talks to Anthropic as it always does;
Fewer only makes what it sends shorter. `fewer --help all` lists what Fewer itself reads from the
network: the web pages and web questions Claude asks it for, and its own update.

**Does Fewer read a web page Claude Code would ask me about?** No. Inside a session Fewer reads a
site by itself only when a rule that session surely loads already allows Claude Code's WebFetch
for it (`WebFetch` or `WebFetch(domain:HOST)`; Claude Code's "Yes, and don't ask again" for a
site saves one in the project's .claude/settings.local.json, which counts in a session started
at the project's root); otherwise Claude uses Claude Code's own WebFetch, which asks
you as always, and the read-ahead's web step and `fewer web` read nothing (for a message that names a
page or asks to search the web, the read-ahead says so before Claude's first reply, so Claude goes
to WebFetch at once and you get one question, as without Fewer; `web_note = off` turns that line
off), so the web saves only
what Fewer's plugin takes off WebFetch's answer (about the VS Code rows' 19% and 14%). A project's committed settings.json never counts for this, and a skill or an
agent that brings hooks in its own file leaves every read to Claude Code's WebFetch.

**How do I remove it?** `fewer uninstall` takes Fewer out of Claude Code and removes its programs.
It asks before it deletes what Fewer saved.

**Why are my numbers different from the benchmark's?** The benchmark runs the same 9 tasks on
clean machines; your chats are your own mix of work. Your numbers are the ones the token card
(`fewer tokens`) and the Fewer map (`fewer analyze`) count on your computer, from your own chats.

**Can a run with no person in it make its cache writes cheaper?** In Claude Code's own estimate of
dollars (`total_cost_usd`), with Claude Code's own switch. Logged in with a plan, Claude Code marks
its main chat's cache to live 1 hour, and its estimate counts such a write at 2 times the input
price (1.25 times for 5 minutes). A paid API key, a plan past its limits, Claude Code's helpers and
a workflow's agents already get 5 minutes, so a run billed by the token already pays the 5-minute
price; on a plan's flat fee, whether its usage limits count a 1-hour write at 2 times is not
checked. `CLAUDE_CODE_MESSAGES_PROMPT_CACHE_TTL=5m`, set for that run alone, gives the messages 5
minutes and keeps the shared start (tools and system) at 1 hour: it would have cut that estimate
for our short benchmark jobs, whose requests came under 3 minutes apart, by about 11% (counted from
their records, not run), with the same tokens. It costs more unless every request comes within 5
minutes of the one before and nobody picks the chat up again: a person thinking, a Bash over 5
minutes, background work, a workflow, a long helper or ScheduleWakeup each writes the chat's
messages again, and one such wait two thirds of the way through the chat already loses the whole
saving. Do not use `CLAUDE_CODE_PROMPT_CACHE_TTL=5m`: it gives the shared start 5 minutes too, so
runs 5 to 60 minutes apart write it again, and a chat of yours that starts the same way within 5
minutes can pay for its whole start as a 1-hour write instead of a read. Fewer sets neither.

**What about pure coding?** On SlopCodeBench, a coding benchmark that is not ours, Fewer
used <!--n:scb-5-tokens-->36% and 65%<!--/n--> fewer tokens over checkpoints 1 to 5 in each of two runs (<!--n:scb-5-dollars-->3% more and 28% less<!--/n--> in dollars),
and <!--n:scb-8-tokens-->54%<!--/n--> fewer tokens and <!--n:scb-8-dollars-->22%<!--/n--> less in dollars over all 8 checkpoints in one run.
Against Claude Code alone, <!--n:scb-tests-->Fewer's program passed as many tests or more at all 13 checkpoints (more at 6 of them)<!--/n-->. It is among the rows that swing most
from run to run, like the short coding job on Windows ([how it was counted](bench/README.md#scbench-a-coding-benchmark-that-is-not-ours)).

**What else is not measured yet in 1.3?** The same review asked again in a fresh chat (`remember = on`),
a chat whose background work never ends (the benchmark's job W2, with `busy = compact`), and the other
switches that are off unless you set them: they have no benchmark row yet, but for `busy = fresh`,
measured the VS Code way ([its folders](bench/README.md#our-runs)).

**Why not just `/clear`?** Do, when you switch tasks: Fewer carries over where you were, and the
new chat costs far less than a long one. With Fewer's plugin, a long chat does it by itself: once
it re-reads 80K tokens a reply, your next message goes to a fresh chat (`fewer autoclear off` to
stop). It does so while a command, a workflow, a helper or a monitor still runs in the
background too: the work reports into the fresh chat, which is told of each task (of a monitor,
the latest its time limit stops it; a helper that hands off there brings the job it was given).
A workflow's agents report to their workflow, which carries them. The message stays in the chat
while a helper runs whose job Fewer did not note (a named helper, a fork, a helper's own), a
monitor whose time limit it was not given, a helper's
handoff held for the helpers started with it, or work started with no task named, and until
Claude Code's list of the work still running names each task ([the plugin's README](plugin/README.md));
`busy = off` in Fewer's config waits for all work.
**How is it different from Caveman or RTK?** Measured on the same 9 jobs, each tool on its own
defaults, in the same runs as Claude Code alone and Fewer:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bench-tools-dark.svg">
    <img src="assets/bench-tools-light.svg" alt="Tokens against Claude Code alone on the same 9 jobs, each round on its own: Fewer: 89% fewer, 89% fewer; Claude Code's Concise output style: 0% fewer, 4% fewer; RTK 1.3.0: 2% more, 8% fewer; Caveman 5.1.0: 5% more, 111% more; Headroom 0.45.0: 41% more, 16% fewer; context-mode 2.2.11: 48% fewer, 47% fewer." width="880">
  </picture>
</p>

At <!--n:tools-runs-->one run<!--/n--> a task a round, Concise, RTK, Caveman and Headroom swing from round to round: read
their two dots as a spread. context-mode's web page answer was not counted in either round (no page
read), and Headroom's long review had a wrong fact in round 1.

**Check it:** [round 1](https://github.com/hazemdawahi/fewer/actions/runs/48381878024) · [round 2](https://github.com/hazemdawahi/fewer/actions/runs/48381899790)

</details>

## Questions and contributing

Found a bug, or something unclear? [Open an issue](https://github.com/hazemdawahi/fewer/issues). To change Fewer itself, start with [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). A security problem goes [privately](SECURITY.md), not in an issue.

## License

Free and open source, Apache 2.0: see [LICENSE](LICENSE).

---

<p align="center">If Fewer saved you tokens, a ⭐ helps others find it.</p>
