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

One line above the prompt shows what Fewer saved, or how much a long chat re-reads with every reply.

**Where and what**
- It shows in the terminal, the VS Code extension and the Desktop app.
- It is dim, except for the /clear advice below.
- It says what `fewer tokens` says, for example:
  - `Fewer: 94% fewer tokens per message, about 12.6M saved`. This shows once Fewer can compare at least 10 chats from before it with 10 since.
  - It compares each message you send with yours from before Fewer at the same point in a chat.
  - It compares only where that is fair. `fewer tokens` says why when it is not: for one, a chat with half of its messages compared.
  - `Fewer: on; it compares after 10 chats (3 so far)` shows before that.
  - `Fewer is not installed: /fewer-install` shows when Fewer is not on this computer.

**In a long chat**
- The line says instead how much the chat re-reads with every reply.
- It is counted as Fewer's hint counts it: all that Claude read for the chat's last reply, cached or not.
- `Fewer: this chat re-reads 120K tokens a reply` shows from 100,000 tokens.
- `Fewer: 180K a reply; /clear when you start your next task` shows from 150,000 tokens. It is not dim. This is the size at which Fewer's hint tells you the same.
- After `/clear`, Fewer carries over where you were.
- A helper's replies (a subagent's) do not count.
- After `/clear` the line says what Fewer saved again at once, after a compaction within 30 seconds, until the chat is long again.

**When Fewer is off**
- There is no line.

## Fresh chats by themselves (on unless you turn it off)

The plugin does the `/clear` for you. Once a chat re-reads 80,000 tokens a reply, your next message goes to a fresh chat.

**What happens**
- Claude Code shows the message held back for a moment ("Fewer: this chat re-reads 90K tokens a reply, so your message goes to a fresh chat").
- The chat is cleared and Fewer carries over where you were.
- Your message is sent again, word for word, into the new chat.
- Fewer keeps the chat before word for word. Its history and search tools find anything in it.
- If the message cannot be sent again, it goes back into the prompt box.

**What it leaves in the chat**
- A short reply (under 4 words, such as "yes", which answers the last reply).
- A slash command.
- A message with a picture or an `@file`.
- A message sent while Claude is working.
- A fresh chat whose very first request was already that long (a long carry-over, many tools). It is not made fresh again until it has grown 30,000 tokens past that first request, with or without work running.
- Before 1.3, each message there went to another fresh chat.

**How to turn it off**
- `fewer autoclear off` turns it off.
- With Fewer off it does nothing.
- Either counts from your next message, as a `busy` line you add does.

### While work runs in the background

Your next message goes to a fresh chat at 80,000 tokens also while work you started still runs. That work is a command, a workflow, a helper or a monitor.

**What carries over**
- The work goes on, and its results come into the fresh chat.
- The plugin tells the fresh chat of each task still running, with its id and what it was started for, so Claude can still read or stop it.
- Of a monitor it also tells when it started and the latest its time limit stops it. No notice comes then, nor for a task you stop yourself. Claude Code gives Claude no tool that shows whether a task still runs.
- A helper that hands off in the fresh chat (its own chat grew long) brings the job it was given, whole, which was in the chat before alone.
- Fewer reads that helper's chat in the parts each /clear splits it into.
- A helper resumed with SendMessage keeps the job it was first given.
- A helper Claude Code moved to the background counts as running once its list names it.
- A workflow's agents report to their workflow, not to the chat. So the fresh chat told of the workflow carries them, its result coming there.

**When the message stays in the chat until the work has ended**
- A helper runs whose job the plugin did not note (a named helper, a fork, a helper's own helper).
- A monitor runs whose time limit it was not given.
- A helper's handoff is held until the other helpers started with it are done. Fewer's record of that helper is found only from the chat it ran in.
- Work runs that was started with no task named.
- Claude Code's list of the work still running, at the end of the last reply, does not name each task. That is so before the first reply's end, or for a task started after it. The next reply's end lists it.

**How Fewer hears an end**
- Fewer hears every end: Claude Code's notice, a stop, and the ends a notice may not tell (a monitor at its time limit).
- It hears the last from Claude Code's own list of the work still running at the end of each reply.

**To keep every message in the chat while work runs**
- Add `busy = off` to Fewer's config (`config` in Fewer's folder).
- Then the next message goes to a fresh chat once the last of the work has ended and its result is in the chat.
- `fewer autoclear off` turns off every fresh chat, this one too.

