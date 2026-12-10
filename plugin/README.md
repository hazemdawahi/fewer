# Fewer for Claude Code

This plugin shows what [Fewer](https://github.com/hazemdawahi/fewer) saved, in one line above
the prompt, starts a fresh chat for your next message once a chat grows long, keeps long
helpers and workflow agents small (elephant memory), and adds one command, `/fewer-install`,
that installs Fewer after asking you. Fewer makes Claude Code use
fewer tokens, with the same answers.

## Add it

In a Claude Code chat:

```
/plugin marketplace add hazemdawahi/fewer
/plugin install fewer@fewer
```

`fewer install` adds it too, by default since Fewer 1.2.18 (`--no-plugin` skips it; an earlier no
stands, and `fewer update` adds nothing to a setup made before, it says how). It adds it with
Claude Code's own commands, and `fewer uninstall` takes back only what it added.

## What it shows

How to read the one line above the prompt, what its messages mean, and what shows when a chat grows long or Fewer is off.

<details>
<summary>The details</summary>

One line above the prompt, in the terminal, the VS Code extension and the Desktop app (dim, but
for the /clear advice below). It
says what `fewer tokens` says, for example:

- `Fewer: 94% fewer tokens per message, about 12.6M saved`, once Fewer can compare at least 10
  chats from before it with 10 since, each message you send with yours from before Fewer at the
  same point in a chat, and only where that comparison is fair (`fewer tokens` says why when it
  is not: one chat with half of the messages compared, for one)
- `Fewer: on; it compares after 10 chats (3 so far)` before that
- `Fewer is not installed: /fewer-install` when Fewer is not on this computer

In a long chat it says instead how much the chat re-reads with every reply, counted as Fewer's
hint counts it (all that Claude read for the chat's last reply, cached or not):

- `Fewer: this chat re-reads 120K tokens a reply` from 100,000 tokens
- `Fewer: 180K a reply; /clear when you start your next task` from 150,000, not dim: the size at
  which Fewer's hint tells you the same. After `/clear`, Fewer carries over where you were.

A helper's replies (a subagent's) do not count. After `/clear` the line says what Fewer saved
again at once, after a compaction within 30 seconds, until the chat is long again.

When Fewer is off, there is no line.

</details>

## Fresh chats by themselves (on unless you turn it off)

How the plugin moves your next message to a fresh chat once a chat grows long, what it leaves alone, how to turn it off, and what happens while work still runs in the background.

<details>
<summary>The details</summary>

The plugin does the `/clear` for you: once a chat re-reads 80,000
tokens a reply, your next message goes to a fresh chat. Claude Code shows the message held back
for a moment ("Fewer: this chat re-reads 90K tokens a reply, so your message goes to a fresh
chat"), the chat is cleared, Fewer carries over where you were, and your message is sent again,
word for word, into the new chat. Fewer keeps the chat before word for word: its history and
search tools find anything in it.

It leaves in the chat: a short reply (under 4 words, such as "yes", which answers the last
reply), a slash command, a message with a picture or an `@file`, and a message sent while Claude
is working. A fresh chat whose very first request was already that long (a long carry-over, many
tools) is not made fresh again until it has grown 30,000 tokens past that first request, with or
without work running (before 1.3, each message there went to another fresh chat). If the message
cannot be sent again, it goes back into the prompt box. `fewer autoclear off` turns it off; with
Fewer off it does nothing; either counts from your next message, as a `busy` line you add does.

### While work runs in the background
Your next message goes to a fresh chat at 80,000 tokens also while work you started still runs:
a command, a workflow, a helper or a monitor. The work goes on, and its results come into the
fresh chat, which the plugin tells of each task still running, with its id and what it was
started for, so Claude can still read or stop it; of a monitor also when it started and the
latest its time limit stops it, since no notice comes then (nor for a task you stop yourself) and
Claude Code gives Claude no tool that shows whether a task still runs. A helper that hands off
in the fresh chat (its own chat grew long) brings the job it was given, whole, which was in the
chat before alone, and Fewer reads that helper's chat in the parts each /clear splits it into.
A helper resumed with SendMessage keeps the job it was first given, and one Claude Code moved to
the background counts as running once its list names it. A workflow's agents report to their
workflow, not to the chat, so the fresh chat told of the workflow carries them, its result coming
there. The message stays in the chat, until
that work has ended, while a helper runs whose job the plugin did not note (a named helper, a
fork, a helper's own helper) or a monitor whose time limit it was not given,
while a helper's handoff is held until the other helpers started with it are done (Fewer's record
of that helper is found only from the chat it ran in), and while work runs that was started with
no task named. It also stays while Claude Code's list of
the work still running, at the end of the last reply, does not name each task: before the first
reply's end, or for a task started after it; the next reply's end lists it. It hears every end:
Claude Code's notice, a stop, and the ends a notice may not tell (a monitor at its time limit), from
Claude Code's own list of the work still running at the end of each reply.

To keep every message in the chat while work runs, add `busy = off` to Fewer's config (`config`
in Fewer's folder): then the next message goes to a fresh chat once the last of the work has ended
and its result is in the chat. `fewer autoclear off` turns off every fresh chat, this one too.
Other lines:

- `busy = compact`: once a reply re-reads 150,000 tokens and work still runs, the plugin runs
  Claude Code's own `/compact` right after that reply, and makes no fresh chat while work runs.
  The work goes on, its notices come into the compacted chat, and Claude is told what still runs
  (Claude Code names the commands, monitors and helpers; the plugin adds each workflow). The next
  one waits until the chat has grown past that size again.
- `busy = fresh`: the fresh chat while any work runs, from 150,000 tokens, also while a helper
  whose job the plugin did not note or a monitor whose time limit it was not given runs.

`busy_at = 200000` sets the size for any of them (a whole number from 50,000 to 900,000).

For helpers (subagents) the same can be turned on, with `fresh_helpers = on` in Fewer's config
(off by default: on our long helper benchmark it cost more, as a fresh helper redoes work): once
one step of a helper reads 200,000 tokens, the plugin stops it (its next tool calls are refused, so it ends with a short
note of what is done, what is left and what it found) and runs the same job in a fresh helper
that goes on from the note. Up to 4 fresh helpers a job, one after another; Claude waits as for
any helper and gets one report, the last one's. Forks, teammates, a helper's own helpers and
helpers you stop are left alone.

And when Claude starts several helpers in the background at once, the plugin holds their reports
until the last one is done and hands them over in one message, each as its helper wrote it, so
the main chat reads its whole chat once instead of once a helper.
With `short_report = on` in Fewer's config (off by default), a background helper's report comes
without the notes Fewer kept on each file it read: `fewer notes KEY` prints them, word for word.
With `remember = on` or `learn = on` (off by default), a background helper's notes or programs
are kept as a foreground helper's are, and its report comes as its helper wrote it.

</details>

## Elephant memory for agents (on unless you turn it off)

Why long helpers and workflow agents are kept small, how old tool output is left out, and how to turn it off.

<details>
<summary>The details</summary>

An elephant remembers where the water is; it does not carry it. A helper or a workflow's agent
re-reads its whole chat at every step, and most of what it re-reads is old tool output. Claude
Code does not shorten an agent's chat unless its type sets a compaction point (below), so the plugin asks Anthropic's API to: once an agent's chat
reads 60,000 tokens, its oldest tool outputs and the texts its tool calls wrote are left out of
what Claude reads, the newest 3 kept, in batches so the prompt cache holds. Every tool call stays
in the chat (what was run or read, and where), so the agent runs or reads again what it needs,
and Claude Code's own copy of the chat stays whole. The main chat is changed only in deep mode
(below), and short helpers are left as they are. Its savings on long agents are being measured: none of our
benchmark's agents has grown past 60,000 tokens yet, so none of them has used it so far.

`fewer autoclear off` turns it off with fresh chats, or `agent_memory = off` in Fewer's config
alone. Nothing is added where an organization's settings or a data rule apply, and if the API
refuses it once, the plugin sends requests as Claude Code made them for the rest of the session.

Deep mode, `main_memory = on` in Fewer's config (off unless you set it): in one long turn the
main chat's old tool outputs are left out the same way, once its chat reads 40,000 tokens;
`main_memory_at = N` sets that point (a whole number from 20000 to 900000; any other value:
40,000, and one note in the plugin's log; the helpers' 60,000 stays). It works only where Claude Code sends the whole chat: `fewer threads off`, which Fewer
never does by itself. And it clears only where Claude Code sends the context-management beta:
where it sends none (you or your company turned Claude Code's experimental betas off,
CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1), the main chat's requests go as Claude Code made them,
and the plugin's log says once what to type (elsewhere than Anthropic's own API, that nothing can
be added there). `main_memory_beta = on` in Fewer's config (off
unless you set it) is that yes: the plugin then sends that one beta itself, with the main chat's
requests that carry the edit, on Anthropic's own API (api.anthropic.com) alone: Bedrock, Vertex,
a gateway or a proxy set as ANTHROPIC_BASE_URL get nothing added (behind a forward proxy,
HTTPS_PROXY, the requests still go to api.anthropic.com, so it is added there). Where Claude Code
sends the beta itself, the line changes nothing, and a helper's requests never get it;
`main_memory_beta = off`, or no line, turns it off. If the API refuses the edit once, the main
chat's requests go as Claude Code made them for the rest of the session, and the helpers' memory
goes on. `main_memory = off`, or no line, turns deep mode off.

