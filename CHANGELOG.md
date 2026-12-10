# Changelog

## 1.3.0 (2026-12-10)

- Update with `fewer update`, then start Claude Code again. Much of 1.3 is in Fewer's plugin, and
  `fewer update` now updates it too where you have it: `claude plugin marketplace update fewer`,
  then `claude plugin update --scope user fewer@fewer`. Where it cannot, it says so and gives the
  two commands to type in a Claude Code chat; `fewer update --no-plugin` leaves the plugin as it
  is.
- `fewer tokens` says plainly what Fewer saved. Each "Saved" line says what it covers ("Saved: 30%
  fewer tokens for each message since Nov 26 (about 3.8 billion tokens)", or "Saved in the last 7
  days: …"). Under it a small table, one thing a row, before Fewer and with it, and the change in
  words ("30% fewer", "12% more", "same"): the tokens Claude reads to answer one message, the
  steps it takes for one message, the tokens a new chat starts with. One sentence says what was
  compared ("Counted from 48 of your chats before Fewer and 73 since Nov 26 (8,807 and 1,382
  messages)."), and the card ends with what to do next. Every other line of the old card is
  behind `fewer tokens --why` (typed in a terminal), word for word. No number and no way of
  counting changed.
- The token card counts right. A setting line with no time switches a chat only from its own
  file's next timed line (a chat that never ran with Fewer was counted on Fewer's side). Sessions a
  program ran (`claude -p`) are apart from your chats: "and N sessions that programs ran". The
  per-message comparison is said only when it is fair; otherwise the card says why and where the
  tokens are. Never "about 0 tokens saved": "no saving shows in this comparison", and no badge.
- The token card says when one chat holds most of your tokens, and why. When one chat of two or
  more is half or more of your tokens with Fewer, `fewer tokens` adds a line with its exact
  share: "one chat is 95% of your tokens with fewer". Where that chat's own counts show why it
  never moved to a fresh chat, the line says it: the chat ran a command in the background or a
  monitor, went on for 100 replies or more that re-read 200K tokens or more each, and fresh chats
  are on: "it never moved to a fresh chat because it had started work in the background".
  Otherwise its share alone, above the card's advice. Numbers only, as before: two more counts a
  chat are kept, never its words. The line above the prompt is as it was; counts kept by an
  earlier version still load, and only a chat long enough for that line is counted again.
- The token card says so plainly when Fewer made no difference you can measure. Where its total
  is within 0.1% of your tokens either way, `fewer tokens` begins "fewer made no difference you
  can measure in the last 7 days: your chats re-read about the same with it as without it
  (within 0.1%)", the line above the prompt says "Fewer: no difference you can measure in 7
  days", and no reason is given under it that reads as a cost. Before, a total that small on the
  losing side read "fewer saved you no tokens", as if Fewer had cost you. A real loss or a real
  saving (0.1% or more) keeps its own words.
- Fresh chats for chats that run work in the background, with Fewer's plugin. Until now a chat
  that had once started a command, a monitor, a workflow or a helper in the background was never
  moved to a fresh chat, however its work ended, so a long one re-read itself whole at every
  reply for good. Now the plugin notes each task by the id Claude Code gives it, and its end by
  Claude Code's notification and by Claude Code's own list of the work still running, read at
  each reply's end (a command you moved to the background yourself counts too, and a task you
  stopped or a monitor at its time limit counts as ended). And from 80,000 tokens your next
  message goes to a fresh chat also while that work still runs. The work goes on, its results
  come into the fresh chat, and the plugin tells the fresh chat of each task still running, with
  its id and what it was started for; of a monitor also when it started and the latest its time
  limit stops it, since no notice may come then. A helper that hands its job off in the fresh
  chat brings the job it was given, whole (also after SendMessage, and with `<`, `>` and `&` as
  you wrote them), and Fewer reads that helper's chat in the parts a `/clear` splits it into.
  A workflow's agents report to their workflow, not to the chat, so the fresh chat that is told
  of the workflow carries them, its result coming there. The message stays in the chat, until
  that work has ended, while a helper runs whose job the plugin did not note (a named helper, a
  fork, a helper's own helper), a monitor whose time limit it was not given (Claude Code 2.1.332
  gives every monitor one), a helper's handoff held for the helpers started with it, or work
  started with no task named; and until Claude Code's list names each task. A
  chat that starts past 80,000 tokens (a long carry-over, many tools) is not made fresh again
  until it has grown 30,000 past its first request. `busy = off` in Fewer's config keeps every
  message in the chat until all the work has ended; `fewer autoclear off` turns off every
  fresh chat, this one too. Shown with the real Claude Code against a made-up API: a command,
  a background helper and a monitor carried through two fresh chats in a row; and a workflow
  with one agent, then two at once, beside two monitors asked for as persistent, carried
  through two fresh chats, the workflow's result with every agent's report coming into the
  second.
- New, off unless set, with Fewer's plugin: two more forms of it. `busy = compact` in Fewer's
  config: a chat that re-reads 150,000 tokens while work runs gets Claude Code's own `/compact`
  right after that reply, and no fresh chat while work runs; the work goes on and Claude is told
  what still runs. `busy = fresh`: from that size your next message goes to a fresh chat while
  any work runs, also a helper whose job the plugin did not note or a monitor whose time limit
  it was not given. `busy_at = N` sets the size for either (50,000 to 900,000).
- A long helper hands its job to a fresh one sooner: at 60,000 tokens, or 40,000 past the size
  its chat started at where that is more (before: at 100,000 for every helper). A helper re-reads
  its whole chat at every step; one that starts big (many tools, a long job) still gets 40,000
  tokens of work first. The fresh helper now also gets Fewer's record of the one before it: the
  files it changed, the files it read, its last commands and where its chat is kept (1,500
  characters at most; it goes into the helper's job, not into the main chat). To go back:
  `handoff_at = 100000` in Fewer's config (any number from 30,000 sets the point for every
  helper); `handoff_at = off` stops handoffs. Measured on A1 (one helper fixes 10 failing tests,
  then reviews 40 files, its chat growing for some 60 steps; three runs a round, two rounds on
  GitHub's machines): 1.3's point used 145,698 and 131,521 tokens with 6 of 6 answers right, the
  100,000 point 278,249 and 293,756 with 5 of 6, for about the same dollars.
- One helper unless you say how many. Fewer's rules for the main chat have one sentence more:
  "When helpers do a job: one helper unless the user says how many or its files do not fit in one
  (each costs a start and a report)." A number you name is kept as you asked. It is in every new
  chat and has no switch of its own. Measured on M1C, a 20-file review that says only "use
  helpers" (three runs a round, two rounds on GitHub's machines): 53,739 and 78,144 tokens with
  the sentence, 78,157 and 77,905 without it, 12 of 12 answers right.
- Fewer's rules have two sentences more, for the main chat and for helpers: "Take the shortest
  path to a working result: the least change that does all that was asked, reusing what is
  there; no extras nobody asked for, no rewriting what works. Before you finish, make sure it
  works (run the tests or try the examples given) and fix what fails."
- Fewer's rules have one sentence more for when you ask for the Read tool by name: "where the
  user asks for the Read tool instead, every Read call in one message". In one measured job
  Claude sent 16 such Read calls four at a time, and the growing chat was read again at every
  batch. `fewer read` stays the first way to read.
- Fewer's helpers write nothing between their tool calls, and their report is only the facts the
  job asked for, one line each: no headings, no account of their steps.
- New, off unless set (`helper_window = 200000` in Fewer's config; 100000 or more): Claude
  Code's own compaction point for a workflow's agents. Fewer's handoff reaches only helpers
  started with the Agent tool; a workflow's agent has none, and its chat grows on. With the
  line, a workflow's agents get an agent type of Fewer's own, `fewer-flow` (fewer-worker's
  file under its own name, with `autoCompactWindow`), Fewer's rules name it in every Workflow
  script, and such an agent is told to read again with `fewer read` what it needs word for
  word after a compaction; from your next `fewer on`. Helpers started with the Agent tool keep
  `fewer-worker` with no compaction point: on A2 (one such helper reads 40 files whole, one a
  step) a point at 100,000 used 3% and 4% more tokens, 31% and 33% more dollars and was a third
  slower, all answers right (one run a round, two rounds on GitHub's machines), since that
  helper hands off first anyway. It is not a default: with a made-up model a workflow agent's
  jobs all finished right from 150,000 up, and jobs that read several big files in one message
  ended unfinished at 100,000 and 120,000 (Claude Code stops an agent that is compacted four
  times in a row), but a made-up summary keeps every fact, and a real one does not.
  Take the line out (then `fewer on`) to go back.
- Web answers in short where `fewer web` cannot run, with Fewer's plugin. In the VS Code
  extension Claude uses its own WebFetch and WebSearch, and re-reads their whole answers at every
  later reply. Now a long answer (6,000 characters or more) to the main chat's call reaches
  Claude as the parts that match the call's question, and the whole is kept in Fewer's folder
  with the command that reads on; a search keeps every link. It comes after Claude Code's own
  permission check, and Fewer fetches nothing itself. Only when the short answer is at most half
  of the whole; a refused or failed call, a short answer and a helper's call go as they came. On
  with Fewer; `web_short = off` in Fewer's config turns it off.
- In a session a program drives (the VS Code extension, the Agent SDK), Fewer's start now says
  once that `fewer web` cannot run there, so Claude goes to WebFetch and WebSearch at once instead
  of spending a reply on a refused call. Measured: the web jobs, below.
- Fewer's own web reading now holds to Claude Code's WebFetch permission. Until now, inside a
  session, the read-ahead read a page your message named wherever no rule denied it or asked
  about it: also where Claude Code's own WebFetch would have asked you first (its default for a
  site it has no rule for) or refused (`claude -p`, plan mode, dontAsk). Now Fewer reads a site
  by itself only when a rule that session surely loads already allows Claude Code's WebFetch
  for it: `WebFetch` or `WebFetch(domain:HOST)` on the command line, in managed settings, in
  your own settings.json, or in the start folder's untracked .claude/settings.local.json, where
  Claude Code's "Yes, and don't ask again" saves one; never a project's committed settings.json.
  It searches the web only where a WebSearch rule allows it. It holds to `--setting-sources`,
  `--tools`, the folder after `/cd` and your organization's policy (its MDM profile and
  server-managed settings), and it leaves the read to Claude Code's WebFetch when a skill, an
  agent or a command brings hooks in its own file, or when Fewer cannot be sure that none does:
  a plugin's list of them it cannot follow, a nested .claude folder or repository it cannot look
  into, a file's first lines in a form it does not read. Your organization's `disableAllHooks`
  never makes Fewer read more: set to false it keeps your hooks counted, set to true it turns
  none off for Fewer. Otherwise nothing is read ahead: the
  read-ahead tells Claude at once that `fewer web` cannot read the site there (`web_note = off`
  turns that line off), Claude uses Claude Code's own WebFetch, and you get one question, as
  without Fewer. What this costs: in a terminal with no WebFetch rule for a site, the web
  saving is what Fewer's plugin takes off WebFetch's answer, not the terminal web rows' saving,
  until you allow the site. `fewer web` typed by hand in your own shell reads as before, but
  that your organization's policy now holds there too. No switch turns this off: the way to
  widen it is a WebFetch allow rule of your own.
- Not built, on purpose: Fewer's own page reading in a session a program drives (the VS Code
  extension, the Agent SDK). Every way of handing Claude Fewer's reading there either skipped
  Claude Code's permission check or read the page a second time without saving anything, so
  there Claude Code's own WebFetch reads, and Fewer's plugin shortens its answer as before.