**Other `busy` lines**
- `busy = compact`: once a reply re-reads 150,000 tokens and work still runs, the plugin runs Claude Code's own `/compact` right after that reply. It makes no fresh chat while work runs.
  - The work goes on and its notices come into the compacted chat.
  - Claude is told what still runs. Claude Code names the commands, monitors and helpers. The plugin adds each workflow.
  - The next one waits until the chat has grown past that size again.
- `busy = fresh`: the fresh chat while any work runs, from 150,000 tokens. It also applies while a helper whose job the plugin did not note, or a monitor whose time limit it was not given, runs.
- `busy_at = 200000` sets the size for any of them (a whole number from 50,000 to 900,000).

**Fresh helpers**
- The same can be turned on for helpers (subagents) with `fresh_helpers = on` in Fewer's config.
- It is off by default: on our long helper benchmark it cost more, as a fresh helper redoes work.
- Once one step of a helper reads 200,000 tokens, the plugin stops it. Its next tool calls are refused, so it ends with a short note of what is done, what is left and what it found.
- The plugin then runs the same job in a fresh helper that goes on from the note.
- Up to 4 fresh helpers a job, one after another.
- Claude waits as for any helper and gets one report, the last one's.
- Forks, teammates, a helper's own helpers and helpers you stop are left alone.

**Several helpers in the background**
- When Claude starts several helpers in the background at once, the plugin holds their reports until the last one is done.
- It hands them over in one message, each as its helper wrote it.
- So the main chat reads its whole chat once instead of once a helper.
- With `short_report = on` in Fewer's config (off by default), a background helper's report comes without the notes Fewer kept on each file it read. `fewer notes KEY` prints them, word for word.
- With `remember = on` or `learn = on` (off by default), a background helper's notes or programs are kept as a foreground helper's are. Its report comes as its helper wrote it.

## Elephant memory for agents (on unless you turn it off)

An elephant remembers where the water is; it does not carry it. Fewer keeps long helpers and workflow agents small by leaving old tool output out of what Claude reads.

**What it does**
- A helper or a workflow's agent re-reads its whole chat at every step. Most of what it re-reads is old tool output.
- Claude Code does not shorten an agent's chat unless its type sets a compaction point (below). So the plugin asks Anthropic's API to.
- Once an agent's chat reads 60,000 tokens, its oldest tool outputs and the texts its tool calls wrote are left out of what Claude reads.
- The newest 3 are kept. This happens in batches so the prompt cache holds.
- Every tool call stays in the chat (what was run or read, and where). So the agent runs or reads again what it needs.
- Claude Code's own copy of the chat stays whole.
- The main chat is changed only in deep mode (below). Short helpers are left as they are.
- Its savings on long agents are being measured. None of our benchmark's agents has grown past 60,000 tokens yet, so none of them has used it so far.

**Turn it off**
- `fewer autoclear off` turns it off with fresh chats.
- `agent_memory = off` in Fewer's config turns it off alone.
- Nothing is added where an organization's settings or a data rule apply.
- If the API refuses it once, the plugin sends requests as Claude Code made them for the rest of the session.