Old thinking, `main_thinking = N` in Fewer's config (new, off unless set): with deep mode on, each
request that leaves out the main chat's old tool outputs also asks the API to leave out its old
thinking: the thinking of the steps whose tool outputs are left out, the N newest thinking turns
kept at least (a whole number from 1; any other value: nothing, and one note in the plugin's
log), so what is left out moves only when a batch of tool outputs does and the cache holds. Not proven yet: whether the API takes it in the middle of one
long turn, and whether Claude's later work stays right without its earlier thinking. If the API
refuses it, the thinking stays for the rest of the session and old tool outputs are still left
out. No line turns it off.

A workflow's agents can get one more, off unless set: `helper_window = 200000` in Fewer's config
(100000 or more) gives them an agent type of Fewer's own, `fewer-flow` (Fewer's rules then name it
in every Workflow script), with Claude Code's own compaction at that many tokens, so a long
workflow agent's chat is summarized (near 167,000 at 200000) instead of growing on, from your next
`fewer on`. Helpers started with the Agent tool keep `fewer-worker`, without it: Fewer's handoff
makes them small first. It is not yet measured with a real model; take the line out (then
`fewer on`) to go back.

Two more lines, each off unless set and being measured, add one sentence to the main chat's
rules (a helper's and a workflow agent's never change), from your next `fewer on`:
`one_message = on` asks that changes to several files, too, go in one message with the command
that checks them last, unless the job asks otherwise (Claude Code starts the call after an Edit or
a Write only when that one has ended), and `one_copy = on` asks that a program Claude wrote in the
chat be changed in its own file, never copied under a new name unless the job asks for a copy.
Take a line out (then `fewer on`) to go back.