- New, opt-in: `fewer threads off`. With Claude Code's message threads on, only a chat's newest
  message is sent after its first request, and Anthropic's API then refuses to leave old tool
  outputs out of a long chat. `fewer threads off` writes `CLAUDE_CODE_TETHER_LIVE=0` into the
  `env` part of Claude Code's settings (a copy of the file is kept), so elephant memory can work
  on long helpers; `fewer threads on` takes it out again, and `fewer threads` says which it is.
  Fewer never sets it by itself, and `fewer off` and uninstall take the line out only when
  `fewer threads off` put it there.
- Fewer's slash commands cost no reply of Claude's any more, with Fewer's plugin: `/fewer-tokens`,
  `/fewer-analyze`, `/fewer-memory`, `/fewer-on`, `/fewer-off` and `/fewer-subagents-claude-md`
  are answered by Fewer's own program and shown to you alone. Before, each one ended in a reply
  that re-read the whole chat. Without the plugin they work as before.
- The Fewer map shows before and after. Around each circle `fewer analyze` draws a thin ring at
  the size the circle would have had without Fewer, and beside its tokens how much smaller it is
  now ("−33%"). It counts as saved only what Fewer's own records show: command output Fewer
  shortened and kept whole, with its full size; its estimates are listed apart, in no total. A
  circle Fewer saved nothing on has no ring. The center says what Fewer saved of all your tokens,
  "saved 28%", from the token card's own two numbers and rounding, so the map and `fewer tokens`
  say the same for the same days. In a preview a changed circle shows the preview's own change
  instead. `--json` gives each activity its tokens without Fewer (`before`) and whether they are
  exact (`exact`); a map made from data without them draws as it did.
- `fewer analyze` shows where your tokens go: who used them, how large each reply's re-read is,
  how your largest chats climb until they are made small, and which few chats hold nearly
  everything (a part of the map's page, five lines of its summary, `observe` in `--json`).
- `fewer analyze` has three reports, each a line of its summary, shown only when it has something
  to say. The cache: of the tokens your chats read, how many came from the prompt cache, how many
  were written to it and how many were plain input, and what each cost at API list prices, with
  what the cache reads would have cost as plain input. Tool search: when 10 or more MCP tools
  load in full at the start of a chat, in how many chats, about how many tools and their tokens,
  and the Claude Code setting that keeps them out until one is needed (`ENABLE_TOOL_SEARCH`).
  Claude Code 2.1.332 writes the tools a chat loads into the chat's record; where your chats'
  records do not name them, the report goes by the size of a chat's start alone, and says so.
  Cache time: how many replies came 5 to 60 minutes after the reply before, what your chats'
  cache writes and reads cost with the 5-minute cache and with the 1-hour one, which is cheaper
  for you, which your chats use now, and the Claude Code setting (`promptCacheTtl`). Fewer
  changes none of these settings. `--json` has the three under `reports`, numbers only; the
  map's page does not show them, and data without them loads as it did.
- New, opt-in: `fewer badge`. A badge for your own README with your own saving: the percent of
  your Claude Code tokens the token card says Fewer saved in the last 7 days, and the day it was
  counted ("tokens saved with Fewer: N%"). It writes `fewer-badge.svg` into the current folder,
  a small picture made on your computer, and prints the line of Markdown that shows it; the file
  is yours to commit. No badge service is asked and nothing is sent anywhere. Where the card has
  no saving to say, it says so and makes no badge. Fewer never runs it by itself.
- The new logo: the elephant holds up one page, one line on it lit: the exact piece it
  remembered. In the README, the plugin's icon and the website; the small form, for 32 px and
  under and for a browser's tab, is the elephant's face alone. (The Fewer map's pictures are
  screenshots of 1.2.20 and still show the logo before it.)
- A website, from the benchmark's measured rows only (`site/`, GitHub Pages; the page's
  workflow fails when its numbers differ from `bench/results`). Its first screen is one cartoon
  scene that plays the story within about five seconds and then rests: chat papers bury Claude
  Code, the elephant vacuums them up and hands back the one page, with the long review's two
  measured prices under it, the headline number and the install command. Below: one slider
  (what you spend a month, what it would be with Fewer, on an even mix of the measured kinds of
  work or your own mix), how it works in three cards, and all 13 measured jobs, the weak ones
  too, one click away. Nothing moves for a reader who asked for reduced motion, and the page
  works with scripts off; it loads nothing from another site.
- The README and the website wear the cartoon: Claude Code is a small terminal with a goldfish
  for a brain (its glass head, shaped like a brain, holds it), buried in chat papers, and the
  elephant (Fewer) hands back the one exact page. The top picture carries a Claude Code name
  tag with Anthropic's logo as they made it, and the README's last line says that Fewer is an
  independent project, not affiliated with or endorsed by Anthropic. The story GIF tells it
  with the same cast: papers pile up, the goldfish in Claude Code's head goes dizzy, the elephant
  vacuums the pile and hands back the one page. The race GIF carries the two figures in a still
  band above the replay, which nothing covers. In both, the name tag stands still in every
  frame, with its mark in its own colour. One command makes the race's video and GIF from a
  folder of results (`python3 bench/race/render.py`, in bench/README.md). The README's
  benchmark part opens with the race and one small table, the rest one click away, and how
  Fewer works is one picture: without Fewer, Claude Code is buried in chat papers; with Fewer,
  the elephant hands it a short version while the full text stays on your computer.
- New, off unless set and being measured: two sentences for the main chat's rules, each a line
  in Fewer's config that takes effect at the first new chat after the next `fewer on`.
  `one_message = on`: changes to several files go in one message with the command that checks
  them, unless the job asks otherwise. `one_copy = on`: a program written in the chat is
  changed where it is, never copied under a new name, unless the job asks for a copy or the old
  one is still running. A helper's and a workflow agent's rules never change, and with both
  lines off the rules are byte for byte as before.
- The README answers "Can a run with no person in it make its cache writes cheaper?": with a plan's
  login Claude Code gives the main chat's cache a one-hour life, which costs more to write than
  the five-minute one; Claude Code has its own switch for the messages' cache life, worth about
  11% in Claude Code's own cost estimate on the JetBrains-style test's records, and the answer
  says when it costs more instead (any wait past five minutes) and which switch not to use.
  Fewer sets no such switch, and a run billed by the token already pays the five-minute price.
- CONTRIBUTING.md: how to build and test Fewer, the rules a change keeps, and how to report a
  problem.