**Deep mode** (`main_memory = on` in Fewer's config; off unless you set it)
- In one long turn, the main chat's old tool outputs are left out the same way, once its chat reads 40,000 tokens.
- `main_memory_at = N` sets that point. N is a whole number from 20000 to 900000.
- Any other value gives 40,000, and one note in the plugin's log. The helpers' 60,000 stays.
- It works only where Claude Code sends the whole chat: `fewer threads off`, which Fewer never does by itself.
- It clears only where Claude Code sends the context-management beta.
- Where Claude Code sends none, the main chat's requests go as Claude Code made them. That happens when you or your company turned Claude Code's experimental betas off, CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1.
- Then the plugin's log says once what to type. Elsewhere than Anthropic's own API, it says that nothing can be added there.
- `main_memory_beta = on` in Fewer's config (off unless you set it) is that yes. The plugin then sends that one beta itself, with the main chat's requests that carry the edit.
- It does so on Anthropic's own API (api.anthropic.com) alone.
- Bedrock, Vertex, a gateway or a proxy set as ANTHROPIC_BASE_URL get nothing added.
- Behind a forward proxy, HTTPS_PROXY, the requests still go to api.anthropic.com, so it is added there.
- Where Claude Code sends the beta itself, the line changes nothing. A helper's requests never get it.
- `main_memory_beta = off`, or no line, turns it off.
- If the API refuses the edit once, the main chat's requests go as Claude Code made them for the rest of the session. The helpers' memory goes on.
- `main_memory = off`, or no line, turns deep mode off.

**Old thinking** (`main_thinking = N` in Fewer's config; new, off unless set)
- It works with deep mode on. Each request that leaves out the main chat's old tool outputs also asks the API to leave out its old thinking.
- That is the thinking of the steps whose tool outputs are left out. The N newest thinking turns are kept at least.
- N is a whole number from 1. Any other value gives nothing, and one note in the plugin's log.
- So what is left out moves only when a batch of tool outputs does, and the cache holds.
- Not proven yet: whether the API takes it in the middle of one long turn, and whether Claude's later work stays right without its earlier thinking.
- If the API refuses it, the thinking stays for the rest of the session. Old tool outputs are still left out.
- No line turns it off.

**A longer window for workflow agents** (off unless set)
- `helper_window = 200000` in Fewer's config (100000 or more) gives them an agent type of Fewer's own, `fewer-flow`. Fewer's rules then name it in every Workflow script.
- It has Claude Code's own compaction at that many tokens. So a long workflow agent's chat is summarized (near 167,000 at 200000) instead of growing on. It starts from your next `fewer on`.
- Helpers started with the Agent tool keep `fewer-worker`, without it. Fewer's handoff makes them small first.
- It is not yet measured with a real model.
- Take the line out (then `fewer on`) to go back.

**Two more lines** (each off unless set and being measured)
- Each adds one sentence to the main chat's rules, from your next `fewer on`. A helper's and a workflow agent's rules never change.
- `one_message = on` asks that changes to several files, too, go in one message with the command that checks them last, unless the job asks otherwise. Claude Code starts the call after an Edit or a Write only when that one has ended.
- `one_copy = on` asks that a program Claude wrote in the chat be changed in its own file. It is never copied under a new name unless the job asks for a copy.
- Take a line out (then `fewer on`) to go back.

**Reading files**
- Explore and Plan helpers never edit. They read files with `fewer read` (one call for every file, nothing lost) instead of reading them whole with Read.
- A helper whose job names files gets the parts of them its job asks about first.

## Fewer's slash commands with no reply of Claude's

Fewer's own slash commands answer by themselves, without a reply from Claude.

**The commands**
- `/fewer-tokens`, `/fewer-analyze`, `/fewer-memory`, `/fewer-on`, `/fewer-off` and `/fewer-claude-md` are commands Fewer's install adds to Claude Code.
- `/fewer-claude-md` comes with its `-on` and `-off`: helpers and workflow agents read your CLAUDE.md files (the default), or start without them.
- Its old name `/fewer-subagents-claude-md` still works.

**Without the plugin**
- Each command runs Fewer and then has Claude show what it said.
- That is a reply that re-reads the whole chat.

**With the plugin**
- Fewer's own program answers.
- What it printed is shown to you alone. No request goes to the model and no turn starts.
- Words typed after the command's name run nothing.
- Where Fewer's program or its folder is not found, the command runs as before.

## Web pages and searches in short (on unless you turn it off)

Claude gets web pages and searches in a shorter form when that is allowed. Your own rules and your organization's policy still apply.

**In a terminal**
- Claude reads the web with `fewer web`. It shows the part of a page that answers and keeps the whole.
- Inside a session, Fewer reads a site by itself only when a rule that session surely loads already allows Claude Code's WebFetch for it. This covers `fewer web` and the page your message names before Claude's first reply.
- The rule is `WebFetch` or `WebFetch(domain:HOST)`. It can be on the command line, in the managed settings, in your own settings.json, or in the start folder's .claude/settings.local.json. It never counts in a project's committed settings.json.
- Otherwise Claude uses Claude Code's own WebFetch, which asks you as always.
- Answering its "Yes, and don't ask again" for a site saves such a rule in the project's local settings. It counts in a session started at the project's root.

**`fewer web` typed by hand in your own shell**
- It reads as before.
- Your organization's policy holds there too. That means its MDM profile and server-managed settings: their deny and ask rules, hooks and switches.
- A managed `disableAllHooks: false` keeps your own hooks on for it.
- A managed true turns none off: only the highest managed source counts for Claude Code.

**Helper agents**
- A Bash rule that allows `fewer web` lets a helper agent run it too, past that agent's own tool limits, as Bash allows curl.
- Your organization's policy holds there too. That means its MDM profile and server-managed settings.

**When Fewer leaves the read to Claude Code's WebFetch**
- A skill, an agent or a command brings hooks in its own file, or a skill folder is a plugin of its own.
- Fewer cannot be sure there are none. These cases count:
  - a front matter in another form than YAML's plain block one, or with a line break YAML takes that Fewer does not, such as a lone CR;
  - a list in a plugin's plugin.json or its marketplace entry that it cannot follow;
  - a folder of commands or agents deeper than Claude Code looks (32 folders deep, 4,096 folders);
  - more than 64 git repositories in a project (it looks in submodules and nested repositories too);
  - a project outside git of more than 10,000 folders, where it looks for nested .claude folders.

**In the VS Code extension, and in any session a program runs**
- `fewer web` reads nothing there, because it cannot see that program's permission answers.
- Claude uses Claude Code's own WebFetch and WebSearch, and reads a long answer of theirs again with every later reply.
- There the plugin does what `fewer web` does, after the call.
- Claude Code checks the call as always (your rules, your yes or no, your hooks) and runs it.
- When the answer is long (6,000 characters or more), Claude gets the parts of it that match the call's question.
- The whole is kept in Fewer's folder (`addons`, for 7 days), with the command that reads on in it (`fewer read FILE --from LINE`).
- A search keeps every link. Only its texts are given in short.

**What is left as it came**
- An answer is changed only when the short version is at most half of it.
- A call that was refused or failed is left as Claude Code gave it.
- A short answer is left as it came.
- An answer in a form the plugin does not know is left as it came.
- A helper's own web calls are left as they came.

**Turning it off**
- `web_short = off` in Fewer's config turns it off.
- With Fewer off, it does nothing.

## A smaller start

The plugin sends some of Claude Code's tool descriptions shorter. This lists what stays word for word, when it stops, and how to turn it off.

**What is sent shorter**
- Every reply sends Claude Code's own tool descriptions again.
- The plugin sends some of them shorter: Agent, Skill, ToolSearch and Workflow, and ScheduleWakeup where a chat has them.
- They are the same in every request of a chat, a helper's and a workflow agent's too.
- Every tool stays, with its name and its inputs exactly as Claude Code wrote them.

**What stays word for word**
- What asks for your yes.
- What guards your files, account and secrets.
- Destructive commands, git, limits, and what a tool returns.
- MCP and plugin tools go as they came, whole.
- Any description that is not exactly one the plugin knows goes as it came, whole. That includes another Claude Code version or your own setup.
- The plugin's log says once a session which descriptions went whole and why.
- Claude Code 2.1.332 words its tools one way for Claude Opus 5.5, Fable 5.2, Sonnet 5.5 and Haiku 5.5.
- It words them another way for Claude Sonnet 5, Sonnet 4.5 and Haiku 4.5.
- The plugin knows both, each line in that model's own words.

**On, off and stopping**
- It is on with the plugin. `compact_tools = off` in Fewer's config turns it off.
- It does nothing with Fewer off, or where an organization's managed settings apply. The plugin's log says which, once a session.
- It stops for the rest of a session in one case. The API refused a request sent so, for its body (400, 413 or 422), but not as Claude Code wrote it. The same goes for a gateway set with `ANTHROPIC_BASE_URL`.
- That request is sent once more as Claude Code wrote it.
- Any other answer (a key, a rate limit, a server error) comes back as it came, never sent twice. The start stays on.
- Turned off during a session (`fewer off` or `compact_tools = off`), the next request goes as Claude Code wrote it.
- Turned on again, it starts with the next session.

**Agent by name only (`defer_tools = on`)**
- It is off unless set, because it is being measured. It goes in Fewer's config.
- It sends Claude Code's Agent tool by name only, through Claude Code's own tool.describe hook.
- Claude Code keeps Agent behind its ToolSearch, as it does its other rarely used tools.
- The plugin names Agent in the chat's first note of deferred tools. Claude loads it (`select:Agent`) when a job needs it.
- Agent stays whole where your chats of the last 30 days called it.
- Fewer's install writes the others into its config, `savers.defer`.
- After an earlier install, `fewer on` writes it once the switch is set. With no such line it stays whole.
- Agent stays whole from the next chat once a chat calls it. The plugin notes the call in `defer-called` in Fewer's folder, for 30 days.
- Agent stays whole in a chat whose first message asks for helpers. That means a helper, subagent, workflow, multi-agent or Explore agent, the Agent tool, or several agents at once.
- A slash command such as /cost first is no message. With /context first, Agent stays whole.
- Workflow always goes whole. Its own words say to start one only when you ask, and Claude Code runs a call of a tool not loaded.
- Each chat decides as it starts, with the config as it is then.
- A change counts from the next chat or /clear.
- While the switch is on, a resumed chat keeps how it began (begun whole, whole). None of its requests is written anew.

**The list of agent types (`defer_list`)**
- Claude Code puts the list of agent types for the Agent tool into every chat's first message.
- In such a chat the list rides with the tool. It is left out of the first message and stands at the end of Agent's description, word for word.
- So Claude reads it the moment it loads Agent.
- A later list, of an agent added since, comes as Claude Code wrote it.
- This holds only for a list of Claude Code's own agent types, in Claude Code's own words, and Fewer's four moves.
- It holds only where tool search is surely on. It does not hold for `ENABLE_TOOL_SEARCH=auto`, nor for a model Claude Code sends without it, such as claude-3-7-sonnet.
- With an agent of your own in the list, the list stays in the first message, whole. That means your project's agent or a plugin's.
- An agent that takes the name of a type of Claude Code's, Explore say, counts too.
- `defer_list = off` in Fewer's config keeps the list in the first message in every new chat.

**Resumed chats and forks**
- A resumed chat keeps the list where it began, whatever the line says by then.
- Its transcript must show that it began by name and that no message carried the list.
- The list must name the types it began with. With an agent added since, it comes whole.
- With `defer_tools = off` or Fewer off since, the plugin does nothing. Claude Code writes the list into that chat's first message again.
- A chat resumed as a fork (`--fork-session`) gets the list in its first message.
- Claude Code sends a fork's tools as the chat before had them. Nothing tells the plugin where that chat's list was.
- After `/model` and a compaction, the same types in the new model's words are left out again. Agent's description keeps its characters.

**When it does not apply**
- Fewer cannot know beforehand if an endpoint refuses deferred tools.
- Claude Code then sends the request again with every tool whole.
- The list then stands at the end of whole Agent's description instead of in the first message. The words are the same, in one place.
- An Agent call made without loading the tool runs, as Claude Code runs any call of a tool not loaded, with the types unread.
- With Fewer installed, the lean prompt names `fewer-worker`.
- With the plugin alone, no rule names a type. A call that names none starts Claude Code's general-purpose agent.
- Nothing is removed or rewritten in a request where Claude Code's tool search is off. Every tool goes whole.
- With Fewer off, or where an organization's managed settings apply, nothing changes from the next chat on.

**A skill**
- Fewer's rules have Claude read a skill with `fewer skill NAME "the job"`. It gives a SKILL.md whole, whatever its size.
- A part chosen for the job can leave out a step it needs.
- `safe_skills = part` in Fewer's config gives a skill past 12,000 bytes in part.
- The part is in the file's own order and word for word. It holds:
  - its start;
  - every heading;
  - every block of steps (under a heading such as Workflow, Steps or Usage, and every numbered list of three items or more, their code with them);
  - every line that says MUST, NEVER, ALWAYS, IMPORTANT and the like;
  - every line that names another of the skill's files;
  - then the sections that share the most words with the job.
- Each piece left out is named in its place, with its size and `fewer skill NAME --all`.
- A step written in another shape can be left out.
- Claude Code's Skill tool stays, and loads any skill whole.
- `safe_skills = off` cuts a skill as before: past 6,000 bytes, its start and the sections that share the most words with the job.

## The first request's cache mark

In some setups the plugin adds one extra cache mark to a chat's first request. It turns off with `first_mark = off`.

**When the mark is needed**
- Claude Code's experimental betas are off (`CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1`). SlopCodeBench's harness and some gateways and providers' setups set it.
- Then Claude Code marks only the message for the prompt cache.
- Its own attachments and what Fewer read ahead come after the mark. They are paid in full in the chat's first request and written to the cache by the second.

**What the plugin does**
- Fewer's read-ahead must have found that the message surely asks for a change in the project, so that a second request follows.
- Then the plugin adds one more mark at the end of the first request. It is a copy of Claude Code's own.
- The second request reads that part from the cache.
- The second request is marked on that block again only when the first reply put more than 16 blocks after it, past where the API looks back.

**When nothing changes**
- With the betas on (`claude -p` as it comes, the VS Code extension), Claude Code's mark is at the end already.
- A question goes as it came.
- An order whose answer is a reply goes as it came. Examples: "show me the diff only", "or tell me there is none".
- A helper's or a workflow agent's request goes as it came.
- Every other request goes as it came.

**When to turn it off**
- A run cut short after its first reply (`--max-turns 1`) cannot be seen from the request. It pays more with the mark, so turn it off there.
- `first_mark = off` in Fewer's config turns it off.
- Like the smaller start, it does nothing with Fewer off or where an organization's managed settings apply.

**If a request is refused**
- A request refused with the mark goes once more as Claude Code wrote it.
- None is marked again that session.
- The smaller start is not turned off for it.

## What `/fewer-install` runs

`/fewer-install` shows the command first and asks yes or no. It runs the command only after your yes.

On Mac and Linux:

```
curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh -s -- --yes
```

On Windows, in Windows PowerShell, started as Fewer's own install script starts it. That is `powershell -NoProfile -ExecutionPolicy Bypass`: without your profile, scripts allowed for this run only, and with Windows PowerShell's own module folders.

```
$env:FEWER_YES = "1"; irm https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1 | iex
```

**What the command does**
- It is Fewer's usual one-line install.
- It downloads Fewer from GitHub and checks it against the release's checksums.
- It puts Fewer in `~/.local/bin` (on Windows `%USERPROFILE%\.local\bin`) and adds that folder to your PATH.
- Then `fewer install` sets Fewer up in Claude Code.

**What `fewer install` sets up**
- It registers Fewer's MCP server with `claude mcp add`. So it needs Claude Code's `claude` command.
  - It uses the one on your PATH.
  - Else it uses the one that comes with Claude Code's extension for VS Code, Cursor, Windsurf or VSCodium. It does not use the Desktop app's.
- It changes Claude Code's settings, after keeping a copy of the file:
  - Fewer's hooks;
  - Fewer's agent as the main agent;
  - allow rules for Fewer's read-only commands (`fewer read`, `table`, `look`, `changes`, `tool` and `skill`);
  - two env settings (`CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT` and `CLAUDE_CODE_TOTAL_TOKENS_REMINDER`), and `FEWER_HOME` when you set your own;
  - Fewer's own MCP server turned off, as Claude runs Fewer's commands instead;
  - skills listed by name only (`skillOverrides`): yours and Claude Code's own.
- On skills:
  - These are set before your first chat only for Claude Code 2.1.332.
  - Each still loads by its name.
  - One you set yourself is left as you set it.
  - `skills = all` in Fewer's config keeps them all whole.
- It adds Fewer's agents and slash commands in Claude Code's folder.
- It saves your Claude Code chats on this computer, secrets hidden, for Fewer's token count and memory.

**After the install**
- `/fewer-install` says whether Fewer is installed and on (then open a new chat), or what to run.
- `fewer off` takes the settings back out.
- `fewer uninstall` takes it all out.

**When Fewer is installed already**
- `/fewer-install` asks nothing and installs nothing. It says so and names one command:
  - `fewer update`;
  - `fewer on`, when Fewer is off;
  - `fewer install`, when its program is there but it is not set up in Claude Code yet.

## What it reads, runs and sends

This lists what the plugin reads, runs and sends, feature by feature, for anyone checking what it does on their computer.

**The line**
- The plugin reads one small file that Fewer writes: `line.json` in Fewer's folder (`~/.fewer`, or the folder `FEWER_HOME` names).
- It reads it when a chat starts, after each reply and every 30 seconds. It runs no program for it.
- Fewer writes the file when you run `fewer tokens`.
- With this plugin installed, Fewer also counts it again in the background, at most every 10 minutes, when a chat starts.
- The chat's size comes from Claude Code itself, the figures its status line has: when a chat starts, after each reply, and every 30 seconds.

**Fresh chats**
- It reads the `autoclear` line of Fewer's settings file (`config` in Fewer's folder) after each reply.
- It runs Claude Code's own `/clear`, and sends your message again through Claude Code.
- It notes the work a chat started in the background (the task each tool call's result names).
- It notes each task's end: Claude Code's notification of it, and Claude Code's own list of the work still running at the end of each reply.
- It reads the `busy` and `busy_at` lines too.
- It runs Claude Code's own `/compact` or `/clear` while work runs.
- It notes the chat's size before and after each in its log (`plugin-log.json`: numbers only).

**Elephant memory**
- It reads the same file's `agent_memory` line.
- It looks at the requests Claude Code itself sends to Anthropic's API for a helper or a workflow's agent.
- To a long one it adds one item, the API's own context editing (clearing old tool uses), and one cache mark.
- It reads nothing else of them, keeps nothing, and sends them nowhere but where Claude Code sends them.
- The main chat's requests, and every other request, go on as Claude Code made them.
- It looks for an organization's managed settings first. Where they are, it adds nothing.

**`/fewer-install`**
- It looks for Fewer first. It runs `fewer --version` from your PATH and from where Fewer is usually put.
- It reads Fewer's settings file (`config` in Fewer's folder) to see whether Fewer is on.
- It runs the install only after your yes.

**Fewer's slash commands**
- It runs Fewer's program with that command's own fixed words (`fewer tokens`, `fewer on` and so on), found the same way.
- It shows what the program printed.

**Web answers**
- It reads the same file's `web_short` line.
- Once Claude Code has allowed and run a WebFetch or WebSearch call of the main chat, it hands a long answer to Fewer's program (`fewer hook web-short`).
- That program keeps the answer in Fewer's folder and gives back the short version.
- The plugin fetches and searches nothing itself.

**What it sends**
- The plugin sends nothing anywhere. It makes no network call and collects nothing.
- Only `/fewer-install`, after your yes, downloads Fewer from GitHub.
- The plugin itself changes none of Claude Code's settings. Fewer's install does, as above.
- Removing the plugin (`/plugin uninstall fewer@fewer`) leaves Fewer as it is.

## What it needs

A recent Claude Code: the line is drawn by a mod, and it follows the chat's size with mod events
that older versions may not have, in which case Claude Code does not load the plugin at all.
Tested with Claude Code 2.1.332 (mods themselves came in 2.1.287 in the terminal, 2.1.299 in the
VS Code extension and 2.1.286 in the Desktop app). The Desktop app loads no plugins in a WSL
session. The line also needs Fewer 1.2.9 or later, the
first that writes it (`fewer update` gets it).

Apache-2.0, as Fewer.