Explore and Plan helpers, which never edit, read files with `fewer read` (one call for every
file, nothing lost) instead of reading them whole with Read, and a helper whose job names files
gets the parts of them its job asks about first.

</details>

## Fewer's slash commands with no reply of Claude's

Why Fewer's own slash commands answer by themselves, without a reply from Claude, and what happens where the program is not found.

<details>
<summary>The details</summary>

`/fewer-tokens`, `/fewer-analyze`, `/fewer-memory`, `/fewer-on`, `/fewer-off` and
`/fewer-claude-md` (with its `-on` and `-off`: helpers and workflow agents read your CLAUDE.md
files, the default, or start without them; its old name `/fewer-subagents-claude-md` still works)
are commands Fewer's install adds to Claude Code. Without the plugin each one runs Fewer and then has Claude show what it said, which
is a reply that re-reads the whole chat. With the plugin, Fewer's own program answers: what it
printed is shown to you alone, no request goes to the model and no turn starts. Words typed
after the command's name run nothing. Where Fewer's program or its folder is not found, the
command runs as before.

</details>

## Web pages and searches in short (on unless you turn it off)

How Claude gets web pages and searches in a shorter form, when that is allowed, and how your own rules and your organization's policy apply.

<details>
<summary>The details</summary>

In a terminal, Claude reads the web with `fewer web`, which shows the part of a page that
answers and keeps the whole. Inside a session Fewer reads a site by itself (`fewer web`, and the
page your message names before Claude's first reply) only when a rule that session surely loads
already allows Claude Code's WebFetch for it: `WebFetch` or `WebFetch(domain:HOST)` on the
command line, in the managed settings, in your own settings.json, or in the start folder's
.claude/settings.local.json (never a project's committed settings.json); otherwise Claude uses
Claude Code's own WebFetch, which asks you as always. Answering its "Yes, and don't ask again"
for a site saves such a rule in the project's local settings (it counts in a session started at
the project's root). `fewer web` typed by hand in your own shell reads as before, except that your
organization's policy (its MDM profile and server-managed settings: their deny and ask rules,
hooks and switches) holds there too, and a managed `disableAllHooks: false` keeps your own hooks
on for it (a managed true turns none off: only the highest managed source counts for Claude
Code). A
Bash rule that allows `fewer web` lets a helper agent run it too, past that agent's own tool
limits, as Bash allows curl. Your organization's policy holds there too (its MDM profile and
server-managed settings), and when a skill, an agent or a command brings hooks in its own file (or
a skill folder is a plugin of its own), Fewer leaves the read to Claude Code's WebFetch; so too
when it cannot be sure there are none: a front matter in another form than YAML's plain block
one (or with a line break YAML takes that Fewer does not, such as a lone CR), a list in a
plugin's plugin.json or its marketplace entry it cannot follow, a folder of commands or agents
deeper than Claude Code looks (32 folders deep, 4,096 folders), more than 64 git repositories
in a project (it looks in submodules and nested repositories too), or a project outside git of
more than 10,000 folders, where it looks for nested .claude folders. In the VS Code extension, and in any session a program runs,
`fewer web` reads nothing (it cannot see that program's permission answers), so Claude uses
Claude Code's own WebFetch and WebSearch there, and reads a long answer of theirs again with
every later reply. There the plugin does what `fewer web` does, after the call: Claude Code
checks the call as always (your rules, your yes or no, your hooks) and runs it; then, when the
answer is long (6,000 characters or more), Claude gets the parts of it that match the call's
question, and the whole is kept in Fewer's folder (`addons`, for 7 days) with the command that
reads on in it (`fewer read FILE --from LINE`). A search keeps every link: only its texts are
given in short.

An answer is changed only when the short version is at most half of it. A call that was refused
or failed, a short answer, an answer in a form the plugin does not know, and a helper's own web
calls are left as Claude Code gave them. `web_short = off` in Fewer's config turns it off; with
Fewer off it does nothing.

</details>

## A smaller start

Why some of Claude Code's tool descriptions are sent shorter, what stays word for word, and when this stops or can be turned off.

<details>
<summary>The details</summary>

Every reply sends Claude Code's own tool descriptions again. The plugin sends some of them
shorter (Agent, Skill, ToolSearch and Workflow, and ScheduleWakeup where a chat has them), the
same in every request of a chat, a helper's and a workflow agent's too.
Every tool stays, its name and its inputs exactly as Claude Code wrote them. What asks for your
yes, what guards your files, account and secrets, destructive commands, git, limits and what a
tool returns stay word for word; MCP and plugin tools, and any description that is not exactly
one the plugin knows (another Claude Code version, your own setup), go as they came, whole, and
the plugin's log says once a session which ones and why. Claude Code 2.1.332 words its tools one
way for Claude Opus 5.5, Fable 5.2, Sonnet 5.5 and Haiku 5.5 and another for Claude Sonnet 5,
Sonnet 4.5 and Haiku 4.5: the plugin knows both, each line in that model's own words. It
is on with the plugin; `compact_tools = off` in Fewer's config turns it off. It does nothing with
Fewer off or where an organization's managed settings apply (the plugin's log says which, once a
session), and stops for the rest of a session
once the API, or a gateway set with `ANTHROPIC_BASE_URL`, refused a request sent so for its body
(400, 413 or 422) but not as Claude Code wrote it: that request is sent once more as Claude Code
wrote it. Any other answer (a key, a rate limit, a server error) comes back as it came, never
sent twice, and the start stays on. Turned off during a session (`fewer off` or
`compact_tools = off`), the next request goes as Claude Code wrote it; turned on again, it starts
with the next session.