- New, off unless set (`remember = on` in Fewer's config): a helper's notes are kept. A helper
  whose job names two files or more is asked for a note on each file. Fewer keeps the notes on
  the files it read and did not change, under your own message word for word, also of a helper
  that hands off or runs in the background; the same message again gives the next helper the
  notes in place of the unchanged files, and a changed file is read as before. A note is 400
  characters at most (a longer one is not kept), a file a Read rule
  refuses gets none, secrets are hidden, and `fewer memory clear` and uninstall delete them all.
- New, off unless set (`short_report = on`): a smaller main chat. A helper's report reaches the
  main chat without its notes on each file: Fewer keeps them, and one line in their place names
  the command that prints them, `fewer notes KEY` (with files after it: only theirs). The main
  chat re-reads every report at each later reply. With Fewer's plugin, a helper in the background
  too. A note Fewer could not keep word for word stays in the report.
- New, off unless set (`learn = on`): learn once. A python3 program that a helper wrote into its
  own command and ran with success is kept, and the next helper with the same job is offered it
  in one line: how it ran, what it is for, the command that runs it now. Offered, never run by
  Fewer. The same job: the same first message in a fresh chat, or the next helper of the same
  chat; a helper in the background counts too. A program with a secret in it is not kept;
  `fewer memory clear` and uninstall delete them.
- New, off unless set (`pick = on`): a helper that only reads (Explore, Plan, or a job with no
  word of change) gets, of the files its job names, the lines the job asks about, each under its
  own number with the definition around it. The lines left out are named by range, with the
  command that shows them. A file goes in whole, as today, where Fewer cannot tell: a job about
  the whole file, a short file, a file most of whose lines match.
- New, off unless set (`review_jobs = on`): a helper told not to edit ("Do not edit any file.",
  "Make no changes.") counts as one that only reads, so it gets the parts of its files its job
  asks about. Before, any word of change made the job one that changes files, and it got Fewer's
  recipe alone. Where Fewer cannot tell, the job stays one that changes files.
- New, on with Fewer's plugin (`compact_tools = off` in Fewer's config turns it off): a smaller
  start. Every reply sends Claude Code's own tool descriptions again; the plugin sends five of
  them shorter (Agent, Skill, ToolSearch and Workflow, and ScheduleWakeup where a chat has it;
  Claude Code 2.1.332), the same in every request of a chat, a helper's and a workflow agent's
  too. Every tool stays, with its name and its inputs as Claude Code wrote them; what asks for
  your yes, what guards your files, account and secrets, destructive commands, git, limits and
  what a tool returns stay word for word; MCP and plugin tools, and any description that is not
  exactly one Fewer knows (another Claude Code version, your own setup), go as they came, whole.
  It does nothing with Fewer off or under an organization's managed settings (its managed MCP
  file too, also where the plugin cannot tell which system it runs on). A shortened request that
  the API or a gateway refuses for what it holds (400, 413 or 422) is sent once more as Claude
  Code wrote it, and unless that one is refused the same way, nothing is shortened for the rest
  of that session; any other error goes back to Claude Code as it came, never sent twice by the
  plugin. Turned off during a session (`fewer off`, or `compact_tools = off`), the next request
  goes as Claude Code wrote it; turned on again, it starts with the next session. Checked on
  Claude Code 2.1.332's own requests against a made-up API (`plugin_check.py`): from one request
  of a chat to the next the tool list stays the same, character for character. It also works
  with Claude Sonnet 5, Sonnet 4.5 and Haiku 4.5, whose tool texts Claude Code words
  differently, and the plugin's log says once a session why a chat's start went as Claude Code
  wrote it (a description Fewer does not know, the switch off, Fewer off, no config, or managed
  settings).
- Before your first chat, the smaller start lists Claude Code 2.1.332's own skills by name only
  too (each still loads by its name), as it already did once a chat had shown them: a fresh
  computer no longer carries their descriptions in every chat's first message. With another
  Claude Code version, the `fewer update` or `fewer on` after your first chat lists them.
  `fewer update` now names the skills it lists so. New: `skills = all` in Fewer's config keeps
  every skill's description whole and takes back what Fewer listed by name; the README names
  the skills that lose a "when to use" line (keep claude-api and dataviz whole for Claude API
  or chart work). A read-only settings.json is never written over.
- Fewer's lean agent keeps TaskStop for the main chat: Claude Code names it when a command
  passes its time limit and goes on in the background. Monitor stays left out until your chats
  call it (`fewer tools all` brings every tool back).
- `fewer skill` gives a skill whole, whatever its size: a part chosen for the job could leave
  out a step the job needs. `safe_skills = part` gives a skill past 12,000 bytes in part (its
  steps, its MUST and NEVER lines and its pointers to the skill's other files always kept, each
  piece left out named with its size), `safe_skills = off` the cut as before. A skill it cannot
  find now points to Claude Code's Skill tool. Fewer's rules no longer say that it gives parts.
- A long output of a build, test, lint or install run that the command's own `| tail` let
  through still long now comes as Fewer's short view, which names the tail and keeps every
  line one call away (`short_filtered = off` keeps it whole). Searches, logs, data rows, diffs
  and anything after a `| head` come whole, as before.
- New, with Fewer's plugin (`first_mark = off` turns it off): the first request's cache mark.
  With Claude Code's experimental betas off (CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1, as
  SlopCodeBench's harness and some gateways set it), Claude Code's cache mark sits on the
  message, and its own attachments and what Fewer read ahead come after it: paid in full in the
  first request and written to the cache by the second. When the message surely asks for a
  change in the project (not a question, not "show me the diff only"), the plugin adds one
  mark at the end of the first request, a copy of Claude Code's own, so the second request
  reads that part from the cache. With the betas on nothing changes. A request refused with the
  mark goes once more as Claude Code wrote it and none is marked again that session. A run cut
  short after its first reply (`--max-turns 1`) pays more with the mark: turn it off there.
- New, off unless set (`helper_model = haiku`, or another model's name): the model for Fewer's
  helpers and workflow agents. Fewer writes it into its helper's file at your next `fewer on`,
  install or update. The main chat stays on its own model, and Fewer names no model by itself.
- New, off unless set (`main_memory = on`, and only after `fewer threads off`), with Fewer's
  plugin: deep mode. In one long chat Fewer asks the API to leave the main chat's old tool
  outputs out of what Claude reads too, as it asks for a helper's, once the chat reads 40,000
  tokens (`main_memory_at = N` sets the point: 20,000 to 900,000). Every tool call stays in the
  chat, Claude Code's own copy stays whole, and the newest 3 tool results are never left out,
  also after a rewind. It clears only where Claude Code sends the context-management beta.
  Where Claude Code sends none (you or your company turned its experimental betas off:
  CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1), the main chat's requests go as Claude Code made
  them and the plugin's log says once what to type: `main_memory_beta = on` (off unless set)
  has the plugin send that one beta itself, with the requests that carry the edit, on
  Anthropic's own API alone; so Fewer never undoes a Claude Code switch without a yes of its
  own. `main_thinking = N` (off unless set, not proven): those requests also ask the API to
  leave out the old thinking of the steps whose tool outputs go, the N newest thinking turns
  kept at least, so the cache holds between batches. If the API refuses an edit once, the main
  chat's requests go as Claude Code made them for the rest of the session (a refused thinking
  edit stops only itself), and the helpers' memory goes on. A request whose headers do not
  come as a plain object goes as it came, with one note in the plugin's log.
- SlopCodeBench's runner (`bench/scb`) has the setups `deep` (deep mode as a person turns it
  on: `fewer threads off`, `main_memory = on`, `main_memory_beta = on`, since that harness
  turns Claude Code's experimental betas off) and `deep-thinking` (`main_thinking = 1` too). A
  deep run fails when Fewer's log shows that no edit went out or that the API refused it; for
  the thinking edit it says plainly that "taken" means not refused, not that thinking was
  cleared: a plugin cannot see the API's answer to a streamed request. Its `default` setup now
  is what `fewer install` leaves: Fewer's plugin loaded and `sessions = on` written, so the
  plugin's request edits are measured there too. The new setup `cli` is the earlier default
  (no plugin): use it to repeat a run from before 2026-12-09, and do not compare a `default`
  run from now on with an earlier one.