`defer_tools = on` in Fewer's config (off unless set: being measured) sends Claude Code's Agent
tool by name only, through Claude Code's own tool.describe hook: Claude Code keeps it behind its
ToolSearch, as it does its other rarely used tools, and the plugin names it in the chat's first
note of deferred tools, so Claude loads it (`select:Agent`) when a job needs it. It stays whole
where your chats of the last 30 days called it (Fewer's install writes the others into its
config, `savers.defer`; after an earlier install, `fewer on` writes it once the switch is set; with
no such line it stays whole), from the next chat once a chat calls it (the plugin notes the call
in `defer-called` in Fewer's folder, for 30 days), and in a chat whose first message asks for
helpers: a helper, subagent, workflow, multi-agent or Explore agent, the Agent tool, or several
agents at once (a slash command such as /cost first is no message; /context first: whole).
Workflow always goes whole: its own words say to start one only when you ask, and Claude Code runs
a call of a tool not loaded. Each chat decides as it starts, with the config as it is then: a
change counts from the next chat or /clear, and while the switch is on a resumed chat keeps how it
began (begun whole, whole), so none of its requests is written anew. The list of agent types for
the Agent tool, which Claude Code puts into every chat's first message, rides with the tool in such
a chat: it is left out of the first message and stands at the end of Agent's description, word for
word, so Claude reads it the moment it loads Agent (a later list, of an agent added since, comes as
Claude Code wrote it). Only a list of Claude Code's own agent types, in Claude Code's own words,
and Fewer's four moves, and only where tool search is surely on (not `ENABLE_TOOL_SEARCH=auto`,
not a model Claude Code sends without it, such as claude-3-7-sonnet): with an agent of your own,
your project's or a plugin's in it (one that takes the name of a type of Claude Code's, Explore
say, too), it stays in the first message, whole, and `defer_list = off` in Fewer's config keeps
it there in every new chat. A resumed chat keeps the list where it began, whatever the line says
by then (its transcript must show that it began by name and that no message carried the list,
and the list must name the types it began with: with an agent added since it comes whole; with
`defer_tools = off` or Fewer off since, the plugin does nothing, and Claude Code writes the
list into that chat's first message again). A chat resumed as a fork (`--fork-session`) gets the
list in its first message: Claude Code sends a fork's tools as the chat before had them, and
nothing tells the plugin where that chat's list was. After `/model` and a compaction the same
types in the new model's words are left out again, and Agent's description keeps its characters.
What Fewer cannot know beforehand is an endpoint that refuses deferred tools: Claude Code then
sends the request again with every tool whole, and the list stands at the end of whole Agent's
description instead of in the first message, the same words in one place. And an Agent call made
without loading the tool runs, as Claude Code runs any call of a tool not loaded, with the types
unread: with Fewer installed the lean prompt names `fewer-worker`; with the plugin alone no rule
names a type, and a call that names none starts Claude Code's general-purpose agent. Nothing is
removed or rewritten in a request:
where Claude Code's tool search is off, every tool goes whole; with Fewer off or where an
organization's managed settings apply, nothing changes from the next chat on.

A skill: Fewer's rules have Claude read one with `fewer skill NAME "the job"`, which gives a
SKILL.md whole, whatever its size: a part chosen for the job can leave out a step it needs.
`safe_skills = part` in Fewer's config gives one past 12,000 bytes in part: in the file's own
order and word for word, its start, every heading, every block of steps (under a heading such as
Workflow, Steps or Usage, and every numbered list of three items or more, their code with them),
every line that says MUST, NEVER, ALWAYS, IMPORTANT and the like and every line that names
another of the skill's files, then the sections that share the most words with the job; each
piece left out is named in its place, with its size and `fewer skill NAME --all`; a step written
in another shape can be left out. Claude Code's Skill tool stays, and loads any skill whole.
`safe_skills = off` cuts a skill as before (past 6,000 bytes: its start and the sections that
share the most words with the job).

</details>

## The first request's cache mark

Why the plugin adds one extra cache mark to a chat's first request in some setups, when it does so, and how to turn it off.

<details>
<summary>The details</summary>

With its experimental betas off (`CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1`, as SlopCodeBench's
harness and some gateways and providers' setups set it), Claude Code marks only the message for
the prompt cache: its own attachments and what Fewer read ahead come after the mark, paid in full
in the chat's first request and written to the cache by the second. When Fewer's read-ahead found
that the message surely asks for a change in the project, so that a second request follows, the
plugin adds one more mark, a copy of Claude Code's own, at the end of the first request, and the
second reads that part from the cache. The second request is marked on that block again only
when the first reply put more than 16 blocks after it, past where the API looks back. With the
betas on (`claude -p` as it comes, the VS Code extension) Claude Code's mark is at the end
already, and nothing changes. A question, an order whose answer is a reply ("show me the diff
only", "or tell me there is none"), a helper's or a workflow agent's request and every other
request go as they came. A run cut short after its first reply (`--max-turns 1`) cannot be seen
from the request and pays more with the mark: turn it off there. `first_mark = off` in Fewer's
config turns it off, and like the smaller start it does nothing with Fewer off or where an
organization's managed settings apply. A request refused with the mark goes once more as Claude
Code wrote it, and none is marked again that session; the smaller start is not turned off for
it.

</details>

## What `/fewer-install` runs

What the install command shows and asks before it runs, what it downloads, and what it sets up in Claude Code afterwards.

<details>
<summary>The details</summary>

It shows the command first, asks yes or no, and runs it only after your yes. On Mac and Linux:

```
curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh -s -- --yes
```

On Windows, in Windows PowerShell, started as Fewer's own install script starts it
(`powershell -NoProfile -ExecutionPolicy Bypass`: without your profile, scripts allowed for this
run only, and with Windows PowerShell's own module folders):

```
$env:FEWER_YES = "1"; irm https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1 | iex
```

That is Fewer's usual one-line install. It downloads Fewer from GitHub, checks it against the
release's checksums, puts it in `~/.local/bin` (on Windows `%USERPROFILE%\.local\bin`) and adds
that folder to your PATH. Then `fewer install` sets Fewer up in Claude Code:

- it registers Fewer's MCP server with `claude mcp add`, so it needs Claude Code's `claude`
  command: the one on your PATH, else the one that comes with Claude Code's extension for VS
  Code, Cursor, Windsurf or VSCodium (not the Desktop app's);
- in Claude Code's settings, after keeping a copy of the file: Fewer's hooks, Fewer's agent as
  the main agent, allow rules for Fewer's read-only commands (`fewer read`, `table`, `look`,
  `changes`, `tool` and `skill`), two env settings (`CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT` and
  `CLAUDE_CODE_TOTAL_TOKENS_REMINDER`, and `FEWER_HOME` when you set your own), Fewer's own
  MCP server turned off, as Claude runs Fewer's commands instead, and skills listed by name only
  (`skillOverrides`: yours and Claude Code's own, these before your first chat only for Claude
  Code 2.1.332; each still loads by its name, one you set yourself is left as you set it, and
  `skills = all` in Fewer's config keeps them all whole);
- Fewer's agents and slash commands in Claude Code's folder;
- your Claude Code chats saved on this computer, secrets hidden, for Fewer's token count and
  memory.

`fewer off` takes the settings back out; `fewer uninstall` takes it all out. After the install,
`/fewer-install` says whether Fewer is installed and on (then open a new chat), or what to run.

When Fewer is installed already, `/fewer-install` asks nothing and installs nothing: it says so
and names `fewer update`, or `fewer on` when Fewer is off, or `fewer install` when its program is
there but it is not set up in Claude Code yet.

</details>

## What it reads, runs and sends

What the plugin reads, runs and sends, feature by feature, for anyone checking what it does on their computer.

<details>
<summary>The details</summary>

For the line, the plugin reads one small file that Fewer writes: `line.json` in Fewer's folder
(`~/.fewer`, or the folder `FEWER_HOME` names). It reads it when a chat starts, after each reply
and every 30 seconds, and runs no program for it. Fewer writes the file when you run
`fewer tokens`, and, with this plugin installed, counts it again in the background, at most
every 10 minutes, when a chat starts. The chat's size comes from Claude Code itself, the figures
its status line has: when a chat starts, after each reply, and every 30 seconds.

For fresh chats it reads the `autoclear` line of Fewer's settings file (`config` in Fewer's
folder) after each reply, runs Claude Code's own `/clear`, and sends your message again through
Claude Code; it notes the work a chat started in the background (the task each tool call's
result names) and each task's end (Claude Code's notification of it, and Claude Code's own list
of the work still running at the end of each reply). It reads the `busy` and `busy_at` lines
too, runs Claude Code's own `/compact` or `/clear` while work runs, and notes the chat's size
before and after each in its log (`plugin-log.json`: numbers only).

For elephant memory it reads the same file's `agent_memory` line, and looks at the requests
Claude Code itself sends to Anthropic's API for a helper or a workflow's agent: to a long one it
adds one item, the API's own context editing (clearing old tool uses), and one cache mark. It
reads nothing else of them, keeps nothing, and sends them nowhere but where Claude Code sends
them; the main chat's requests, and every other request, go on as Claude Code made them. It
looks for an organization's managed settings first, and where they are, it adds nothing.

`/fewer-install` looks for Fewer first: it runs `fewer --version` from your PATH and from where
Fewer is usually put, and reads Fewer's settings file (`config` in Fewer's folder) to see whether
Fewer is on. It runs the install only after your yes.

For Fewer's slash commands it runs Fewer's program with that command's own fixed words
(`fewer tokens`, `fewer on` and so on), found the same way, and shows what it printed.

For web answers it reads the same file's `web_short` line and, once Claude Code has allowed and
run a WebFetch or WebSearch call of the main chat, hands a long answer to Fewer's program
(`fewer hook web-short`), which keeps it in Fewer's folder and gives back the short version. The
plugin fetches and searches nothing itself.

The plugin sends nothing anywhere: it makes no network call and collects nothing. Only
`/fewer-install`, after your yes, downloads Fewer from GitHub. The plugin itself changes none of
Claude Code's settings; Fewer's install does, as above. Removing the plugin
(`/plugin uninstall fewer@fewer`) leaves Fewer as it is.

</details>

## What it needs

A recent Claude Code: the line is drawn by a mod, and it follows the chat's size with mod events
that older versions may not have, in which case Claude Code does not load the plugin at all.
Tested with Claude Code 2.1.332 (mods themselves came in 2.1.287 in the terminal, 2.1.299 in the
VS Code extension and 2.1.286 in the Desktop app). The Desktop app loads no plugins in a WSL
session. The line also needs Fewer 1.2.9 or later, the
first that writes it (`fewer update` gets it).

Apache-2.0, as Fewer.