- What was measured, with `bench/bench.py` on GitHub's machines, Claude Opus 5.5 unless said, each
  row against Claude Code alone in the same run, two rounds unless said (each round's own number).
  These rounds ran on 2026-12-09, on 1.3.0's code of that day. On 2026-12-10 the finished code
  ran the 9 everyday jobs once more on both systems, logged in with an API key: 54 of 54 answers
  right, and with Fewer every job used fewer tokens than in any run of those rounds (about 2%
  fewer, and 5 to 6% fewer with its plugin, whose start is smaller now); against that one run of
  Claude Code alone, 88.1 to 89.2% fewer tokens and 81 to 85% less in dollars at the API's
  prices. The rows:
  - The 9 everyday jobs together, 3 runs a round: on Linux 91.9% and 89.2% fewer tokens, 84% and
    83% fewer dollars, 67% and 66% less time; on Windows 93.8% and 94.0% fewer tokens, 85% and 91%
    fewer dollars, 64% and 69% less time. All 324 runs right (Claude Code alone, Fewer, and Fewer
    with its plugin, whose tokens are within 0.2% of Fewer's).
  - Of these, the long review of 20 files: 98.6% and 97.5% fewer tokens on Linux, 99.2% in both
    rounds on Windows, and 31.5 times fewer dollars in the lowest round: hence "up to 97% fewer
    tokens" and "up to 30 Claude Code sessions for the price of 1".
  - Where it saves least: a job done in one reply (find why the tests fail, count the errors in
    a log, add up a CSV, explain the last commit, read 13 files and answer 5 questions, the web
    search) is that one reply plus Fewer's fixed start, so it saves less. The two short coding
    jobs save the least of the nine: "fix a bug, then run its test" 70% and 62% fewer tokens on
    Linux, 39% and 51% on Windows, where it lost a reply to the benchmark's own permission list.
  - Other models, the 9 jobs on Linux, Fewer against Claude Code alone on the same model: Sonnet
    5.5, 3 runs a round, 88.5% and 88.1% fewer tokens, 93% and 83% fewer dollars, Fewer's answers
    54 of 54 right; Haiku 5.5, 3 runs a round, 95.7% and 95.1% fewer tokens, 96% fewer dollars,
    53 of 54 right (one answer named the five modules in short, which the check does not count);
    Fable 5.2, one clean round of 2 runs, 85.1% fewer tokens, 82% fewer dollars, all right (the
    second round hit the plan's Fable limit and counts for nothing).
  - Five other tools, each on its defaults, the 9 jobs on Linux, one run a round, beside Fewer's
    88.7% and 89.5% fewer tokens in the same runs: context-mode 47.6% and 46.9% fewer, its web
    page job not right in both rounds; headroom 41.3% more (its long review not right) and 16.2%
    fewer; rtk 1.7% more and 7.8% fewer; concise 0.1% more and 4.0% fewer; caveman 4.9% and
    111.4% more (one long review far out). With one run a round, the four near zero swing widely.
  - Helper jobs, Fewer with its plugin, one run a round: four helpers at once (M1) 79.0% and
    78.9% fewer tokens, 86% and 82% fewer dollars; one Explore agent reviewing 20 files (E1) 79.6%
    and 81.2% fewer tokens, 82% and 76% fewer dollars, Fewer's answers right and Claude Code
    alone's not (it named things not asked); one helper reading 40 files whole (A2) 66.7% and
    67.7% fewer tokens but only 19% and 20% fewer dollars, and slower (169 s and 158 s against
    98 s and 96 s); all other answers right.
  - A workflow of four agents (M2), the weakest helper row: 8.6% to 40.5% fewer tokens over four
    rounds (11.5% and 40.5% in two rounds of one run, 8.6% and 22.2% in two rounds of three runs
    a side), 26% and 65% fewer dollars in the one-run rounds, 43% and 50% in the three-run rounds.
    Fewer's answers right in 7 of 8: the one scored wrong ("6 of 7 facts") held all seven, the
    scorer's fault.
  - A person's way of working (W1: one chat of 12 messages, a command and a helper in the
    background, one question on the web), run the VS Code way (`--sdk`), one run a round: 42%
    fewer tokens in both rounds, 6% fewer dollars, every answer right. With `busy = fresh` and
    `busy_at = 80000` (above): 63.5% and 64.1% fewer tokens, 4.9% and 3.4% fewer dollars, every
    answer right.
  - The two web jobs the VS Code way, 3 runs a round: before Fewer's start said that `fewer web`
    cannot run there, the web search used 0.6% and 0.5% more tokens and the web page 6.7% more and
    19.9% fewer; since, the search 19.0% fewer in both rounds (53% and 23% fewer dollars) and the
    page 13.5% and 13.7% fewer (37% and 22% fewer dollars), 24 of 24 right. In the terminal
    `fewer web` runs (the 9 jobs above).
  - Pure coding, SlopCodeBench's `circuit_eval` at 5 checkpoints, one run a side: 35.8% fewer
    tokens, 2.7% more dollars, every test passing both ways (1,227 of 1,227). The row swings from
    run to run (an earlier run, of 1.2.x: 62.5% fewer tokens); output tokens and cache writes are
    most of its dollars, and Fewer does not change them. Those runs had Fewer without its
    plugin. With the plugin, as an install has it now, the first three checkpoints ran once on
    2026-12-10 with an API key: 74.7% fewer tokens and 25.4% less in dollars, every test passed
    on both sides (205 of 205); the first request's cache mark was set at checkpoints 2 and 3,
    and no request was refused.
  - Not measured: the switches that are off unless set (`remember`, `short_report`, `learn`,
    `pick`, `review_jobs`, `helper_model`, `main_memory`, `busy = compact`) and
    `fewer threads off`.
- Fixed: the parts of files Fewer gives a helper that only reads now follow your Read rules. In
  1.2.20 a file that a Read rule of yours denies, or asks about, could reach such a helper's job
  as parts. Now that file is left out and named with its rule.
- Fixed: elephant memory did nothing on real requests in 1.2.20. It checked that a request read
  back the same character for character, and Claude Code writes some characters as escapes, so
  every real request went as it came. Now it checks that the request means the same. It can work
  only where a helper's request carries its whole chat: with Claude Code's message threads on,
  the API refuses it, hence `fewer threads off`.
- Fixed: a helper whose files' parts do not all fit gets the parts that fit and, for each other
  file, the command that shows its parts. In 1.2.20 it got none and read every file itself.
- Fixed, in Fewer's plugin: a workflow's agents no longer start without Fewer's recipe and the
  parts of their files when one look for Fewer's program, or one call of it, fails. The look is
  made again (3 times at most), a failed call once.
- Fixed, in Fewer's plugin: fresh helpers leave a workflow's agents alone (a stopped one's note
  was taken as the workflow's answer). Elephant memory's log says when message threads keep it
  out.
- Fixed: the main chat is told of a helper's handoff also when Claude Code's own note of the
  tools used comes first in the helper's result (most results in the saved records begin so, and
  the note was not given).
- Fixed, in Fewer's plugin: when one of several helpers started together comes back with no
  text, the others' reports that Fewer held for one message are still delivered, once. Before,
  that helper's place stayed open and the held reports could stay held. The one message names it
  with "(this report came with no text)" and counts every helper that was started.
- Fixed: a helper's or a workflow agent's own compaction no longer gets the main chat's
  carry-over and start card from Fewer's start hook, nor its short-summary instructions (Claude
  Code's own summary keeps the agent's job).
- Fixed: `fewer web` reads a page itself beside Fewer's own plugin. Until now, with the plugin
  installed, every `fewer web` went through a helper session with Claude Code's own WebFetch.
- Checked, nothing to fix: on a real Claude Code's requests against a made-up API, the tools and
  the system prompt are the same bytes in every chat with Fewer and name no folder; what is a
  chat's own comes after them (`checks/start_check.py`).
- Four small things found in the JetBrains-style test's records (below), each with its switch in
  Fewer's config. When `fewer look` cannot answer, as in a session whose only login is
  CLAUDE_CODE_OAUTH_TOKEN (Claude Code keeps it from the commands its Bash tool runs), its error
  ends by telling Claude to read the file with Claude Code's own Read tool (`look_hint = off`).
  `fewer read` and the read-ahead show several files that are not text, such as a folder's
  pictures, in one line with their count, kinds, size and names, in place of a line each
  (`fold_not_text = off`). `fewer table` says in one line which columns hold numbers written with
  a decimal comma (18,6) or in e-notation (1.2110e+02) and are shown as text, so it is plain that
  their sums and ranges are not worked out; never for 1,234 or a code such as 12e4
  (`number_forms = off`). And when the files a message names do not all fit in what Fewer reads
  ahead for the first reply, those that fit whole come whole, the smallest first, within the same
  limit, in place of their first lines (`ahead_fit_whole = off`); the benchmark's own 81 messages
  get byte for byte what they got.
- The read-ahead on data jobs, also from those records. A path written with braces, such as
  paper{1-3}.pdf, is read as the files it names (`ahead_braces = off`). Every file, table or
  commit a message names that the read-ahead leaves out, for room, time or a Read rule, now
  gets a line with its command, its size and why, and so does a named command its time did not
  reach (a command that finds no room gets none, as before); a named folder whose files are
  not all read (past 300, three levels down, or not held by git) gets one too
  (`ahead_folder_lines = off`). `fewer table` says in one
  line that a workbook, a PDF or a picture holds no table it can read, and how to read it,
  where it printed the file's raw bytes. New, on (`machine_line = off`): a job on spreadsheets,
  Office files, PDFs, pictures or captures gets one or two lines on what the machine has: which
  python3 is first on the hook's PATH, which of 14 packages are found in its package folders,
  which of 10 programs are on PATH, and whether `pip install` needs --break-system-packages
  there. Fewer runs nothing for it: it looks in folders, each under your Read rules (outside the
  project only where a rule or the session's mode lets it read), and where it is not sure it
  writes no line. A CSV or TSV alone brings those lines only when the message surely orders a
  change, never a question about the table (`machine_line = tables` gives them to every
  message that names one). Off unless set (`ahead_small_first = on`): small named tables whole before a
  big file's table takes the room; it can push out code and a test run, so it is no default.
- The benchmark (`bench/`). The report says tokens, dollars and time in every row, each beside
  Claude Code alone's, and first the Fewer it measured: each run's `setup.json` names its version,
  the commit and whether the tree was clean. Five other tools run as setups of their own, each on
  its defaults (`concise`, `rtk`, `caveman`, `headroom`, `context-mode`), and each result names
  its tool. The plugin setups install Fewer's plugin as a person does (no `--plugin-dir`). New
  tasks: W1 (above), W2 (a lead's way of working: one long chat whose background work never
  ends, woken by its notices; run only when named, `--tasks W2`), A3 (the same review asked
  again) and M1C (a job for helpers that names no number). One score for every setup: on A2, A3M,
  A3 and A3P1 a per-file list of notes is left out by its form, whatever its heading.
  `bench.py --sdk` (workflow input `sdk`) starts Claude Code as a program starts it, with
  stream-json on input and output, as the VS Code extension and the Agent SDK run it; such runs
  are named apart and never mixed with the others. `bench/results` holds runs of Fewer 1.3.0, and
  `python3 bench/pictures.py` writes the README's numbers and every benchmark picture from them
  (`--check` says what differs); a folder of `--sdk` runs, or one made with the project's
  CLAUDE.md loaded, is in none. The SCBench runner is one workflow, run by hand
  (`gh workflow run scbench`). The benchmark's and SlopCodeBench's workflows give the login
  only to the step that starts Claude Code and to the step that cuts it out of every result
  before the upload; each run's record names its login (never the login itself), and rounds
  of two logins are never drawn or counted together. The tests a run leaves behind are started
  without the login. With `-f login=key` the runs log in with an API key, for Fewer's own
  setups only (the five other tools are refused with a key): Claude Code gives an API key to
  every command, hook and MCP server it starts (a plan's token to none), and bench/README.md
  says what was measured; what Fewer's own commands then spend is counted. The pictures and
  the website are made from rounds of one login, whichever, and the page says so when the
  runs were logged in with an API key. The JetBrains-style runner's arms are `defer` and
  `defer-nolist`. And setups that measure 1.3's switches beside the defaults:
  `fewer-handoff100`, `fewer-nosplit`, `fewer-nothreads`, `fewer-deep`, `fewer-remember`,
  `fewer-report`, `fewer-learn`, `fewer-pick`, `fewer-compact`, `fewer-helpers-haiku`,
  `fewer-window`, `fewer-busy`, `fewer-busy-fresh`. The race (`bench/race/race.py`) replays two
  measured runs of one job side by side in a terminal: the README's moving picture
  (`assets/race.gif`). Under the job's name it says the job's own rule (the long review: each
  file read whole), and for that job each answer is shown from its first finding; an opening
  that warns of something is always shown. The race and the before-and-after picture show the
  same two measured runs of the long review, picked by one rule (the median run by tokens, then
  by dollars, over the same rounds); the GIF carries a small file naming the two runs it was
  recorded from (`assets/race.gif.json`), and the tests hold the GIF, the race and the picture
  to them.
- A second benchmark that is not ours: the JetBrains-style test (`bench/skb`, the workflow
  `skillsbench`, run by hand). In July 2026 JetBrains tested three token savers for Claude Code
  on SkillsBench's 87 public tasks in the Harbor harness; this runs the same test on Fewer:
  each task once in its own container, Claude Code headless on claude-sonnet-5, plain and with
  Fewer installed as shipped, compared task by task as they did (medians, a Wilcoxon signed-rank
  test, a sign test on the scores; "no difference shows" where the test cannot tell). Each
  task's own skills are given to both sides, and a trial counts only when Claude Code listed
  every one of them; the Fewer side must hold the same skill files, byte for byte. The steps
  are `oracle` (free), `ten`, `ten3` and `pass`; what it costs and what cannot be the same as
  JetBrains' own runs is in bench/README.md. Its report counts requests (each call of the model
  once), adds up the turns of a session that ended more than once, says how each side's first
  request started (read from the cache, or written), and prices every run a second time as a
  paid key pays (the five-minute cache price), under the dollars as billed. A warm-up before the
  trials is there and off unless asked: it warms Fewer's whole start but plain Claude Code's
  only in one working folder. A switch that is off unless set can be measured as an arm
  (`-f arms=defer`): one more side, Fewer with the arm's lines in its config, checked before
  Claude Code starts and compared with plain and with Fewer; an arm is refused when the plugin
  under test does not read its key, or when `fewer install` reads it first. With a paid key
  Fewer's own commands can start a Claude Code of their own (`fewer look`, `fewer web`, a
  helper or a workflow command): what they spend is counted in the Fewer trial's dollars,
  tokens and requests, and the report says how many such runs there were.
- New, off unless set and being measured (`defer_tools = on`, with Fewer's plugin): Claude
  Code's Agent tool goes by name only, behind Claude Code's own ToolSearch, as its other rarely
  used tools do, through Claude Code's own hook for it: Claude loads it when a job needs it, and
  the first request names it. It stays whole where your chats of the last 30 days called it,
  from the next chat once a chat calls it, and in a chat whose first message asks for helpers.
  Workflow always goes whole. Each chat decides as it starts, and a resumed chat keeps how it
  began. Nothing is removed, and no request is rewritten for it; where Claude Code's tool search
  is off, every tool goes whole. The list of agent types that Claude Code puts into a chat's
  first message then rides at the end of the Agent tool's description, where Claude reads it
  the moment it loads Agent: only in a new chat whose types are all Claude Code's own, in its
  own words, or Fewer's (`defer_list = off` keeps the list in the first message). Measured so
  far only where a program runs Claude Code, not in the terminal's own window.

## 1.2.20 (2026-12-04)

- Elephant memory for agents, on by default: an elephant remembers where the water is; it does
  not carry it. A helper or a workflow's agent re-reads its whole chat at every step, and most of
  that is old tool output. Once an agent's chat reads 60K tokens, Fewer's plugin asks Anthropic's
  API to leave its oldest tool outputs and the texts its tool calls wrote out of what Claude reads
  (the newest 3 kept, in batches so the cache holds). Every tool call stays in the chat, so the
  agent runs or reads again what it needs; Claude Code's own copy stays whole; the main chat is
  never changed. `fewer autoclear off` or `agent_memory = off` turns it off. (Corrected after the
  release: this entry first said a long helper job used about 60% fewer tokens with it; that job's
  helper never grew past 60K, so elephant memory was not used there. Its savings on long agents
  are being measured.)
- `fewer tokens` leads with what Fewer saved, as a part of what your tokens would have been
  without it, and how many agents you run for the price of one ("Fewer saved about 23% of your
  tokens in the last 7 days", "so you run 1.3 agents for the price of 1; your helpers and
  workflows alone: 1.4"); the line above the prompt says the same. The old per-message
  comparison is gone: a chat's length moved it more than Fewer did.
- Explore and Plan helpers, which never edit, read files with `fewer read` instead of whole-file
  Read, every file in one call. A helper whose job names files gets the parts of them the job
  asks about first (`fewer parts FILE... "JOB"`): on a workflow of 4 agents, 35% fewer tokens.
  A workflow's agents start with Fewer's helper recipe and their files read ahead, and the Skill
  tool's ~20K-character workflow guide is given as Fewer's one-page card.
- The new elephant logo, in the README, the plugin's icon and the Fewer map.
- A trim of a long chat's old outputs, off by default (`trim = on`): on our long workday it tied
  fresh chats, so fresh chats stay the default.

## 1.2.18 (2026-12-04)

- `fewer install` adds Fewer's plugin by default, with Claude Code's own commands (the plugin
  holds fresh chats and helpers together, and the line above the prompt): no second question.
  `--no-plugin` skips it; an earlier no stands; `fewer update` adds nothing to a setup made
  before, it says how to add it in a chat.

- Fresh helpers, off unless you turn them on (`fresh_helpers = on` in Fewer's config): once one
  step of a helper (subagent) reads 200K tokens, Fewer's plugin stops it (its next tool calls are
  refused, so it ends with a short note of what is done, what is left and what it found) and runs
  the same job in a fresh helper that goes on from the note. Up to 4 fresh helpers a job, one
  after another; the main chat waits as for any helper and gets one report, the last one's. Off
  by default because on our long helper benchmark it cost more, not less: today's helpers finish
  in a few big steps, and a fresh one redoes work.
- Helpers together: when Claude starts several helpers in the background at once, each report
  used to wake the main chat on its own, and each wake re-read the whole chat ("2 of 4 helpers
  done, waiting..."). Fewer's plugin now holds the reports until the last helper of that turn is
  done and hands them over in one message, each as its helper wrote it. A helper started alone,
  or in the foreground, reports as before. The same switch: `fewer autoclear off`.
- Fresh chats wait while a helper runs in the background (helpers run there by default since
  Claude Code 2.1.3xx), so a fresh chat never cuts off a helper's report.

## 1.2.17 (2026-12-04)

- Fresh chats by themselves: Fewer's plugin does the `/clear` for you. Once a chat re-reads 80K
  tokens a reply, your next message goes to a fresh chat, word for word, and Fewer carries over
  where you were. On a 45-message workday: 62% fewer tokens than Fewer without it, every answer
  right. Short replies such as "yes", slash commands, pictures, `@files`, messages sent while
  Claude works and chats with work in the background stay where they are. On by default;
  `fewer autoclear off` turns it off, `fewer autoclear` says which it is. Install's question
  about the plugin says so.

## 1.2.16 (2026-12-04)

- The smaller start also lists by name only the skills Claude Code shows in every chat that sit
  in no folder (its own bundled ones: 14 in 2.1.332, about 7,000 characters of every step), as
  it does for your own skills; each still works and `/name` still types. Fewer reads them from
  your newest chat; `fewer off` takes them back.
- Claude sends the command that checks a change in the same message as the change, a step less
  each time.
- The smaller start leaves out more of the tools your chats never used: also Monitor,
  SendMessage, the Cron tools, TaskStop and a few account tools, and, once you have 10 chats,
  the worktree tools and NotebookEdit (with Workflow). In a usual chat Claude Code holds back
  most of these anyway, so they cost little there; where it loads every tool in full (its tool
  search off: some providers, proxies, and harnesses such as SlopCodeBench's), they were about
  20,000 characters of every step. Install and `fewer on` say how many were left out; `fewer
  tools` lists them.
- Fixed: the smaller start left nothing out on a computer with chats, because Claude Code writes
  its whole tool list into every chat and Fewer took that for use. Only a real call counts now.
- Claude makes many changes to one file in one message, or writes the file whole when most of
  it changes, instead of one change a step.
- Read-ahead gives a file your message names whole up to about 35,000 characters (was about
  17,000), with two more of its hooks: past the old size Claude got an outline, then read the
  whole file again itself, a step more and both copies in every later step.
- A new chat's start card ends with the folder at a glance (its files and their sizes, and
  Python's version where it helps), so Claude's first step is the work, not an `ls`.
- New: fewer steps for helpers. Every step of a helper re-reads its whole chat, so a long job
  costs by its steps. Just before the main chat starts a helper, Fewer adds a short recipe to its
  job: the same facts from many files with one python3 program, not one file a step; failing
  tests run once, fixed together, run once more (the job's own words come first). When the job
  names a test run your rules let run, or a few small files, the helper gets them read ahead too.
  Only the helper pays for these lines, never the main chat; your permission rules decide as
  before. In our long-helper benchmark the runs that worked this way took 314-384K tokens, the
  ones that read one file a step 1.3-2.1M, every answer right both ways.
- New: a smaller start, on by default. Every step re-reads each tool's description, so Fewer
  leaves out of Claude's start the Claude Code tools your chats of the last 30 days never used:
  ScheduleWakeup (`/loop`), ReportFindings (`/code-review`'s list of findings), ListAgents
  (messages to other sessions), and Workflow once you have 10 chats. Without the first three a
  chat's start is 7,115 tokens instead of 9,633; without all four, 5,587 (Claude Code 2.1.332).
  Fewer decides when it is turned on and says which; `fewer tools` shows them, `fewer tools all`
  brings every tool back, `fewer tools lean` leaves the unused ones out again. Only Fewer's own
  agent file changes: your Claude Code settings stay as you set them.
- Fixed: `fewer table` writes numbers from 10,000 up in groups of three digits (36,116,815), with
  a semicolon between such values, and gives the sums of a column named in cents (`amount_cents`,
  `priceCents`, as Rails apps name money) in whole units too: 36,116,815 (361,168.15). This came
  from our own benchmark: Claude turned a total in cents into dollars by hand wrong in 5 of 115
  runs of its CSV task (36116815 as $360,168.15).
## 1.2.15 (2026-12-03)

- New: helpers of Claude Code's own kinds (Explore, general-purpose, Plan, a plugin's agents) get
  Fewer's few tool lines when they start (a SubagentStart hook, under 600 characters); Fewer's own
  helpers already carry them. One Explore helper reviewing 20 files: 2.49M tokens without Fewer,
  89K with it (96% fewer), 8 of 9 answers right against 5 of 9 without these lines.
- New: a helper's handoff. Claude Code never shortens a helper's chat while it works, and every
  step re-reads all of it. Past about 100,000 tokens, Fewer asks the helper once to finish its
  step and end with a handoff note (what is done, with every file changed; what is left; the
  facts found; the next step), and Fewer's rules tell the main chat to start a new helper from it.
  Only helpers the main chat starts, never a workflow's agents. One long helper (about 60 steps):
  2.18M tokens before, 577K now (Claude Code alone: 1.73M), every answer right.
- New: Homebrew (macOS, Linux): `brew install hazemdawahi/fewer/fewer`, then `fewer install`.
  Claude Code is given Homebrew's link (`<prefix>/bin/fewer`), never a Cellar folder, so a brew
  upgrade breaks no hook. `fewer update` runs `brew update` (not with HOMEBREW_NO_AUTO_UPDATE set)
  and `brew upgrade fewer`, then brings Claude Code's side up to it; `fewer uninstall` takes Fewer
  out of Claude Code and ends with `brew uninstall fewer`. With Homebrew's fewer and another on
  your PATH, `fewer install` says which one Claude Code uses. The formula and the script that
  fills it are in `packaging/homebrew/`.
- New: the Fewer map shows what your helpers and workflows' agents cost as they ran, at API list
  prices, and about what the same tokens would cost on Fable 5.2, Opus 5.5, Sonnet 5.5 or Haiku
  5.5, with the line that picks that model for them (`CLAUDE_CODE_SUBAGENT_MODEL`; Fewer never
  sets it, and answers may differ). It reads each agent's own replies, never your chats, and is
  kept apart from the tokens saved; `fewer analyze --json` has it under `models`. With Fewer on,
  the benchmark's agents used about the same tokens on every model.
- Fixed: Fewer's reading commands and `fewer run` now also refuse what Claude Code refuses under
  rules 1.2.14 missed: settings files saved as UTF-16 (as Windows PowerShell 5.1 saves them) or
  nested more than 1,000 levels deep; a Read rule naming a path through a macOS firmlink
  (`/System/Volumes/Data/...`); a Bash rule read and matched as Claude Code reads it (escaped
  parentheses and stars, runs of blanks, `/**/`, quotes, file patterns, braces and variables); a
  path given with blanks at its ends; and in WSL, the Windows host's Claude Code policy when
  `wslInheritsWindowsSettings` is on. A Bash rule written with quotes, escapes or odd blanks
  refuses every way of writing the same words. `fewer test` starts nothing when it cannot see a
  session's rules, and Fewer's notes on sessions are removed after a week.
- Benchmark: a long helper (A1), one Explore helper (E1) and `fewer-nosub`; each helper's steps,
  most one step read, and whether it was asked for a handoff and gave one; an answer's (a), (b),
  (c) split where they begin, not at a sentence naming them.

## 1.2.14 (2026-12-03)

- Fixed: Fewer's reading commands (`fewer read`, `table`, `look`, `changes`, `test`, read-ahead)
  and `fewer run` now refuse every file and command Claude Code's own permission rules refuse.
  Before, Fewer matched your Read deny and ask rules more narrowly than Claude Code does, so it
  could show a file Claude Code's Read would refuse: a rule in another letter case (`*.pem` and
  `Prod.PEM`), `./secrets/**` in a subfolder, a `[a-z]` class or a `\` escape, a rule in managed
  settings or on Claude Code's own command line (`--settings`, `--disallowedTools`, `--tools`), a
  path through a link and `..`, or a command given by path (`/bin/cat` under `Bash(cat:*)`). Fewer
  now matches them with Claude Code's own rules, and still refuses everything it refused before.
  Inside Claude Code's sandbox, where Fewer cannot see Claude Code's command line, the start of a
  chat keeps that chat's rules in Fewer's store; without them Fewer reads nothing and points to
  Claude Code's Read. Reading a file takes about 1 ms longer.
- Fixed: if you answered no to the install's question, `fewer on` now sets Fewer up completely, as
  a yes does (its MCP server, your chats saved, the slash commands); before, it only turned Fewer
  on. The no still changes nothing in Claude Code and names `fewer install` for later. It notes
  where the one-line install put Fewer, so `fewer update` leaves Claude Code as it is and
  `fewer uninstall` asks before it removes the programs and the PATH line.
- Fixed: a workflow's agents spent more tokens with Fewer than without it. Each agent read its
  long files with one `fewer read`, which stopped when they did not fit, and each "read on" was a
  step of its own that read the agent's whole chat again (a workflow of 4 agents reviewing 20
  files: 31% more tokens than without Fewer). Now `fewer read` shows the first files that fit
  whole and lists the rest as commands to send together in one message: 16% fewer tokens than
  without Fewer on the same job. A file a Read deny rule blocks is still refused, never listed.
- Benchmark: `--claude-md` gives the made-up project a CLAUDE.md, and the `fewer-rules` setup
  measures Fewer's agents loading it too (`subagents_claude_md = on`); the helpers' table shows
  each run's time, CPU seconds and most memory.

## 1.2.13 (2026-12-02)

- New: `fewer analyze`, and `/fewer-analyze` in a chat: the Fewer map of your last 30 days. It
  counts, on this computer, where your Claude Code tokens went (running tests, changing files,
  reading files, answering in words, finding things, other commands, helpers and workflows, the
  web), what Fewer saved in each (about, estimated from your chats, for what keeps no record:
  read-ahead, whole files, short web answers, lean helpers and the carry-over after /clear), and
  what could save more: the reminder to /clear a long chat,
  or a smaller start. It prints a short summary, writes the map as one page in Fewer's store and
  opens it in your browser (`--no-open`: not; `--json`: its numbers only), and in a terminal asks
  before turning on what could save more. The map also shows who did the work: your chats,
  workflows' agents, Explore, review and other Claude Code helpers, Fewer's own helpers and your
  own agents (counted, never named), with what Fewer saved in each and the most that worked at
  once. Only numbers go into the page: nothing of your chats, and nothing is sent anywhere.
  `fewer install` (and an update) now ends with one line for the map: its page once you have 10
  chats, else how many so far. It never opens a browser or asks anything.
- `fewer install` now offers Fewer's Claude Code plugin with one more question, after its own: a
  yes adds it with Claude Code's own plugin commands, and new chats show what Fewer saved in one
  line above the prompt. Updates and `fewer on` do not ask again (an install after
  `fewer uninstall` does), and it never asks when you have the plugin already. With `--yes` it
  adds nothing and says how to add it in a chat. If it cannot add it (no network, an older
  Claude Code), it says why, with the two chat commands, and the install still succeeds.
- `fewer uninstall` takes back only what Fewer added of the plugin (the plugin, its marketplace or
  both), never a plugin you added yourself. `fewer off` leaves the plugin: it shows no line while
  Fewer is off.
- Subagents, workflows and helpers can now start with your CLAUDE.md files, for rules every step
  must follow: `fewer subagents claude-md on`, or `/fewer-subagents-claude-md-on` in a chat (`off`
  or `-off` turns it off; alone, it says which it is). Off by default, as each agent then reads
  the files at every step (more tokens). Either way, Fewer's rules now tell Claude to put the
  CLAUDE.md rules each agent must keep into the job it gives it. New chats have the change, open
  chats within seconds (one left idle for a minute or more may keep the old setting: start a new
  chat there). Written by hand (`subagents_claude_md = on`
  in `~/.fewer/config`), `fewer on` applies it, and says when a line looks meant for it but does
  not turn it on. Thanks to @AlaaKhaledAhmed for the idea (#1).
- `fewer uninstall` and `fewer off` now tell you to start new chats: a chat begun with Fewer
  keeps Fewer's rules when you reopen it (Claude Code keeps the setup a chat began with), so
  after an uninstall Claude may still try Fewer's commands there. `/fewer-off` says so too.
- When Fewer's program is installed but not set up, `/fewer-install` now says what the setup
  needs: Claude Code's `claude` on your PATH, or Claude Code's extension for VS Code, Cursor,
  Windsurf or VSCodium (Fewer finds its `claude` there since 1.2.10); with neither, install
  Claude Code first. It no longer says the VS Code extension will not do.
- If you had your own agent and both of Fewer's env settings before installing, Fewer recorded
  nothing of its own, so an update that changed its hooks restarted the token card's count and
  spoke as a first install. Fewer's own hooks in your settings now count as Fewer being on: the
  count keeps its start, and the update says it is an update. Any update that only adds Fewer's
  new hooks, or points them at a Fewer that moved, now says it as an update too.
- On Windows, when read-ahead stops a test that ran out of time, it now stops everything the
  test started too (a Windows job object), so a test that hangs no longer holds read-ahead up
  until the hook's 120 seconds.
- The checks: checks/sessions_check.py hides sqlite3 the same way on Linux as on a Mac, and
  checks/safe_default_check.py runs on Linux too.
- Fewer's helpers now run on your chat's model. `fewer helper`, `fewer workflow`, `fewer look`
  and `fewer web` used the model in your settings.json, or none, so after `/model`, `--model` or
  `ANTHROPIC_MODEL` a helper could run on another model than your chat. Fewer now reads the
  chat's model from the chat's own transcript: the reply whose command started the helper.
  `CLAUDE_CODE_SUBAGENT_MODEL`, when you set it to a model, comes first for helpers, `look` and
  `web`, as it does for Claude Code's own helpers. When the chat's model cannot be known (its
  transcript is not kept), helpers and workflows run as before, and `look` and `web` use your
  settings.json's model, or `ANTHROPIC_MODEL` when it is set.
- The token card says when your chats' model changed: when they ran mostly on one model before
  Fewer and on another since (Opus before, Sonnet since), it names each side's model and its share
  of the chats' own replies' tokens (helpers, which run on models of their own, are left out), so
  that the model's part of the difference is not read as Fewer's. The first `fewer tokens` after
  the update counts your chats again, once.
- The token card counts each `fewer helper` and `fewer workflow` run with the message it ran in,
  also when Claude Code saved the run as a session of its own (Claude Code 2.1.333 saves the
  `claude -p` they start). Such a run was counted as a chat of its own, and its job as a message
  you sent, which added chats and messages to Fewer's side of the card.
- The benchmark takes a Claude Code version: `bench.py run WORK --claude-code 2.1.340` stops
  before any run when the `claude` on your PATH is another version, and each version's runs stay
  in a folder of their own (a folder holding another version's runs is refused, as before, and
  `bench.py report` no longer adds up folders of different versions, nor a folder from before
  1.1.0, whose version it cannot tell, with another). The GitHub workflow has a `claude_code`
  input (2.1.332 by default) and names its results for it, and passes every input to its script
  as an environment variable.
- Read-ahead keeps your words between two of Claude Code's notices in one message, so a file you
  name there is read ahead. This covers the notices whose text Claude Code escapes: a background
  task's report, and a message from another session, a teammate, an agent or a channel. Other
  notices and Claude Code's reminders still end at their last closing tag, and nothing a notice
  names is read or run.
- Read-ahead now knows the notices that cloud and remote sessions get as plain text, by Claude
  Code's own wording: a background event's, a scheduled task's fired prompt, a message from
  another session or the coordinator, activity in a followed conversation. It reads nothing
  they name (a message from another session used to have its CLAUDE.md read).
- Read-ahead now ends a Claude Code reminder that has an id (`<system-reminder id="...">`, which
  Claude Code closes with `</system-reminder id="...">`) at its own closing tag. Such a reminder
  was never closed before, so its text was read ahead as your words.
- Read-ahead knows more of Claude Code's notices and reads nothing they name: a scheduled task's
  wake for a comment on a Claude Doc (`<webhook-payload>`), a message framed as coming from a
  source that is not you or as a voice call's record ("[MESSAGE FROM NON-USER SOURCE - NOT USER
  INPUT]", "[TALK FROM A VOICE CALL - NOT USER INPUT]"), and ultraplan's notices in plain words
  (a plan waiting for approval no longer starts a web read of its link). Your own messages that
  mention these words are read as before.
- The checks: checks/sessions_check.py runs its MCP check again. It looked for `fewer mcp` in
  `fewer --help`, which no longer lists it, and so always skipped it; it now looks in
  `fewer --help all`. A new GitHub workflow, linux-checks (run by hand), builds Fewer on Linux
  and runs checks/sessions_check.py, checks/safe_default_check.py and checks/hooks_check.py there.
- Files Claude changes through the shell now count as edits: a python3 script (`python3 -c` or
  one in a heredoc), `sed -i`, `perl -pi`, `tee`, and `cat`, `echo` or `printf` into a file.
  History's start card, `history session` and `history file`, the saved sessions' list of edited
  files, and the card carried over after a compaction or `/clear` list them beside the files
  Edit and Write changed, each file once. A file counts only when the command names it as it is
  and the command did not fail, so a script that only reads names nothing; a file the command
  builds from a variable or a loop is left out.
- The checks: a new GitHub workflow, plugin-windows (run by hand), tests the plugin's
  `/fewer-install` on a real Windows machine (checks/plugin_windows_check.py): Claude Code
  2.1.332 from its official installer, the plugin added from the checkout, a made-up user and
  API, and the question answered No (nothing changes) and Yes (the one-line install runs, its
  github.com being the checkout's own install.ps1 and a Fewer built there, and Fewer is
  installed and on, as the plugin's line then says).

## 1.2.12 (2026-12-01)

- The plugin's line above the prompt now tells you when a chat is long, with the same count as
  Fewer's hint: from 100,000 tokens a reply it shows the chat's size (`Fewer: this chat re-reads
  120K tokens a reply`), and from 150,000 what to do (`Fewer: 180K a reply; /clear when you start
  your next task`). A helper's replies do not count; after `/clear` it says what Fewer saved
  again, and with Fewer off there is still no line.

## 1.2.11 (2026-12-01)

- Long chats cost about half. When your message names a file too long for one hook's text
  (Claude Code moves a hook's text past 10,000 characters to a file), two more read-ahead hooks
  give it whole, so Claude answers in one step instead of reading the rest itself, a step that
  re-read your whole chat. On a long workday in one chat (9 tasks, 45 messages, run twice on
  GitHub's clean Linux machine, every answer right): 53% fewer tokens than Claude Code alone, and
  84% fewer when you type `/clear` at each new task.
- `fewer update` adds the two read-ahead hooks; `fewer off` and `fewer uninstall` take them out
  with the others.
- The benchmark has that workday (`--tasks L3 --setups claude,fewer,fewer-clear`): its messages
  are typed into one running Claude Code as a person types them, and `fewer-clear` types a real
  `/clear` before each new task. See bench/README.md.

## 1.2.10 (2026-12-01)

- Fewer now installs and works when you have only Claude Code's extension for VS Code, Cursor,
  Windsurf or VSCodium, which keeps its own `claude` off your PATH: with no `claude` on PATH,
  `fewer install` (and so the one-line install and `/fewer-install`) uses the one that comes with
  the extension, the newest there, and says which one. Fewer's helpers, workflows, `fewer look`
  and `fewer web` use the same one. A `claude` on PATH, or FEWER_CLAUDE_BIN, still comes first.
- On Windows, a command Fewer shows you to copy now runs in PowerShell even when its program's
  path has a space in it (`& "C:\Users\Jane Doe\...\claude.exe" ...`).

## 1.2.9 (2026-12-01)

- A small Claude Code plugin, from this repo as its own marketplace (`/plugin marketplace add
  hazemdawahi/fewer`, then `/plugin install fewer@fewer`): one line above the prompt says what
  Fewer saved, in the terminal, VS Code and the Desktop app, and `/fewer-install` runs Fewer's
  one-line install after showing it and asking you. `fewer tokens` writes that line from its own
  numbers (line.json in Fewer's folder). With the plugin installed, Fewer's start hook counts it
  again in the background, at most every 10 minutes; without it, the start hook does nothing
  new. `fewer off` takes the line away. The plugin changes no setting itself and sends nothing
  anywhere; checks/plugin_check.py tries it with a real Claude Code.

## 1.2.8 (2026-12-01)

- When you switch tasks, type `/clear`: Fewer carries over where you were. The new chat starts
  with your last messages, the end of Claude's last reply, the files changed and the last
  commands from the chat you just cleared, so you just go on. It costs like a fresh chat, and
  Fewer keeps the old chat whole, so Claude looks up anything else in it. Only the chat you
  cleared is carried over, never another one running in the same folder (a new SessionEnd hook
  says which chat ended).
- After a compaction, the start card carries over the same from the chat before it, and the
  compaction is asked to keep less, since Fewer has the rest.
- Once a chat re-reads 150,000 tokens or more on every reply, Fewer tells you: type `/clear`
  when you start your next task. It says it again only if the chat doubles (300,000, then
  600,000): three times a chat at most.
- `fewer update` adds the SessionEnd hook; `fewer off` and `fewer uninstall` take it out with
  the others.
- The benchmark has long chats too (`--tasks L1,L2`, and `--setups fewer-short` for a smaller
  compaction window): see bench/README.md.

## 1.2.7 (2026-11-30)

- `fewer tokens` counts per message you send, as the benchmark counts per task: every reply,
  helper and Fewer run Claude used to answer it, compared with your messages from before Fewer
  at the same point in a chat. It also says how many replies Claude takes to answer a message,
  before Fewer and with it. Before, it counted per reply, which missed Claude answering in
  fewer replies.
- It counts each chat from Claude Code's own chat files (token counts only), so every message
  has its true place in its chat, even in a chat Fewer saved only part of or was told to forget.
  Before, such a chat's later replies were counted as if they were its first, which made the
  card's number too low. A chat Claude Code deletes keeps its counts; a chat only Fewer's memory
  still holds is counted from there.
- Background-task notices, Claude Code's reminders, tool results and command output are not
  counted as messages you send. The first `fewer tokens` after the update counts your chats
  again once.

- Install now says what an older chat gets when you reopen it: Fewer's shorter outputs and
  read-ahead. Claude Code keeps the setup a chat began with, so Fewer's rules come with new
  chats. (Giving an old chat the rules when it is reopened was tried and measured: about 1,200
  more tokens a task and no step saved, so Fewer does not.)
- checks/oldchat_check.py: a real Claude Code against a made-up API checks what old and new
  chats get when reopened, from a terminal and the way VS Code reopens them.
- The benchmark can measure an old chat reopened with Fewer (`--setups claude,fewer-old`), and
  both setups now have the same tools: on Mac and Linux the "Claude Code alone" side had Glob
  and Grep, which Claude Code leaves out by default. The main page's 86% holds on the Windows
  runs alone, which this did not touch.

## 1.2.6 (2026-11-30)

- `fewer tokens` counts your chats from before Fewer straight from Claude Code's own chat
  files, once (token counts only, never their text), and keeps those counts. Before, it
  counted only the chats Fewer had saved, so after `fewer memory forget`, or an uninstall that
  deleted what Fewer saved followed by a new install, the card had almost nothing from before
  Fewer to compare with. A chat you told Fewer to forget stays forgotten: its text is not saved
  again. Counting 0.6 GB of chats takes under a second; after that the card reads the kept
  counts. `fewer memory clear` deletes them too, and the next card counts them again.

## 1.2.5 (2026-11-30)

- `fewer tokens` compares fairly. Every reply re-reads the chat so far, so a long chat costs
  more per reply with or without Fewer. The card now compares replies at the same point in a
  chat, and gives a percent only when it has at least 10 chats from before Fewer and 10 with
  it. Until then it says so, shows the chats and replies since, and gives the benchmark's
  result (the same tasks with and without Fewer). Before, a few long chats on one side could
  make the card say Fewer used more tokens, or far fewer, than it really did. The table under
  the card is the same.
- The card names a long chat that re-reads 200,000 tokens or more every reply: a new chat for
  each new task saves the most.
- The first `fewer tokens` after the update counts your saved chats again once.

## 1.2.4 (2026-11-30)

- Read-ahead now has up to 120 seconds, enough for all of its own time limits. Before, Claude
  Code stopped it at 30 seconds and threw away everything it had read for that message.
  `fewer update` (or `fewer on`) gives an existing install the new time; a timeout you set on
  Fewer's hook yourself is kept, also through `fewer off` and `fewer on`.
- Fewer makes a new copy of settings.json only when none of its copies already holds the same
  file, so `fewer off` and `fewer on` no longer pile up copies; it shows the copy it already
  has instead. No copy is ever deleted.

## 1.2.3 (2026-11-28)

- Read-ahead gives Claude the lines of a run's output that hold your question's rarer words,
  along with its short view, so a question about a line in the middle of a long output is often
  answered in the first reply. In a test where the answer sat on line 300 of a 607-line passing
  test run, with a wrong but likely answer near the end, Claude answered right in one reply in
  6 of 6 runs, instead of looking again.
- `fewer tool lines r12:1-600 | grep text` on Mac and Linux: the lines go to `grep` up to
  20,000 tokens instead of 3,000, and what is left out is said on stderr too, so a search through
  a saved output no longer misses a line past the first few hundred. Read on its own, the cap is
  the same as before.
- `fewer tool lines r12` without line numbers reads the whole saved output, from its first line.
- `fewer test` runs your project's tests the way the project runs them (pytest or unittest,
  cargo, npm, pnpm, yarn or bun, go, make, and more), takes test names as that runner does, and
  shows each failure in full with the lines of code it points at. Claude now runs tests with it:
  one plain command that works the same in Bash and PowerShell, so on Windows a test run no
  longer fails on Bash's ` 2>&1 || true` ending. Your permission rules hold: a test command they
  deny or ask about is not run by `fewer test`. Read-ahead runs a failing test this way, and the
  whole suite when your message asks to run the tests, under the same rules as before.

## 1.2.2 (2026-11-28)

- When Fewer takes its old `autoCompactWindow` line out (`fewer update`, `fewer on`, `fewer off`
  or `fewer uninstall`), its restart line now says what is enough: Reload Window in VSCode, or
  starting `claude` again in a terminal; quitting VSCode is not needed.
- Read-ahead acts only on your own words: it no longer reads or runs what Claude Code's own
  notices name, such as a background job's report or a message from another session.
- `fewer tokens` is quick after its first run: it keeps each chat's counts and reads again only
  the chats that changed. The numbers are the same as before.

## 1.2.1 (2026-11-27)

- Fewer no longer sets `autoCompactWindow`, so long chats compact where normal Claude Code does.
  1.0.0 to 1.2.0 set it to 100000, and Claude Code compacted long chats far too early (near
  67,000 tokens, even on the 1M-token model).
- An update takes Fewer's old line back out, and so do `fewer on`, `fewer off` and
  `fewer uninstall`; each says so in one line when it does. A value you set yourself is kept.
- Already on Fewer: run `fewer update`, then restart Claude Code once: in VSCode, run
  Developer: Reload Window (Cmd/Ctrl+Shift+P); in a terminal, exit `claude` and start it again
  (`/clear` is not enough).

## 1.2.0 (2026-11-27)

- Claude Code runs as normal: Fewer no longer turns any of its features off. Workflows,
  subagents, skills, plan mode, Claude's questions, the to-do list, Artifacts and the AI-written
  chat titles are as you have them, on or off. Fewer still uses its own cheaper ways first (the
  web, pictures, skills) and makes the agents it starts in workflows and subagents lean.
- An update from an earlier version gives back what that version turned off (only where it is
  still at Fewer's own value).
- Read-ahead: before Claude's first reply, Fewer reads what your message names and hands Claude
  its short, exact view, so Claude can often answer in that first reply. It reads files and
  folders, a CSV or a log, the last commit, a web page or a web search, and a failing Python
  test with the code it imports. It also runs a test, build or lint command your message asks
  for, but only when your own permission rules already let it run without asking, and never in
  plan mode. Your Read rules and the project's bounds hold. To turn it off, put `ahead = off`
  in Fewer's config.
- `fewer read` of many files shows each file's own lines: its imports, constants and small
  functions. A block that repeats with only its numbers changed is shown once and named where it
  is. Before, Claude saw only the function names and had to search again.
- `fewer web` works in `claude -p` runs too; before, it turned them away as Agent SDK programs.
- `fewer update` on Windows works when run from PowerShell 7; before, the PowerShell it started
  could not check the download, and the update did not happen.
- Fewer's rules are shorter, and still say the same.
- `fewer on` and `fewer off` say one line (`--dry-run` lists what they would change).

## 1.1.0 (2026-11-26)

- Works on Windows too. In PowerShell:
  `irm https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1 | iex`. In Git
  Bash, the `install.sh` line hands over to it. `fewer update` and `fewer uninstall` work there
  the Windows way (your user PATH, a `fewer.exe` that is running).
- On Windows, Claude Code's hooks, Fewer's MCP server, `fewer run` (npm's `.cmd` tools too) and
  saved chats work as on macOS and Linux. Not on Windows yet: `fewer-pack --rm` on a folder (it
  keeps the folder).
- Fewer's helpers keep a `claude setup-token` login (CLAUDE_CODE_OAUTH_TOKEN), as on a CI machine.
- The benchmark (`bench/`) is the same for everyone: Claude Opus 5.5, the Claude Code version
  shown, and with a login token none of your own Claude Code loaded.

## 1.0.0 (2026-11-26)

The first release.

- Claude Code uses 87% fewer tokens, with the same answers as without fewer. Measured with a
  fresh Claude Code 2.1.332 and Claude Opus 5.5 on 9 tasks, 3 runs each: every answer was right,
  with fewer and without it.
- Claude reads short versions of long output (a test run's failures, a build's errors, a table's
  totals); the full text stays on your computer, where Claude can open it.
- Everything else works as usual: rewind, your permission rules and your add-ons. fewer's reading
  commands run without asking, as Claude Code's Read tool does: they keep your Read rules and
  stay inside the project.
- `fewer install`, `fewer update` and `fewer uninstall`; `fewer on` and `fewer off`; `fewer
  tokens` (the tokens saved) and `fewer memory` (what is saved, its size, and a menu to delete
  what you want). In a chat: `/fewer-tokens`, `/fewer-memory`, `/fewer-on`, `/fewer-off`.
- Works on macOS and Linux.
