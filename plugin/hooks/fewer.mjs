// Fewer's Claude Code plugin: one line above the prompt (the band, drawn in the terminal, the
// VS Code panel and the Desktop app), the /fewer-install command, and, unless Fewer's config turns
// it off, fresh chats by themselves (below). Nothing else: no hooks of Claude Code's settings, no
// agents, no program of its own, no change to any setting.
//
// The line is the text Fewer itself wrote: line.json in Fewer's store ($FEWER_HOME, else .fewer
// in the home folder, USERPROFILE first on Windows, as Fewer finds it). `fewer tokens` writes it,
// and, with this plugin installed, Fewer's start hook counts it again in the background at most
// every 10 minutes (an empty file first, while it counts). The mod
// runs no program for it and shows no error: a missing or unreadable file, or an empty text
// (Fewer off), draws nothing. Only with no store at all (Fewer not installed) does it say so,
// and not on a hosted server, where /fewer-install does not run.
//
// Over a text Fewer wrote, a long chat shows its size instead: from 100K tokens a reply, and
// from 150K with "/clear when you start your next task" (the size Fewer's hint is first given
// at, NUDGE in search/src/handoff.rs). The size is the hint's measure: what the chat's last
// reply read, its input, cache read and cache creation tokens together, as Claude Code itself
// counts it: $.session.usage() when a chat starts (a resumed chat has its size), the
// session.measure event after each reply of the main conversation (a subagent's turn raises
// none and leaves the figure as it is). /clear takes it away at once (session.end), and the
// 30-second look sees a compaction take it away; the next reply's measure brings it back.
//
// Fewer's own /clear (1.2.17; on by default, `autoclear = off` in Fewer's config turns it off): once
// the chat re-reads AUTO_AT tokens a reply, the person's next message starts a fresh chat. The
// message is held back (prompt.submit's drop: Claude Code shows the reason), then a watcher run
// by a timer that turn.complete started (Claude Code refuses /clear from prompt.submit, and from a
// timer that hook starts) runs /clear, so Fewer's handoff carries over where the person was, and
// sends the message again, as the person's own words, into the fresh chat. Left in the chat: a
// reply of fewer than AUTO_WORDS words ("yes", "go on": an answer to the last reply), a slash, !
// or # line, a message with a picture or an @file (a mod's message carries neither), one typed
// while Claude works, and, while work the chat started in the background still runs (a command, a
// monitor, a workflow or a helper; a /clear does not stop it, as probed on 2.1.332), a message
// whose fresh chat could not be told of each piece of it or could not carry it (a helper, a
// monitor), and with `busy = off` every message (its results would come into a chat that knows
// nothing of it: the small chat while work runs, below). Once the last of it has ended and its
// result is in the chat, the next message goes to a fresh chat as any other (1.3: before, a chat
// that had once started work in the background was never cleared, and a long one re-read itself
// whole at every reply for good). Fewer off: nothing. The work's end is heard from its
// notification (completed, failed, killed or stopped), from TaskStop's result, and, for the ends
// no notification tells (a monitor at its time limit, a task stopped by the person), from Claude
// Code's own list of the work in flight at each end of a reply (the Stop event's background_tasks:
// a task it no longer lists has ended). Probed on 2.1.332, stream-json and a terminal alike.
//
// One fresh chat after another, none (the same rule whether work runs or not; before 1.3, a chat
// whose fresh start already read AUTO_AT went to another fresh chat at each message, re-reading as
// much and losing what it had read): a chat Fewer made fresh whose first request already read
// AUTO_AT (what it carried over and read ahead, a long tool list) is made fresh again only once it
// has grown FRESH_GROW past that first request; a reply that read less than that first request (a
// compaction made the chat smaller) ends the guard. One under AUTO_AT at its first request goes
// on as any other, and so does one whose first reply gave no figure of its first request.
//
// The small chat while work runs (1.3). By default (no `busy` line in Fewer's config), from
// AUTO_AT the person's next message goes to a fresh chat while work runs in the background too:
// the work goes on through /clear and reports into the fresh chat, which the plugin tells of each
// task still running, by its id and what it was started for, from Claude Code's own list at the
// last reply's end (Claude Code tells it nothing). A helper goes on there too: a handoff it
// reports there comes with the job it was given (withJob: its note asks to give a fresh helper
// that job, which was in the chat before alone), and Fewer's hooks read its chat in the parts a
// /clear splits it into (helper_parts in search/src/hook.rs), a resumed one (SendMessage) with its
// first job, one Claude Code moved to the background as running from its list; a monitor too, the
// fresh chat told when it started and the latest its time limit stops it (a notification of its end
// may not come). The message stays while a helper runs in the background whose job is not noted
// here (a named one, a fork, a helper's own), a monitor whose time limit its call's result did not
// give, or a handoff is held for the helpers started with it (busyStays); a workflow's agents keep
// none: they report to their workflow, Claude Code 2.1.332 raises each in the foreground (with its
// workflow's run) and lists the workflow alone, whose task carries them (plugin_check.py); and only where that list names each task
// noted here, and no work was started with no task named: else the message stays too, as with
// `busy = off`, which turns this off (a fresh chat once nothing runs); `fewer autoclear off` turns
// it off with every fresh chat, and Fewer off with everything, each from the next message (the
// switches are read again before a message goes to a fresh chat). The fresh chat is told that a
// task the person stopped since, or a monitor at its time limit, sends no notification. `busy =
// fresh` written alone starts at BUSY_AT; `busy_at = N` sets the point either way. Without it a
// long chat re-reads itself whole at every notification while the work runs. With `busy =
// compact`, once a reply of the main chat has read BUSY_AT tokens (`busy_at = N` in the config)
// and work still runs, right after the reply the plugin runs Claude Code's own /compact (its
// summary: no hook of Fewer's answers it); no fresh chat while work runs then. The work
// goes on through it and its notifications come after it; Claude Code names each command, monitor
// and helper still running in the compacted chat, the plugin each workflow (Claude Code leaves
// those out), and Fewer's start hook adds its card of where the chat was. The next waits until the
// chat has been under the point and grown past it again; none where a notification came since the
// reply ended (the next reply's end tries again), none in a helper, none while a compaction or a
// /clear of Fewer's own is under way.
//
// Fresh helpers (1.2.18; off unless Fewer's config says `fresh_helpers = on`: on the long helper
// job of bench.py, A1, they cost more, 770K tokens a run against 167K, as today's helpers finish
// near 100K and a fresh one redoes work): a helper (a subagent the main chat
// started with the Agent tool) re-reads its whole chat every step too. Once one of its steps read
// HELPER_AT tokens (turn.step's usage), its next tool calls are refused with "stop now and reply
// with a short note for a fresh helper", so it ends with that note. At its report (agent.report)
// Fewer runs the same job again in a fresh helper of the same type, the note in its job, in the
// foreground as the main chat's own Agent call ($.agent.call: its wait is not the hook's time),
// and answers the first helper's report with the fresh one's: the main chat waits as for any
// helper and reads one report. At most HELPER_RESTARTS fresh helpers a job; a helper the person
// stopped, a fork, a teammate and a helper's own helpers are left alone, and so is a workflow's
// agent: its answer goes to the workflow's script, and Claude Code raises no agent.report for it
// (2.1.332), so no fresh one could go on and the note would be taken as its answer; where the
// fresh helper cannot start, the main chat gets the note with why.
//
// Read-only helpers read with fewer read (1.2.19; the same switch): an Explore or Plan helper
// never edits, and reading files whole with Read puts every line of each in its chat, re-read at
// every step (bench.py's E1: ~224K tokens a step). Its whole-file Read of a text file is refused
// with the command to use instead, `fewer read FILE...` (nothing lost, a repeated block once,
// many files in one call); a Read of exact lines (offset, limit) and of pictures and PDFs runs.
//
// The workflow card (1.2.19; the same switch): Claude Code's guide for writing workflows is ~20K
// characters, which every later step of the main chat re-reads; the Skill tool's load of it gives
// Fewer's one-page card instead (`fewer skill workflow-authoring`: the common job, fan out and
// combine, with lean `fewer-worker` agents and short reports), the guide kept for --all.
//
// Helpers together (1.2.18; the same switch): each background helper's report wakes the main
// chat, and each wake re-reads it. The reports of the background helpers one main-chat turn
// started are held ({ consumed }) until the last of them is done; its report carries them all,
// each as its helper wrote it. A helper alone, or in the foreground, reports as it is.
//
// The smaller main chat for background helpers (1.3; off unless Fewer's config says
// `short_report = on`): with that switch Fewer's own hook (`fewer hook agent-done`, PostToolUse on
// the Agent tool) keeps the notes of a helper's reply in Fewer's store and gives the main chat the
// reply without them, with the command that prints them (`fewer notes KEY`). A helper in the
// background reports past that hook, so the plugin runs it on the report (agent.report), with the
// input Claude Code gives it for a helper in the foreground, and delivers the text it gives back:
// each report by itself, before helpers together joins them. Where Fewer's program is not found,
// or its hook fails or gives nothing back, the report goes on as its helper wrote it. The same
// hook keeps a helper's notes with `remember = on` and its programs with `learn = on` (each off
// unless set), and gives nothing back for them: with either switch alone it is run on the report
// too, which then goes on byte for byte as its helper wrote it.
//
// The history librarian (1.2.19; off unless Fewer's config says `trim = on`, until measured): a
// long chat re-reads its old tool outputs every reply. Once it re-reads TRIM_AT tokens a reply,
// right after the reply ends the plugin runs /compact, and its own session.compact hook answers
// that compaction with no summary: every word kept, the newest TRIM_KEEP messages whole, older
// outputs and texts a tool call wrote cut to their start and a note. So the chat goes on, and no
// fresh chat is needed while its words alone stay small (past AUTO_AT, fresh chats as before).
// Each trim writes the chat's cache again: the next waits until the chat has grown TRIM_GROW.
//
// Elephant memory for agents (1.2.20; on by default, the same switch as fresh chats, or
// `agent_memory = off` alone): an elephant remembers where the water is; it does not carry it. A helper or a
// workflow's agent re-reads its whole chat every step, and in real use 73% of what it re-reads is
// old tool outputs and the texts its tool calls wrote. Claude Code never compacts an agent, so
// the API does the forgetting: each of an agent's model requests (Claude Code's own, seen by the
// http.fetch hook; never the main chat's) asks the API's context editing to clear the oldest tool
// uses' results and inputs, all but the newest AGENT_KEEP, in batches once the agent reads
// AGENT_AT tokens and the old ones hold AGENT_BATCH. Claude Code's copy stays whole and the tool
// calls stay in the chat (what was run or read, where), so the agent runs or reads again what it
// needs. Between batches every request clears the same ones, so the cache holds; one cache mark
// moves with each batch. A request the API refuses with the edit goes again as it came, and none
// is added after. Nothing where an organization's guard or a data rule applies.
//
// /fewer-install shows the one-line install it runs, asks yes or no, and only on a yes runs it:
// the same command as Fewer's README. Then it says what the install left: Fewer installed and on
// (open a new chat), or what to run. With Fewer there already it says so and names fewer update.
// To find Fewer it runs `fewer --version` and reads Fewer's config file in its store.
//
// Fewer's own slash commands (1.3): /fewer-tokens, /fewer-analyze, /fewer-memory, /fewer-on,
// /fewer-off and /fewer-claude-md[-on|-off] (and its old name of 1.2.x,
// /fewer-subagents-claude-md[-on|-off], which stays) are files `fewer install` puts in Claude
// Code's commands folder; each runs `fewer WORDS` and then has Claude show what it said, a reply
// that re-reads the whole chat. With this plugin the command's run is answered here: Fewer's
// program is run with the same fixed words and what it printed is shown to the person alone, with
// no request and no turn. What is typed after the name runs nothing, as in the files. Where
// Fewer's program or its store is not found, the command goes on as its file runs it.
//
// Web answers in short (1.3; on with Fewer, `web_short = off` in Fewer's config turns it off):
// `fewer web` reads nothing in a session a program drives (the VS Code extension, the Agent SDK:
// their own permission callback it cannot see), so Claude uses WebFetch and WebSearch there and
// re-reads their whole answers at every later reply. This runs inside Claude Code, after its own
// permission check: the call goes on first (next), so a rule, the person or a hook refuses it as
// always and nothing is fetched here; then a long answer of the main chat's call is given as the
// parts that match the call's question (`fewer hook web-short`, as `fewer web` chooses them),
// the whole kept in Fewer's store with the command that reads on. A search's links all stay.
// Only when that is at most half of what Claude would have read; a refused or failed call, a
// short answer, a form not known here and a helper's call go as they came.

const SH_URL = 'https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh'
const PS1_URL = 'https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1'
// The one-line install as a person types it: in a terminal on Mac and Linux, in PowerShell on Windows
const SH_LINE = `curl -fsSL ${SH_URL} | sh -s -- --yes`
const PS_LINE = `$env:FEWER_YES = "1"; irm ${PS1_URL} | iex`
const NOT_INSTALLED = 'Fewer is not installed: /fewer-install'
const YES = 'Yes, install Fewer'
const NO = 'No'
// The most of a line drawn (Fewer writes under 60 characters)
const MOST = 80
// The chat's size, in tokens a reply, from which the line shows it, and from which it also says
// to /clear (Fewer's hint: NUDGE's first size)
const SIZE_SHOWN = 100000
const SIZE_CLEAR = 150000
// How long the install may take, and how much of what it printed is shown
const INSTALL_MS = 600000
const SHOWN_LINES = 40

// Fewer's setup needs Claude Code's `claude` command (to register Fewer's MCP server): the one on
// PATH, else (Fewer 1.2.10 and later) the one that comes with Claude Code's extension for VS Code,
// Cursor, Windsurf or VSCodium. Said when the install found neither (the Desktop app's is not one)
const CLAUDE_NEEDED =
  "Its setup needs Claude Code's `claude` command, and none was found on your PATH or in Claude Code's extension for VS Code, Cursor, Windsurf or VSCodium: " +
  'install Claude Code first (https://code.claude.com/docs/en/setup). '

// Fewer's own /clear: the chat's size, in tokens a reply, from which the next message goes to a
// fresh chat; a reply shorter than this many words stays; where the message must come from (the
// terminal's prompt box, an editor's panel or an SDK host, Remote Control); how often the
// watcher looks for a message held back (milliseconds)
const AUTO_AT = 80000
const AUTO_WORDS = 4
const AUTO_KINDS = ['composer', 'sdk', 'bridge']
const WATCH_MS = 250
// One fresh chat after another, none: how much a chat Fewer made fresh, whose first request
// already read AUTO_AT, must grow past that first request before its next message goes to a fresh
// chat (tokens a reply)
const FRESH_GROW = 30000

// The history librarian: the chat's size, in tokens a reply, from which its old outputs are cut,
// and how much it must grow after a trim before the next (each trim writes the chat's cache
// again); the newest messages kept whole; an output or a text written longer than this
// (characters) is cut, to its start (TRIM_HEAD characters) and a note; a trim that would save
// less than this part of the chat's characters is not made; the instructions a compaction of
// Fewer's own may carry (how its hook knows it, with `trimming`)
const TRIM_AT = 60000
const TRIM_GROW = 30000
const TRIM_KEEP = 12
const TRIM_LONG = 1200
const TRIM_HEAD = 400
const TRIM_MIN = 0.2
const TRIM_MARK = 'fewer: the history librarian'

// The small chat while work runs: the chat's size, in tokens a reply, from which `busy = compact`,
// or `busy = fresh` written alone, makes it small while work runs in the background (`busy_at` in
// Fewer's config: a whole number from BUSY_MIN to BUSY_MAX; any other value, this). By default (no
// `busy` line) the point is AUTO_AT, the fresh chat's own, unless `busy_at` says another
const BUSY_AT = 150000
const BUSY_MIN = 50000
const BUSY_MAX = 900000

// Elephant memory for agents: the API's tool use clearing (its context editing) and the beta
// Claude Code already sends for its own; an agent's request this big (tokens: its characters / 4)
// may clear a batch; a batch holds this many tokens of old outputs and inputs or more; the newest
// tool uses kept whole; the most cache marks a request may carry (the API's limit); the most
// agents' batches kept at once; where an organization's managed settings go (Linux and the rest:
// /etc/claude-code)
const CLEAR = 'clear_tool_uses_20250919'
const CLEAR_BETA = 'context-management-2025-06-27'
// Deep mode's old thinking (`main_thinking = N`, new, off unless set): the API's edit that leaves
// out the main chat's thinking but its N newest turns, first in the edits, as the API asks (Claude
// Code 2.1.332 sends it itself, `keep: 'all'`, with the beta: its keep set then, no second one),
// with the clearing edit alone and only where the request asks for thinking
const THINK = 'clear_thinking_20251015'
const THINKING_ON = ['enabled', 'adaptive']
const AGENT_AT = 60000
// Deep mode's own point for the main chat (`main_memory_at = N` in Fewer's config: a whole number
// from MAIN_MIN to MAIN_MAX, else MAIN_AT; AGENT_AT stays the helpers'), and the one host where
// the plugin adds the context-management beta itself to the main chat's request that carries the
// edit when Claude Code sends none (as with CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1), with
// `main_memory_beta = on` alone (a yes of its own, off unless set: Fewer flips no Claude Code
// switch by itself): Anthropic's own API, over https. Bedrock, Vertex, a gateway or a proxy set as
// ANTHROPIC_BASE_URL: nothing added; a forward proxy (HTTPS_PROXY) leaves the URL
// api.anthropic.com's, so it is added there
const MAIN_AT = 40000
const MAIN_MIN = 20000
const MAIN_MAX = 900000
const ANTHROPIC_HOST = 'api.anthropic.com'
const AGENT_BATCH = 20000
const AGENT_KEEP = 3
const TOOL_USES = ['tool_use', 'server_tool_use', 'mcp_tool_use']
const MARKS = 4
const AGENT_CHATS = 64
const MANAGED_DIR = { macos: '/Library/Application Support/ClaudeCode', windows: 'C:\\Program Files\\ClaudeCode' }

// Fresh helpers: the size of a helper's step from which it is stopped (tokens); how many fresh
// helpers a job may have; the line before the note in a fresh helper's job
const HELPER_AT = 200000
const HELPER_RESTARTS = 4
const NOTE_INTRO = '\n\nA helper before you did part of this job and stopped, as Fewer asked, because its chat had grown long. Its note of what is done, what is left and the facts found; go on from it, without doing again what it did:\n'

// Fewer's own /clear: on (autoOn); the message held back until
// the watcher sends it again; the watcher; whether this chat started work in the background
// whose end cannot be told (its tool call's result named no task: never cleared, as before 1.3)
let auto = false
let freshOn = false
let held = null
let watcher = null
let background = false
// Background work whose end can be told (1.3): the tools whose call may start it, and the one
// that stops it; each task still running, by the id its tool call's result gave (a command's, a
// monitor's, a workflow's; a helper: `running`, below); how a task's notification says it ended
// (any other word, or none: a monitor's line, it still runs); Claude Code's own list of the work
// in flight at the last end of a reply ({ id, type, description, name }; null until one came)
const BACKGROUND_TOOLS = ['Bash', 'Monitor', 'Workflow', 'TaskStop']
const tasks = new Set()
// (the monitors among them, each with when it started and when its time limit stops it, until:
// null for a persistent one; null for one whose time limit is not known, busyStays)
const monitors = new Map()
const ENDED = ['completed', 'failed', 'killed', 'stopped']
let inFlight = null
// The small chat while work runs: 'compact', 'fresh' or '' (`busy` in Fewer's config), and from
// what size (busy_at); a compaction due once the reply has ended; Fewer's own compaction or fresh
// chat of it under way ('compact', 'fresh' or ''), and whether its compaction was made; whether
// the chat has been under that size since the last; a task's notification since the reply ended;
// the size before the last, for the plugin's log at the next reply's end
let busyMode = ''
// (whether busyMode is the default's, no `busy` line: it carries no helper and no monitor)
let busyUsual = false
let busyAt = BUSY_AT
let busyDue = false
let busyNow = ''
let busyMade = false
let busyArmed = true
let noticeSince = false
let busyBefore = null
// One fresh chat after another, none: a chat Fewer made fresh, while its guard stands (null: none),
// as { first }: its first request's size (what it carried over and read ahead; null until it came)
let fresh = null
// The history librarian: on (`trim = on`); a trim due once the reply has ended; Fewer's own
// /compact running, and whether its hook cut the chat; the chat's size after the last trim (null
// until the next reply's measure says it)
let trimOn = false
let trimDue = false
let trimming = false
let trimmedNow = false
let trimFloor = 0
// The main chat's last model request, in tokens (its input, cache read and cache write): the
// chat's size even where Claude Code gives no figure (after a compaction, in some hosts)
let lastStep = 0
// Elephant memory: on (`agent_memory = on`); whether an organization's guard may apply (managed
// settings, or Fewer's own sessions: nothing is added then); whether the API refused the edit this
// session; each agent conversation's batches, by its first tool use's id
let memoryOn = false
let managed = true
let refused = false
const agentChats = new Map()
// (the agents whose requests it saw, for its notes; whether any of Claude Code's requests was)
const agentsSeen = new Set()
let engineSeen = false
const skipsNoted = new Set()
const agentRequests = new Map()
const shapesNoted = new Map()
// Deep mode: the main chat's old tool uses cleared too (`main_memory = on`), from what size
// (`main_memory_at`)
let mainMemoryOn = false
let mainMemoryAt = MAIN_AT
// (`main_memory_beta = on`: the context-management beta added where Claude Code sends none)
let mainMemoryBeta = false
// (`main_thinking = N`: how many of the main chat's newest thinking turns the API keeps, 0: off;
// whether the API refused that edit this session; whether a value that is not a whole number from
// 1 was noted)
let mainThinking = 0
let thinkingRefused = false
let thinkingNoted = false
// (whether the API refused the main chat's edit this session: the main chat's alone, the agents'
// go on; whether a main_memory_at that is not a whole number from MAIN_MIN to MAIN_MAX was noted)
let mainRefused = false
let pointNoted = false

// Fresh helpers: each helper's last step's size; each tracked helper's job ({ prompt, description,
// subagentType, restarts }, the prompt the first helper's); the jobs a fresh helper is about to
// start with, by its prompt; the helpers told to stop; the helpers running in the background
const helperSize = new Map()
const jobs = new Map()
const freshJobs = new Map()
const stopping = new Set()
const stoppedFresh = new Set()
const running = new Set()
// Fewer's fresh chats made so far (resend), and the count when each helper started (a resumed one's,
// SendMessage, its first start's): a helper started before the last carries its job into its
// handoff (withJob); the helpers in the foreground, which Claude Code may move to the background
// (backgroundSeen); each job so carried that Claude Code's escaping shows changed there, by each
// form it may show (spawnJob)
let freshCount = 0
const startedIn = new Map()
const fore = new Set()
const carried = new Map()
const CARRIED_MOST = 32
// A helper's handoff: its own words begin with this line (HANDOFF_LINE in search/src/hook.rs);
// and where Fewer's hook added its recipe to a helper's job (RECIPE_MARK there)
const HANDOFF_LINE = 'HANDOFF: not finished.'
const RECIPE_START = "\n\nfewer's recipe for fewer steps"
const JOB_HEAD =
  'Fewer: this helper was started in the chat before this fresh one, so the original job its note names is not in this chat. ' +
  'Here it is, whole, word for word, up to the line (end of the original job): give the new helper this job and the note above.'
// (no tags around it: Claude Code writes a report's < and > as &lt; and &gt;)
const JOB_END = '(end of the original job)'

// Helpers together: the main chat's turn now; the background helpers each turn started (the ones
// still running, and the reports held: { description, text, texted }, one that came with no text
// in its place too); each such helper's turn and job
let mainTurn = null
const batches = new Map()
const batchOf = new Map()

// Read-only helpers: the helpers whose type never edits (Explore, Plan); the files Read still
// takes whole there (pictures, PDFs, notebooks: what fewer read does not show)
const READ_ONLY_TYPES = new Set(['Explore', 'Plan'])
const readOnly = new Set()
const READ_AS_IS = /\.(png|jpe?g|gif|webp|bmp|ico|svg|pdf|ipynb)$/i
const READ_WITH = (file) =>
  `Fewer: in this helper, read files with \`fewer read\` (Bash), not Read: \`fewer read ${file}\`. Read every file you need in one call, \`fewer read --max 28000 FILE...\`, even when the job says one at a time (each call costs a step; their order is kept): it shows each file whole (nothing lost, a repeated block once), so your chat stays small. Read still works for exact lines (offset and limit).`

// The line Fewer wrote, NOT_INSTALLED, or '' (none); whether it is the text of line.json
let line = ''
let written = false
// The chat's size: what its last reply read, in tokens (0 before its first reply)
let size = 0
// The text drawn
let shown = ''
let seen = ''
let system = ''
let hosted = false

export function register(on) {
  on('session.start', async ($, e, next) => {
    const result = await next(e)
    const info = await $.session.info().catch(() => ({}))
    system = info?.platform ?? ''
    hosted = info?.isHosted === true
    size = (await chatSize($)) ?? 0
    await refresh($)
    // (a first message may start a long helper before any reply ends)
    auto = await autoOn($)
    // (elephant memory: the guard looked for once at the start, then only while not found)
    managed = await guarded($, system)
    memoryOn = await memorySwitch($)
    const deep = await mainSwitch($, { on: false, at: MAIN_AT, thinking: 0, beta: false })
    mainMemoryOn = deep.on
    mainMemoryAt = deep.at
    mainThinking = deep.thinking
    mainMemoryBeta = deep.beta
    if (memoryOn && managed) await logNote($, "elephant memory: nothing added in this session (managed settings, or Fewer's own session)")
    // Fewer writes line.json in the background: the new text is picked up with no turn. And a
    // compaction takes the chat's size away with no measure (only taken away here: the measure
    // after each reply sets it)
    $.clock.every(30000, async () => {
      if ((await chatSize($)) === 0) size = 0
      await refresh($)
      await memoryRead($)
    })
    try {
      await $.command.register({ name: 'fewer-install', description: 'Install Fewer: shows the command it runs and asks you first' })
    } catch {
      // (the name taken: the line still works)
    }
    return result
  })

  on('turn.complete', async ($, e, next) => {
    const result = await next(e)
    // (a subagent's turn has an agentId: only the main conversation's)
    if (!e.agentId) {
      await refresh($)
      auto = await autoOn($)
      trimOn = await trimHistoryOn($)
      await busyRead($)
      await memoryRead($)
      if (auto || trimOn || busyMode) {
        // (the reply's last request first: after a trim Claude Code may give no figure, and
        // fresh chats must still come at AUTO_AT; else where no session.measure came, the size
        // as Claude Code says it now)
        size = lastStep || (await chatSize($)) || size
        lastStep = 0
        if (trimFloor === null && size > 0) trimFloor = size
        // (the history librarian: a long chat's old outputs cut once this reply has ended)
        trimDue = trimOn && size >= Math.max(TRIM_AT, (trimFloor ?? size) + TRIM_GROW) && !working()
        if (busyMode) await busyEnd($)
        watch($)
      }
      // (one fresh chat after another: no guard where the fresh chat's first reply gave no figure
      // of its first request, nor once the chat is smaller than it started, as after a compaction)
      if (fresh !== null && (fresh.first === null || size < fresh.first)) fresh = null
    }
    return result
  })

  // Background work's end as Claude Code itself keeps it: at each end of a reply of the main chat
  // (the Stop event, raised whether or not a hook of the settings is set), the work it lists as
  // in flight; a task noted here that it no longer lists has ended (backgroundSeen)
  on('classic.Stop', ($, e, next) => {
    if (!e.agent_id && Array.isArray(e.background_tasks)) backgroundSeen(e.background_tasks)
    return next(e)
  })

  // The small chat while work runs: the compacted chat, or the fresh one, told of the work Claude
  // Code does not name there itself (busyLines), beside Fewer's card of where the chat was; not an
  // agent's own compaction (agent_id) meanwhile: that work is the main chat's
  on('classic.SessionStart', async ($, e, next) => {
    const result = await next(e)
    const lines = !e.agent_id && busyNow && e.source === (busyNow === 'compact' ? 'compact' : 'clear') ? busyLines(busyNow) : ''
    if (!lines) return result
    return { ...result, additionalContext: [...(result?.additionalContext ?? []), lines] }
  })

  // Fewer's own /clear: the person's message held back for a fresh chat (the watcher sends it)
  on('prompt.submit', async ($, e, next) => {
    // (the main chat's first message: whether Agent and Workflow go by name, toolsByNameNow)
    // (a slash command's line is none: /cost, /model and the like say nothing to the model)
    if (firstPrompt === null && !e.agentId && !e.command && e.origin?.kind !== 'task-notification') firstPrompt = String(e.text ?? '')
    // (a background task's notification: that task has ended, its result is in the chat)
    backgroundEnded(e)
    if (e.origin?.kind === 'task-notification') noticeSince = true
    if (!clearsFirst(e)) return next(e)
    // (the switches as Fewer's config says them now: `fewer off` or /fewer-off, `fewer autoclear
    // off`, or a `busy = off` line written since the reply ended count for this message)
    auto = await autoOn($)
    await busyRead($)
    if (!clearsFirst(e)) return next(e)
    held = e.text
    return { drop: `Fewer: this chat re-reads ${short(size)} tokens a reply, so your message goes to a fresh chat; where you were is carried over` }
  })

  // Agent by name only (`defer_tools = on`): Claude Code's own placement of the tool, behind
  // ToolSearch, for the chat; any other answer as Claude Code gave it
  on('tool.describe', { tool: DEFER_TOOLS }, async ($, e, next) => {
    const result = await next(e)
    if (e.provider?.plugin !== 'engine' || !result || typeof result !== 'object') return result
    if (!(await toolsByNameNow($)).includes(e.tool)) return result
    // (the agent types' list at the end of Agent's description, where this chat's first message
    // goes without it: listRides; asked before the chat's first listing: none, and in a new chat
    // the listing then stays; a resumed chat whose list rode gets it from its listing on, and
    // Claude Code sends that chat's loaded Agent as it was)
    const list = e.tool === LIST_TOOL && listFirst?.moved ? listFirst.text : ''
    if (e.tool === LIST_TOOL) listDescribed = list
    return list && typeof result.description === 'string' ? { ...result, description: describedWithList(result.description, list), isDeferred: true } : { ...result, isDeferred: true }
  })

  // ... and the agent types' list rides with it (unless `defer_list = off`): the main chat's first
  // listing, every type in it one of Claude Code's own or Fewer's (listKnown), is left out of the
  // first message and stands at the end of Agent's description instead (above), so the model
  // reads it the moment it loads Agent. Asked again (after a compaction), the same listing is left
  // out again, in another model's words too (sameList); any other listing (an agent added since),
  // a helper's, and every listing of a chat whose Agent goes whole: as Claude Code wrote it. A
  // chat that had a reply before (a resumed one, a fork) keeps the list where it began with it
  // (listBegan), whatever the switches say today
  on('prompt.attachment', { type: 'agent_listing_delta' }, async ($, e, next) => {
    const result = await next(e)
    try {
      if (e.agentId || (e.origin && e.origin.kind !== 'engine') || typeof result?.text !== 'string') return result
      if (!(await toolsByNameNow($)).includes(LIST_TOOL)) return result
      if (listFirst === null) {
        const types = listedTypes(result.text)
        if (types === null) return result
        // (a resumed chat: as its transcript says it began. A chat with a reply that its
        // transcript does not hold, a fork, whose tools Claude Code sends as the chat before had
        // them: nothing says where its list was, so the listing stays in its message)
        const began = listBegan ?? ((await hadReply($)) ? false : null)
        // (a new chat: only where Claude Code's tool search is surely on: off, or deciding request
        // by request, Agent goes whole and every request stays as it was)
        const tools = began === null ? (await $.tool.list().catch(() => [])).map((t) => t?.name) : []
        const sure = began === null && listOn && toolSearchSure(tools, await $.env.get('ENABLE_TOOL_SEARCH').catch(() => ''), await $.session.model().catch(() => ''))
        // (asked again meanwhile: the first answer stands)
        if (listFirst === null) {
          // (a resumed chat whose list rode: out again only where the listing names the types
          // that chat's first one named, each known: Claude Code sends its loaded Agent as it
          // was, so a type added since would be in neither place)
          const moved = began === null ? listRides(result.text, sure, listWas, listDescribed)
            : began !== false && listKnown(result.text) && types.length === began.length && types.every((t, i) => t === began[i])
          listFirst = { text: result.text, moved }
          const other = types.filter((t) => !LIST_TYPES.includes(t))
          const reworded = listReworded(result.text)
          if (moved) await logNote($, `the agent types' list: at the end of Agent's description in this chat, not in its first message (${result.text.length} characters)`)
          else if (sure && other.length > 0) await logNote($, `the agent types' list: left in the first message, it names ${other.join(', ')} (not a type of Claude Code's own or of Fewer's)`)
          else if (sure && reworded.length > 0) await logNote($, `the agent types' list: left in the first message, ${reworded.join(', ')} is not in Claude Code's own words there (an agent of the person's or the project's by that name, or a Claude Code whose words Fewer does not know)`)
        }
      }
      return listFirst.moved && (result.text === listFirst.text || sameList(result.text, listFirst.text)) ? { ...result, text: null } : result
    } catch {
      return result
    }
  })

  // ... and named in the main chat's first note of deferred tools (deferredNote); a helper's note as
  // it came (Claude Code names it there itself). Noted in the plugin's log only where it is named,
  // so with tool search off (no note) nothing is said
  on('prompt.attachment', { type: 'deferred_tools_delta' }, async ($, e, next) => {
    const result = await next(e)
    try {
      if (e.agentId || (e.origin && e.origin.kind !== 'engine') || typeof result?.text !== 'string') return result
      const names = await toolsByNameNow($)
      if (names.length === 0) return result
      const tools = (await $.tool.list().catch(() => [])).map((t) => t?.name)
      const note = deferredNote(result.text, names, tools, noteAdded, !noteSeen)
      if (!noteSeen && note.added.length > 0) await logNote($, `by name only in this chat: ${note.added.join(', ')}`)
      noteSeen = true
      noteAdded = note.added
      return note.text === result.text ? result : { ...result, text: note.text }
    } catch {
      return result
    }
  })

  // ... and whole again from the next chat once a main chat calls it (deferCalled)
  on('tool.call', { tool: DEFER_TOOLS }, async ($, e, next) => {
    const answer = await next(e)
    if (!e.agentId) await deferCalled($, e.tool).catch(() => {})
    return answer
  })

  // Work started in the background: its results come into the chat, so this chat is not cleared while
  // any of it runs (backgroundCall; a helper: while it runs, from agent.spawn to its report)
  on('tool.call', { tool: BACKGROUND_TOOLS }, async ($, e, next) => {
    const answer = await next(e)
    // (a helper's own background work ends with the helper)
    if (!e.agentId) backgroundCall(e, answer, e.tool === 'Monitor' ? await $.clock.now().catch(() => null) : null)
    return answer
  })

  // Web answers in short: a WebFetch or WebSearch call of the main chat, once Claude Code has
  // checked and run it as always (next), its long answer given in short (webShort). A helper's
  // call goes as it came: not every helper has a tool that reads the kept file
  on('tool.call', { tool: WEB_TOOLS }, async ($, e, next) => {
    const answer = await next(e)
    return e.agentId ? answer : webShort($, e, answer)
  })

  // Fresh helpers: each helper the main chat starts, its job noted (a fresh one's: its first
  // helper's job, its count of restarts), and the ones in the background as running
  on('agent.spawn', async ($, e, next) => {
    // (a workflow agent's job: Fewer's recipe and the files it names, read ahead, as an Agent
    // tool helper's get from Fewer's PreToolUse hook, which a workflow's agents never raise)
    let input = e
    if (e.workflow && typeof e.prompt === 'string') {
      auto = await autoOn($)
      const job = auto ? await workflowJob($, e) : null
      if (job) input = { ...e, prompt: job }
    }
    // (a resumed helper, SendMessage: its job and its start stay its first's)
    const resumed = e.resume !== undefined
    // (a job Fewer carried into a fresh chat, as Claude Code's escaping showed it there: given as it was)
    if (!resumed && typeof input.prompt === 'string') {
      const prompt = spawnJob(input.prompt)
      if (prompt !== input.prompt) input = { ...input, prompt }
    }
    const result = await next(input)
    const id = result?.agentId
    if (!id) return result
    if (!resumed) startedIn.set(id, freshCount)
    if (e.background) running.add(id)
    else fore.add(id)
    // (the switches read here too: a first message's helpers start before any reply has ended)
    auto = await autoOn($)
    freshOn = auto && (await freshHelpersOn($))
    if (READ_ONLY_TYPES.has(e.subagentType)) readOnly.add(id)
    // (helpers together: the main chat's background helpers, by the turn that started them)
    if (auto && e.background && !e.fork && !e.name && !e.parentAgentId && e.subagentType !== 'fork' && mainTurn) {
      const batch = batches.get(mainTurn) ?? { open: new Set(), held: [] }
      batch.open.add(id)
      batches.set(mainTurn, batch)
      batchOf.set(id, { turn: mainTurn, description: e.description })
    }
    // (a fresh helper's job, found in its prompt: Fewer's helper recipe may have added to it)
    const key = !resumed && typeof e.prompt === 'string' ? [...freshJobs.keys()].find((k) => e.prompt.includes(k)) : undefined
    if (key !== undefined) {
      jobs.set(id, freshJobs.get(key))
      freshJobs.delete(key)
    } else if (!resumed && !e.fork && !e.name && !e.parentAgentId && !e.workflow && e.subagentType !== 'fork') {
      jobs.set(id, { prompt: input.prompt, description: e.description, subagentType: e.subagentType, restarts: 0 })
    }
    // (the smaller main chat, the notes and programs kept: a background helper whose report
    // Fewer's hook is run on, noted)
    await shortNote($, e, id)
    return result
  })

  // The main chat's last request, its size (for fresh chats and the history librarian)
  on('turn.step', async function* ($, e, next) {
    const result = yield* next(e)
    if (!e.agentId && result?.usage) {
      lastStep = tokensOf(result.usage)
      // (one fresh chat after another: a chat Fewer made fresh, its first request; one under
      // AUTO_AT stands no guard)
      if (fresh !== null && fresh.first === null) fresh = lastStep >= AUTO_AT ? { first: lastStep } : null
    }
    return result
  })

  // Fresh helpers: each step of a helper, its size (a helper's steps only: the matcher)
  on('turn.step', { agentId: /./ }, async function* ($, e, next) {
    const result = yield* next(e)
    if (result?.usage) helperSize.set(e.agentId, tokensOf(result.usage))
    return result
  })

  // Fresh helpers: a helper past HELPER_AT, its tool calls refused until it ends with its note.
  // Read-only helpers: a whole-file Read refused, with the fewer read command to use
  on('tool.call', { agentId: /./ }, ($, e, next) => {
    if (auto && e.tool === 'Read' && readOnly.has(e.agentId) && wholeFile(e)) return { deny: READ_WITH(e.file_path) }
    const job = jobs.get(e.agentId)
    const n = helperSize.get(e.agentId) ?? 0
    if (!auto || !freshOn || !job || n < HELPER_AT || job.restarts >= HELPER_RESTARTS) return next(e)
    stopping.add(e.agentId)
    return {
      deny:
        `Fewer: this helper's chat re-reads ${short(n)} tokens a step, so a fresh helper goes on with the job. ` +
        'Stop now and call no more tools: reply with only a short note for it, of what is done, what is left and every fact found so far ' +
        '(those of any earlier note too), with file paths and line numbers.',
    }
  })

  // A helper's report: a fresh helper's when Fewer stopped it (freshReport), a background
  // helper's without the notes Fewer's hook kept (shortReport), then held with the other helpers
  // started with it until the last is done (together); a handoff of one started before Fewer's last
  // fresh chat, with its job, as it reaches the main chat (withJob). Its start stays noted: SendMessage
  // may resume it
  on('agent.report', async ($, e, next) => {
    running.delete(e.agentId)
    fore.delete(e.agentId)
    const result = await shortReport($, e, await freshReport($, e, next))
    return together($, e, result)
  })

  // The workflow card: Claude Code's guide for writing workflows, as the Skill tool loads it, is
  // given as Fewer's one-page card (`fewer skill workflow-authoring`), the guide saved in Fewer's
  // store for `fewer skill workflow-authoring --all`
  on('skill.prompt', { skill: 'workflow-authoring' }, async ($, e, next) => {
    auto = await autoOn($)
    const card = auto ? await workflowCard($, e.text) : null
    return next(card ? { ...e, text: card } : e)
  })

  // Helpers together: the main chat's turn, for the helpers it starts
  on('turn.start', async ($, e, next) => {
    if (!e.agentId) mainTurn = e.turnId
    return next(e)
  })

  // The history librarian: Fewer's own /compact answered here, with no summary: every word kept,
  // the old outputs cut (trimmed). And Claude Code's own, at its threshold, the same way first,
  // while the librarian is on; a summary only where cutting saves too little. (A mod's own
  // $.session.compact never reaches its own hooks: Fewer runs the /compact command, whose
  // compaction they hear, as the free probes of 12-01 showed on 2.1.332)
  on('session.compact', async ($, e, next) => {
    const mine = trimming || e.instructions === TRIM_MARK
    if (!e.agentId && !mine && e.trigger === 'auto') trimOn = await trimHistoryOn($)
    if (e.agentId || !(mine || (e.trigger === 'auto' && trimOn))) {
      // (the small chat while work runs: Claude Code's own summary, and whether it was made)
      if (e.agentId || busyNow !== 'compact') return next(e)
      const result = await next(e)
      busyMade = result?.skip === undefined
      return result
    }
    const messages = trimmed(e.messages)
    if (messages) {
      trimmedNow = true
      // (Claude Code's own compaction answered with the cut in place of its summary: marked)
      if (!mine) await markCompact($, false)
      return { messages }
    }
    return mine ? { skip: 'Fewer: nothing long enough to cut' } : next(e)
  })

  // Elephant memory: Claude Code's own model requests of an agent, the old tool uses cleared by
  // the API (passOn); every other request, and every request while off, as it came
  on('http.fetch', async ($, e, next) => {
    // (what a request is, whoever's hook sent it: the 1st, 2nd, 3rd and 10th of each sender and
    // chat, noted before anything is passed by. A2 on GitHub, 12-04: only small agent requests,
    // ~5K tokens that never grew, reached the engine check, while the agents' steps grew to ~117K)
    const sentFor = Object.entries(e.init?.headers ?? {}).find(([h]) => h.toLowerCase() === 'x-claude-code-agent-id')?.[1]
    const sender = `${next.origin?.plugin ?? '?'} / ${sentFor ? `agent ${sentFor}` : 'main'}`
    const nth = (shapesNoted.get(sender) ?? 0) + 1
    shapesNoted.set(sender, nth)
    if ([1, 2, 3, 10].includes(nth)) await logNote($, `request ${nth} from ${sender}: ${requestShape(e)}`)
    // (no warm start: helpers that start together already go ~1.6 s apart, and what their starts
    // share, tools and system prompt, is ~1.5K tokens of each ~6K; the rest is each one's own job
    // and file parts. Runs 47570731680/47570734731, 12-05: M1 $0.26-0.27 with or without it)
    // (the start: its tool descriptions compact first, so what elephant memory sends, and sends
    // again after a refusal of its own, is the compact one; refused still, Claude Code's own)
    // (and the chat's first request with the first mark where a second surely follows: refused
    // for its body, once more as Claude Code wrote it, and none marked again this session, the
    // start not blamed for it: passStart)
    const notes = []
    const compact = await compactStart($, e, next)
    const sent = await firstMark($, compact, next)
    const r = await passStart(e, compact, sent, (x) => sendOn($, x, next), { refuseCompact: () => (compactRefused = true), refuseMark: () => (firstMarkNow.refused = true), notes })
    for (const what of notes) await logNote($, what)
    return r
  })

  // After each reply of the main conversation, the chat's size (a subagent's turn raises none)
  on('session.measure', ($, e, next) => {
    size = sizeOf(e.context)
    // (the first size after a trim: the next trim waits until the chat grows past it)
    if (trimFloor === null && size > 0) trimFloor = size
    draw($)
    return next(e)
  })

  // /clear starts the chat over, and /resume swaps it: no size until its next reply
  on('session.end', ($, e, next) => {
    if (e.reason === 'clear' || e.reason === 'resume') {
      // (the next chat decides by name only of its own: chatOver)
      chatOver()
      size = 0
      trimFloor = 0
      lastStep = 0
      // (a chat Fewer made fresh is noted once its /clear is over: resend)
      fresh = null
      // (Fewer's own fresh chat while work runs: the work goes on, and stays noted)
      if (busyNow !== 'fresh') {
        background = false
        tasks.clear()
        running.clear()
        startedIn.clear()
        fore.clear()
      }
      draw($)
    }
    return next(e)
  })

  on('ui.render', { component: 'AbovePrompt' }, async ($, e, next) => {
    const p = e.props ?? {}
    const { text, clear } = lineNow()
    if (!text || p.hasSurvey) return next(e)
    const { Box, Text } = $.ui.resolve(e)
    // (dim, but for the one that says to /clear)
    const mine = Text({ dimColor: !clear, wrap: 'truncate-end', children: [text] })
    // Before 2.1.323 the mods shared one drawing of the band: keep what the later ones drew
    const theirs = await next(e)
    return Box({ flexDirection: 'column', children: theirs ? [mine, theirs] : [mine] })
  })

  on('command.run', { command: 'fewer-install' }, async ($, e) => {
    const text = await install($)
    await refresh($)
    // Printed for the person only: Claude does not read it, and no turn starts
    return { text, isTextDisplayOnly: true }
  })

  // Fewer's own slash commands (the names of SLASH): answered here with no model request
  // (slashRun); where Fewer's program cannot answer, the command goes on as its file in Claude
  // Code's commands folder runs it
  on('command.run', { command: /^fewer-(tokens|analyze|off|on|memory|(subagents-)?claude-md(-on|-off)?)$/ }, async ($, e, next) => {
    const text = await slashRun($, e.command)
    if (text === null) return next(e)
    // (fewer on, off and tokens write the line anew)
    await refresh($)
    return { text, isTextDisplayOnly: true }
  })
}

// ------------------------------------------------------------------ Fewer's own /clear

// Whether Fewer clears long chats itself: on by default once Fewer is set up and on, unless its
// config says `autoclear = off`; `autoclear = on` turns it on whatever Fewer's records say, but
// not when Fewer is turned off
async function autoOn($) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    // (looked for first: a read of a missing file is an error in Claude Code's debug log)
    if (!file || !(await $.fs.exists(file))) return false
    const cfg = await $.fs.read(file)
    // (a # note after the word left out, as Fewer reads it: autoclear_on in search/src/install.rs)
    const word = setting(cfg, 'autoclear').split('#')[0].trim().toLowerCase()
    const state = stateOf(cfg)
    if (state === 'off' || word === 'off') return false
    return word === 'on' || state === 'on'
  } catch {
    return false
  }
}

// Whether fresh helpers are on: `fresh_helpers = on` in Fewer's config (off unless it says so)
async function freshHelpersOn($) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file))) return false
    return setting(await $.fs.read(file), 'fresh_helpers').split('#')[0].trim().toLowerCase() === 'on'
  } catch {
    return false
  }
}

// Whether this message goes to a fresh chat (the header's rules; while work runs, only with `busy
// = fresh`, the default, from busy_at, where the fresh chat can be told of all of it, and by
// default while nothing runs that it cannot carry, busyStays; one fresh chat after another, none,
// either way)
function clearsFirst(e) {
  if (!auto || !watcher || held !== null || size < AUTO_AT) return false
  if (working() && !(busyMode === 'fresh' && size >= busyAt && busyTold() && !(busyUsual && busyStays()))) return false
  if (fresh !== null && fresh.first !== null && size < fresh.first + FRESH_GROW) return false
  if (!AUTO_KINDS.includes(e.origin?.kind) || e.command || e.isMeta || e.turnId || e.attachments?.length) return false
  const text = typeof e.text === 'string' ? e.text.trim() : ''
  if (/^[/!#]/.test(text) || /(^|\s)@\S/.test(text)) return false
  return text.split(/\s+/).length >= AUTO_WORDS
}

// Whether work this chat started in the background still runs, or may (its end cannot be told)
function working() {
  return background || tasks.size > 0 || running.size > 0
}

// A tool call of the main chat that may have started work in the background, as it was answered.
// Its task is noted by the id the result gives: a command's backgroundTaskId (also when the
// person moved it to the background, or it ran past its time), a monitor's and a workflow's
// taskId; it stays noted until backgroundEnded. A TaskStop that worked: that task is over.
// Started in the background with no task named: this chat is never cleared, as before 1.3. `now`:
// the time of a monitor's answer (monitorOf)
function backgroundCall(e, answer, now) {
  // (refused, or failed: nothing started, nothing stopped)
  if (!answer || answer.deny !== undefined || answer.isError === true) return
  const result = answer.result
  if (e.tool === 'TaskStop') {
    // (the task as the result names it, else as the call did; a helper's report follows by itself)
    const id = result?.task_id ?? e.task_id ?? e.shell_id
    if (typeof id === 'string') tasks.delete(id)
    return
  }
  const id = e.tool === 'Bash' ? result?.backgroundTaskId : result?.taskId
  if (typeof id === 'string' && id !== '') {
    tasks.add(id)
    if (e.tool === 'Monitor') monitors.set(id, monitorOf(e, result, now))
  }
  // (no task named: a command asked to run in the background; a monitor, or a workflow, whose
  // result does not say it failed to start)
  else if (e.tool === 'Bash' ? e.run_in_background === true : result?.error === undefined) background = true
}

// A monitor's start (`now`, as its call was answered) and the latest its time limit stops it, as its
// call's result gave the limit (timeoutMs; else the call's timeout_ms): { at, until }, until null
// for a persistent one (no time limit). null where the time or the limit is not known
function monitorOf(e, result, now) {
  if (typeof now !== 'number' || !Number.isFinite(now)) return null
  if (result?.persistent === true || (result?.persistent === undefined && e.persistent === true)) return { at: now, until: null }
  const ms = [result?.timeoutMs, e.timeout_ms].find((n) => typeof n === 'number' && Number.isFinite(n) && n > 0)
  return ms === undefined ? null : { at: now, until: now + ms }
}

// A helper's report that is a handoff: its first line that is not empty, past the blocks of Claude
// Code's own at its start (as `<tools-used-before-summary>`), begins with HANDOFF_LINE (as
// handoff_reply in search/src/hook.rs reads it)
function handedOff(text) {
  let rest = text
  for (let m; (m = /^\s*<([a-z]+(?:-[a-z]+)+)(?:\s[^>]*)?>[\s\S]*?<\/\1\s*>/.exec(rest)); ) rest = rest.slice(m[0].length)
  return rest.split('\n').map((l) => l.trim()).find((l) => l !== '')?.startsWith(HANDOFF_LINE) === true
}

// The report of the helper `id` as it reaches the main chat, where that helper started before
// Fewer's last fresh chat: a handoff gets, after it, the job the helper was given, whole (its
// prompt without what Fewer's hook added after the job: its recipe and what it read ahead), as its
// note asks the main chat to give a fresh helper that job and the chat before held it alone. In
// the report itself: the job was one Agent call's input in the chat before, so it fits here too.
// Any other report, one started in this chat, or a job not noted: as it is
async function withJob($, id, result) {
  const job = jobs.get(id)?.prompt
  if (!(startedIn.get(id) < freshCount) || typeof result?.text !== 'string' || typeof job !== 'string' || !handedOff(result.text)) return result
  const cut = job.indexOf(RECIPE_START)
  const words = cut === -1 ? job : job.slice(0, cut)
  // (Claude Code writes a report's &, < and > escaped in its notification: a new helper given the
  // job as it shows there gets it as it was, spawnJob)
  for (const form of escapedForms(words)) carried.set(form, words)
  for (const k of [...carried.keys()].slice(0, Math.max(0, carried.size - CARRIED_MOST))) carried.delete(k)
  await logNote($, `a helper's handoff in a fresh chat: its job added (${words.length} characters)`)
  return { ...result, text: `${result.text}\n\n${JOB_HEAD}\n${words}\n${JOB_END}` }
}

// The forms Claude Code's entity escaping may give `text` in a task notification (&, < and >; with
// the quotes too), each one that differs from it
function escapedForms(text) {
  const base = text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
  const quoted = base.replace(/"/g, '&quot;').replace(/'/g, '&#39;')
  return [...new Set([base, quoted, text.replace(/</g, '&lt;').replace(/>/g, '&gt;')])].filter((f) => f !== text)
}

// A helper's job as the main chat gives it: a job Fewer carried into a fresh chat (withJob), where
// it holds it as Claude Code's escaping showed it, gets it back as it was, word for word
function spawnJob(prompt) {
  for (const [form, words] of carried) if (prompt.includes(form)) return prompt.replace(form, () => words)
  return prompt
}

// A background task's notification, as Claude Code writes it into the chat (<task-id>, and
// <status> once the task has ended): the task it names is over when it says how (ENDED), and
// its result is in the chat with it. A notification with no such word (a monitor's line) or of
// a task not noted here changes nothing
function backgroundEnded(e) {
  if (e.origin?.kind !== 'task-notification' || typeof e.text !== 'string') return
  // (one envelope a task; several may come in one message)
  for (const part of e.text.split('<task-notification>')) {
    const id = /<task-id>([^<]*)<\/task-id>/.exec(part)?.[1].trim()
    const how = /<status>([^<]*)<\/status>/.exec(part)?.[1].trim().toLowerCase()
    if (id && ENDED.includes(how)) tasks.delete(id)
  }
}

// Claude Code's own list of the work in flight, at an end of a reply of the main chat: a task or
// a helper noted here that it does not list has ended (no notification tells a monitor's end at
// its time limit, nor a task the person stopped), and with nothing listed, work started with no
// task named has ended too. Kept for the lines of the small chat while work runs
function backgroundSeen(list) {
  const listed = list.filter((t) => typeof t?.id === 'string' && t.id !== '')
  const ids = new Set(listed.map((t) => t.id))
  for (const id of [...tasks]) if (!ids.has(id)) tasks.delete(id)
  for (const id of [...running]) if (!ids.has(id)) running.delete(id)
  // (a helper started in the foreground that Claude Code moved to the background: running)
  for (const id of fore) if (ids.has(id)) running.add(id)
  if (ids.size === 0) background = false
  inFlight = listed.map((t) => ({ id: t.id, type: String(t.type ?? ''), description: String(t.description ?? ''), name: String(t.name ?? '') }))
}

// Whether the small chat while work runs is on, and how: by default (no `busy` line, or `busy =
// on`) 'fresh' from AUTO_AT, where Fewer's fresh chats are (`auto`: `fewer autoclear off` turns it
// off with them); `busy = compact` or `busy = fresh` from BUSY_AT; `busy = off`, or any other word,
// '' (none), and so while Fewer is turned off. `busy_at`, a whole number from BUSY_MIN to BUSY_MAX,
// sets the size in each. `usual`: the default's 'fresh' (a helper or a monitor it cannot carry
// keeps the message, busyStays)
async function busySwitch($, auto) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file))) return { mode: '', at: BUSY_AT, usual: false }
    const cfg = await $.fs.read(file)
    const busyWord = setting(cfg, 'busy').split('#')[0].trim().toLowerCase()
    const usual = busyWord === '' || busyWord === 'on'
    const n = setting(cfg, 'busy_at').split('#')[0].trim()
    const at = /^\d+$/.test(n) && Number(n) >= BUSY_MIN && Number(n) <= BUSY_MAX ? Number(n) : usual ? AUTO_AT : BUSY_AT
    if (busyWord === 'off' || stateOf(cfg) === 'off') return { mode: '', at, usual: false }
    if (usual) return { mode: auto ? 'fresh' : '', at, usual }
    return { mode: busyWord === 'compact' || busyWord === 'fresh' ? busyWord : '', at, usual: false }
  } catch {
    return { mode: '', at: BUSY_AT, usual: false }
  }
}

// The small chat while work runs, as Fewer's config says it now (busySwitch, with `auto` as read)
async function busyRead($) {
  const busy = await busySwitch($, auto)
  busyMode = busy.mode
  busyUsual = busy.usual
  busyAt = busy.at
}

// Whether a fresh chat can be told of all the work still running: none was started with no task
// named, and Claude Code's own list at the last reply's end, which busyLines tells it from, names
// each task and helper noted here
function busyTold() {
  if (background || inFlight === null) return false
  const listed = new Set(inFlight.map((t) => t.id))
  return [...tasks, ...running].every((id) => listed.has(id))
}

// Work the default (no `busy` line) does not carry into a fresh chat, so the message stays while it
// runs: a helper in the background whose job is not noted here (a named one, a fork: its handoff
// could not get its job, withJob), a monitor whose time limit is not known (the fresh chat could
// not be told when it stops, monitorOf), and a handoff held until the other helpers started with it
// are done (together: Fewer's record of that helper is found only from the chat it ran in)
function busyStays() {
  return (
    [...running].some((id) => typeof jobs.get(id)?.prompt !== 'string') ||
    [...tasks].some((id) => monitors.has(id) && monitors.get(id) === null) ||
    [...batches.values()].some((b) => b.held.some((h) => handedOff(h.text)))
  )
}

// At an end of a reply of the main chat, with `busy` on: the last one's sizes noted in the
// plugin's log (numbers only), and a compaction due (busy = compact) once the reply read busy_at
// while work runs, the chat having been under that size since the last
async function busyEnd($) {
  if (busyBefore !== null) {
    await logNote($, `busy ${busyBefore.mode}: ${busyBefore.size} tokens a reply before, ${size} after`)
    busyBefore = null
  }
  if (size < busyAt) busyArmed = true
  busyDue = busyMode === 'compact' && busyArmed && size >= busyAt && working() && !trimDue && held === null && !busyNow
  noticeSince = false
}

// The small chat while work runs (busy = compact): Claude Code's own /compact, once the reply has
// ended. None where a task's notification came since (the next reply's end tries again), or a
// message is held for a fresh chat; a turn running: Claude Code refuses it, and the next reply's
// end tries again
async function busyCompact($) {
  busyDue = false
  if (noticeSince || held !== null || trimming || busyNow || !working()) return
  const before = size
  busyNow = 'compact'
  busyMade = false
  try {
    await $.command.run({ command: 'compact', args: '' })
  } catch {
    // (a turn running, or the command refused: the chat as it is)
  } finally {
    busyNow = ''
  }
  if (!busyMade) return
  await markCompact($, true)
  busyArmed = false
  busyBefore = { mode: 'compact', size: before }
  size = 0
  draw($)
}

// What Fewer saved (1.3, `fewer tokens`: search/src/saved.rs) counts a compaction as Fewer's only
// by this mark: Claude Code's records show Fewer's /compact as one the person typed. A line in
// Fewer's store, saved-marks.jsonl, ids and numbers only: the session (its transcript's name), when
// (ms), and whether Fewer started it (busy = compact, the history librarian's /compact) or answered
// Claude Code's own with its cut (started: false); the newest MARKS_MOST kept. With no mark a
// compaction counts as Claude Code's own, which claims less
const MARKS_FILE = 'saved-marks.jsonl'
const MARKS_MOST = 5000
async function markCompact($, started) {
  try {
    const dir = await store($)
    const transcript = (await $.session.info().catch(() => null))?.transcriptPath
    if (!dir || typeof transcript !== 'string' || transcript === '') return
    const session = transcript.split(/[\\/]/).pop().replace(/\.jsonl$/, '')
    const ms = await $.clock.now()
    const file = join(dir, MARKS_FILE)
    // (none yet: not read, so Claude Code's debug log notes no failed read)
    const old = (await $.fs.exists(file).catch(() => false)) ? await $.fs.read(file).catch(() => '') : ''
    const lines = String(old ?? '').split('\n').filter((l) => l.trim() !== '')
    lines.push(JSON.stringify({ v: 1, kind: 'compact', session, ms, started }))
    await $.fs.write(file, lines.slice(-MARKS_MOST).join('\n') + '\n')
  } catch {
    // (a mark is never worth an error)
  }
}

// The lines that tell the compacted chat (busy = compact: the work Claude Code's own note there
// leaves out, its workflows) or the fresh one (every task) of the work still running: its id and
// what it was started for, from Claude Code's own list; '' when there is none
function busyLines(kind) {
  const named = ['shell', 'monitor', 'subagent']
  const list = (inFlight ?? []).filter((t) => kind === 'fresh' || !named.includes(t.type))
  if (!list.length) return ''
  const head =
    kind === 'fresh'
      ? 'Fewer: this fresh chat goes on from a longer one, whose work still ran in the background at its last reply: each task reports here with a task notification when it ends (one the user stopped since, or a monitor at its time limit, may send none), and TaskStop stops it by its id.'
      : 'Fewer: this work, started before the compaction, still runs in the background: it reports with a task notification when it ends, and TaskStop stops it by its id.'
  const what = (t) => [t.name, t.description].filter((s) => s !== '').join(': ') || 'no description'
  return [head, ...list.map((t) => `- ${t.type || 'task'} ${t.id}: ${what(t).replace(/\s+/g, ' ').slice(0, 300)}${kind === 'fresh' ? limitOf(t.id) : ''}`)].join('\n')
}

// For the fresh chat, a monitor's start and time limit (monitorOf): no tool of Claude Code's tells
// whether a task still runs, and none of its notifications tells a monitor stopped at its time
// limit, so the fresh chat is told when that is at the latest; '' for any other task
function limitOf(id) {
  const m = monitors.get(id)
  if (!m) return ''
  const at = (ms) => `${new Date(ms).toISOString().slice(0, 19).replace('T', ' ')} UTC`
  return m.until === null
    ? ` (started ${at(m.at)}, persistent: no time limit; it ends when its command exits, TaskStop or the user stops it, or the session ends, and a notification of its end may not come)`
    : ` (started ${at(m.at)}: it ends when its command exits, TaskStop or the user stops it, or by ${at(m.until)} at the latest, its time limit, and a notification of its end may not come: before waiting on it, see the time with date -u)`
}

// The watcher, started at the end of a reply of the main conversation: a timer of turn.complete
// may run /clear, a timer of prompt.submit may not
function watch($) {
  if (watcher) return
  watcher = $.clock.every(WATCH_MS, () => {
    if (held !== null) void resend($)
    else if (trimDue) void trimNow($)
    else if (busyDue) void busyCompact($)
  })
}

// Whether the history librarian is on: `trim = on` in Fewer's config (off unless it says so), and
// not while Fewer is turned off
async function trimHistoryOn($) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file))) return false
    const cfg = await $.fs.read(file)
    return stateOf(cfg) !== 'off' && setting(cfg, 'trim').split('#')[0].trim().toLowerCase() === 'on'
  } catch {
    return false
  }
}

// The history librarian's compaction, between replies: the /compact command, its compaction
// answered by this plugin's hook (Claude Code refuses one while a turn runs: then none, the next
// reply's end tries again). Once cut, its size goes as after any compaction, until the next
// reply's measure (the next trim waits until the chat has grown TRIM_GROW past that); the next
// message is not sent to a fresh chat for a size the trim took away
async function trimNow($) {
  trimDue = false
  // (nothing long enough to cut: no /compact at all, so the chat shows nothing and the next
  // message is answered as usual)
  const rows = await $.session.messages().catch(() => null)
  if (!Array.isArray(rows) || !trimmed(rows)) return
  trimming = true
  trimmedNow = false
  try {
    await $.command.run({ command: 'compact', args: '' })
  } catch {
    // (a turn running, or the command refused: the chat as it is)
  } finally {
    trimming = false
  }
  if (trimmedNow) {
    await markCompact($, true)
    size = 0
    trimFloor = null
    draw($)
    $.ui.toast("Fewer cut this chat's old outputs to keep it small; every word stays, and Claude reads a file or runs a command again when it needs one", { timeoutMs: 6000 })
  }
}

// The conversation with its old outputs cut: the newest TRIM_KEEP messages whole (and the reply
// a kept result answers), and every message's words; in the older ones, each tool output and each
// text a tool call wrote (Write's content, Edit's strings) longer than TRIM_LONG characters cut to
// its start and a note. A message cut is handed back without its handle (Claude Code builds it
// from its role, words and tool blocks); one left whole, with it. Null when that would cut less
// than TRIM_MIN of the conversation's characters
function trimmed(messages) {
  if (!Array.isArray(messages) || messages.length <= TRIM_KEEP) return null
  let keepFrom = messages.length - TRIM_KEEP
  // (a result kept whole: the call it answers kept whole too)
  while (keepFrom > 0 && messages[keepFrom]?.toolResults?.length) keepFrom--
  let all = 0
  let cut = 0
  const out = messages.map((m, i) => {
    const n = lengthOf(m)
    all += n
    if (i >= keepFrom) return m
    const c = cutMessage(m)
    if (c === m) return m
    cut += n - lengthOf(c)
    return c
  })
  return all > 0 && cut / all >= TRIM_MIN ? out : null
}

// One message's tool outputs and written texts cut (the same message when none is long)
function cutMessage(m) {
  if (m.role === 'user' && m.toolResults?.length) {
    let changed = false
    const toolResults = m.toolResults.map((r) => {
      const text = typeof r.text === 'string' ? r.text : ''
      if (text.length <= TRIM_LONG) return { tool_use_id: r.tool_use_id, text, isError: r.isError === true }
      changed = true
      return { tool_use_id: r.tool_use_id, text: cutText(text, 'output'), isError: r.isError === true }
    })
    return changed ? { role: 'user', text: m.text ?? '', toolUses: [], toolResults } : m
  }
  if (m.role === 'assistant' && m.toolUses?.length) {
    let changed = false
    const toolUses = m.toolUses.map((u) => {
      const input = {}
      for (const [k, v] of Object.entries(u.input ?? {})) {
        if (typeof v === 'string' && v.length > TRIM_LONG) {
          changed = true
          input[k] = cutText(v, 'text')
        } else input[k] = v
      }
      return { tool_use_id: u.tool_use_id, tool: u.tool, input }
    })
    return changed ? { role: 'assistant', text: m.text ?? '', toolUses } : m
  }
  return m
}

// A long text's start and the note of what was cut
function cutText(text, what) {
  const lines = text.split('\n').length
  return `${text.slice(0, TRIM_HEAD)}\n[Fewer cut the rest of this ${what} from the chat to keep it small (${lines} lines, ${text.length} characters): run the command or read the file again if you need it]`
}

// A message's characters: its words, its tool outputs and its tool calls' texts
function lengthOf(m) {
  let n = typeof m.text === 'string' ? m.text.length : 0
  for (const r of m.toolResults ?? []) n += typeof r.text === 'string' ? r.text.length : 0
  for (const u of m.toolUses ?? []) for (const v of Object.values(u.input ?? {})) n += typeof v === 'string' ? v.length : 0
  return n
}

// ------------------------------------------------------------------ elephant memory for agents

// Whether elephant memory is on, by Fewer's config (switchOn): off with no config at all
async function memorySwitch($, otherwise = false) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file))) return false
    const cfg = await $.fs.read(file)
    return switchOn(cfg)
  } catch {
    // (a read that failed: `otherwise`, off at the start, as it was on a read again)
    return otherwise
  }
}

// Whether elephant memory is on by Fewer's config: on by default once Fewer is set up and on (the
// founder's yes, 2026-12-04, after 12 benchmark runs all right), as fresh chats are; off with
// `agent_memory = off`, or with fresh chats' own switch (`autoclear = off`, `fewer autoclear
// off`); `agent_memory = on` turns it on whatever else, but never while Fewer is off (a # note
// after a word left out)
export function switchOn(cfg) {
  const word = (key) => setting(cfg, key).split('#')[0].trim().toLowerCase()
  const state = stateOf(cfg)
  if (state === 'off' || word('agent_memory') === 'off') return false
  if (word('agent_memory') === 'on') return true
  return state === 'on' && word('autoclear') !== 'off'
}

// The switch read again (after each reply, every 30 seconds)
async function memoryRead($) {
  // (a read that fails keeps what it was; the guard is looked for at the start only: a look
  // that failed later, as from a timer, counted as guarded and left it off for the session)
  const on = await memorySwitch($, memoryOn)
  if (on !== memoryOn) await logNote($, `elephant memory: now ${on ? 'on' : 'off'} (Fewer's config)`)
  memoryOn = on
  const deep = await mainSwitch($, { on: mainMemoryOn, at: mainMemoryAt, thinking: mainThinking, beta: mainMemoryBeta })
  mainMemoryOn = deep.on
  mainMemoryAt = deep.at
  mainThinking = deep.thinking
  mainMemoryBeta = deep.beta
}

// Whether deep mode's main-chat memory is on by Fewer's config (`main_memory = on`, off by
// default; with Fewer on), its point (`main_memory_at`), the newest thinking turns it keeps
// (`main_thinking`, 0: off; a value that is not a whole number from 1 noted once in the plugin's
// log) and whether it may add the context-management beta (`main_memory_beta = on`); `otherwise`
// when the read fails
async function mainSwitch($, otherwise) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file))) return { on: false, at: MAIN_AT, thinking: 0, beta: false }
    const cfg = await $.fs.read(file)
    const thinking = mainThinkingTurns(cfg)
    if (thinking < 0 && !thinkingNoted) {
      thinkingNoted = true
      await logNote($, "elephant memory: main_thinking in Fewer's config is not a whole number from 1, so the main chat's old thinking is not cleared")
    }
    const at = setting(cfg, 'main_memory_at').split('#')[0].trim()
    if (at && Number(at) !== mainMemoryPoint(cfg) && !pointNoted) {
      pointNoted = true
      await logNote($, `elephant memory: main_memory_at in Fewer's config is not a whole number from ${MAIN_MIN} to ${MAIN_MAX}, so the main chat's point stays ${MAIN_AT}`)
    }
    return { on: mainMemorySwitchOn(cfg), at: mainMemoryPoint(cfg), thinking: Math.max(0, thinking), beta: mainMemoryBetaOn(cfg) }
  } catch {
    return otherwise
  }
}

// Deep mode's yes to the context-management beta: `main_memory_beta = on` in Fewer's config (off
// unless set; any other value: off). Where Claude Code sends no such beta (a person or their
// company set CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1, say), the main chat's request that carries
// the edit gets it from the plugin, on Anthropic's own API alone; without this line such a
// request goes as it came, and the plugin's log says once what to type
export function mainMemoryBetaOn(cfg) {
  return setting(cfg, 'main_memory_beta').split('#')[0].trim().toLowerCase() === 'on'
}

// Deep mode's old thinking: `main_thinking = N` in Fewer's config, how many of the main chat's
// newest thinking turns the API keeps once old tool uses are cleared: a whole number from 1; 0 when
// there is no such line (off); -1 for any other value (off too)
export function mainThinkingTurns(cfg) {
  const n = setting(cfg, 'main_thinking').split('#')[0].trim()
  if (!n) return 0
  return /^\d+$/.test(n) && Number(n) >= 1 && Number.isSafeInteger(Number(n)) ? Number(n) : -1
}

// Deep mode's point for the main chat, in tokens: `main_memory_at = N` in Fewer's config, a whole
// number from MAIN_MIN to MAIN_MAX; else (none, or another value) MAIN_AT
export function mainMemoryPoint(cfg) {
  const n = setting(cfg, 'main_memory_at').split('#')[0].trim()
  return /^\d+$/.test(n) && Number(n) >= MAIN_MIN && Number(n) <= MAIN_MAX ? Number(n) : MAIN_AT
}

// Whether a request goes to Anthropic's own API (https, the host ANTHROPIC_HOST, any port): where
// deep mode may add the context-management beta. Bedrock, Vertex, a gateway, a proxy's own
// address, or a URL that does not read: no
export function anthropicHost(url) {
  try {
    const u = new URL(String(url))
    return u.protocol === 'https:' && u.hostname === ANTHROPIC_HOST
  } catch {
    return false
  }
}

// Whether a request's headers are a plain object (its prototype an Object.prototype, of this realm
// or another one, or none) or not there at all: the one shape elephant memory reads and writes. A
// Headers, a Map or an array of pairs read as an object holds no header, so such a request goes
// as it came
export function plainHeaders(h) {
  if (h === undefined) return true
  if (h === null || typeof h !== 'object') return false
  const p = Object.getPrototypeOf(h)
  return p === null || Object.getPrototypeOf(p) === null
}

// The request's headers with the context-management beta added to its anthropic-beta header
// (that header's own name kept; made when there is none); every other header as it came. Headers
// that are not a plain object: as they came (never spread)
function withBeta(headers) {
  if (!plainHeaders(headers)) return headers
  const out = { ...(headers ?? {}) }
  const key = Object.keys(out).find((k) => k.toLowerCase() === 'anthropic-beta')
  out[key ?? 'anthropic-beta'] = key && String(out[key]).trim() ? `${out[key]},${CLEAR_BETA}` : CLEAR_BETA
  return out
}

// Deep mode for the main chat: its old tool uses cleared by the API in one long session, as an
// agent's are; only with `main_memory = on` and Fewer on (it works only where Claude Code sends
// the whole chat: message threads off, CLAUDE_CODE_TETHER_LIVE=0, the user's own choice)
export function mainMemorySwitchOn(cfg) {
  return stateOf(cfg) === 'on' && setting(cfg, 'main_memory').split('#')[0].trim().toLowerCase() === 'on'
}

// Whether managed settings are there, from what $.settings.read({ source: 'policy' }) answered:
// any setting, or an answer that is not a settings object, counts as there
export function managedBy(answer) {
  return !answer || typeof answer !== 'object' || Object.keys(answer).length > 0
}

// Whether nothing may be added in this session: where an organization's guard may be seated, as
// far as a plugin can tell (managed settings, or a managed MCP server file; where it is seated,
// only its own mods see Claude Code's model requests anyway), and in Fewer's own helper and
// workflow sessions (Claude Code started by Fewer with its session variables). Anything that
// cannot be read counts as guarded. `platform`: the session's; not known (session.info failed or
// named none), the managed MCP file is looked for in every system's folder, so a managed Mac or
// Windows machine is guarded too
export async function guarded($, platform) {
  try {
    if (managedBy(await $.settings.read({ source: 'policy' }))) return true
    const dirs = platform ? [MANAGED_DIR[platform] ?? '/etc/claude-code'] : [...Object.values(MANAGED_DIR), '/etc/claude-code']
    for (const dir of dirs) if (await $.fs.exists(join(dir, 'managed-mcp.json'))) return true
    const mds = await $.env.get('CLAUDE_CODE_DISABLE_CLAUDE_MDS').catch(() => '')
    const reminder = await $.env.get('CLAUDE_CODE_TOTAL_TOKENS_REMINDER').catch(() => '')
    return mds === '1' && reminder === 'off'
  } catch {
    return true
  }
}

// The start's switch where Fewer's config has no `compact_tools` line: the ONE place its default
// is said. 'on' since 1.3.0 (`compact_tools = off` in Fewer's config turns it off); 'off' here
// sends every chat's start as Claude Code wrote it again, for everyone who set no word
export const COMPACT_TOOLS_DEFAULT = 'on'

// The start: Claude Code's own tool descriptions sent compact (on with Fewer's plugin unless
// `compact_tools = off` in Fewer's config: COMPACT_TOOLS_DEFAULT; only with Fewer on, never where
// the guard applies, and no more in a session once the API refused a request sent so). Every request
// of Claude Code's that carries a tool list gets the same ones, a chat's first and each later
// one, the main chat's and a helper's alike: a description that changed between two requests of
// one chat would lose its prompt cache (and, with message threads on, its thread: Claude Code
// compares the tools before it continues one). So the new text depends on a tool's name and
// description alone, and the switch is read by the first request for as long as the plugin
// runs; each later request only looks whether it was turned off since (Fewer off, `compact_tools
// = off`: from then on every request as Claude Code wrote it, one prompt-cache write a chat, until
// Claude Code starts again; turned on again, from the next session). Only a description's own text is written
// anew, in its place in the request's text: every other character goes on as it came, so
// nothing a chat holds decides how its tools are sent (while the whole request was written
// anew, a helper's third request, which held a number with 16 digits after its point, went as
// it came, its tool list whole: plugin_check.py, 2026-12-09). No tool is taken out; a tool's
// name, input schema and every other field stay as they came, as do an MCP server's tools, a
// plugin's, and every description that is not exactly one Fewer knows whole (COMPACT_FRAMES: a
// user's own setup adds lines, another Claude Code words them anew: as it came, whole, never
// half cut). Kept word for word: what asks for the user's yes; what guards the user's files,
// account and secrets; destructive commands and git; limits; what a tool returns.
//
// COMPACT_LINES: each tool's known lines (Claude Code 2.1.332) by length and hash (lineHash),
// with the line sent in its place ('': the line goes). Claude Code 2.1.332 words its tools two
// ways by the model: one way for Claude Opus 5.5, Fable 5.2, Sonnet 5.5 and Haiku 5.5 (Claude
// Code's own aliases); the other for Claude Sonnet 5, Sonnet 4.5 and Haiku 4.5, whose texts name
// the system's messages <system-reminder> (SkillsBench's runs, with Sonnet 5): both are known,
// each line sent in that model's own words
const COMPACT_LINES = {
  Agent: {
    '293:kbxf9q6ifn': '`subagent_type` selects the agent: `"fork"` forks yourself (your full conversation context, always your model: a `model` override is ignored); any other type, or none, starts a fresh agent (general-purpose by default).',
    '263:d5h107tj4r': "Reach for this for independent work to run in parallel, a side quest that shouldn't block your main thread, or an answer that means reading across several files: you keep the conclusion, not the file dumps.",
    '404:1bzi3mf0m9o': 'Brief it like the peer it is: the goal, what you have already ruled out, the files and docs worth reading, a scope explicit and narrow. That brief is the only context it will have: if you cannot write a clear one, you do not understand the task well enough to hand it off.',
    '200:uwd1r450bo': "- SendMessage with the agent's ID or name continues a spawned agent with its context intact; a new Agent call starts fresh (a `fork` inherits your context).",
    // (its lines on what a fresh agent costs, on when not to delegate and on running in the
    // background so the user can interject go word for word: they are why Claude spawns fewer)
  },
  // (Bash and ReportFindings go as they came: their lines that went shorter held where the next
  // command runs after a `cd`, that a background command is stopped at its timeout, and which
  // format to follow when the review's instructions do not ask for this tool)
  ScheduleWakeup: {
    '437:721vjwh02o': 'Do NOT schedule a short-interval wakeup to poll for background work you started — when harness-tracked work finishes, you are re-invoked automatically. Schedule a long fallback (1200s+) in case the work hangs; for external work the harness cannot track (a CI run, a deploy, a remote queue), pick a delay matched to how fast that state changes.',
    '589:us0xc5htoy': 'Pass the same /loop prompt back via `prompt` each turn; for an autonomous /loop (no user prompt), pass the literal sentinel `<<autonomous-loop-dynamic>>` instead (never `<<autonomous-loop>>`: that one is for CronCreate). To end the loop, call this tool with `stop: true` and no other field: the loop ends immediately and no further wakeups fire.',
    '461:18o8k4mdl8c': "Set `noop: true` if you checked and nothing changed, `noop: false` if something happened worth keeping (a file edited, a message posted, a finding); omit it when stopping. Consecutive `noop: true` ticks are collapsed in the user's terminal view and tracked as a streak.",
    '228:yahdhnqycp': 'The prompt cache lasts 5 minutes here: sleeping past 300 seconds, the next wake-up reads your full conversation context uncached (slower and more expensive).',
    '166:153ralktgd6': "- **60s–270s**: the cache stays warm. Right for polling external state the harness can't notify you about.",
    '254:55a3lv01ut': "- **300s–3600s**: pay the cache miss. Right when there's no point checking sooner, or as the long fallback when something else is the wake signal.",
    '289:er1fshga0y': "**Don't pick 300s**: you pay the cache miss without amortizing it. Drop to 270s (stay in cache) or commit to 1200s+. Don't think in round-number minutes — think in cache windows.",
    '216:1ngq1faqabt': 'For idle ticks with no specific signal to watch, default to **1200s–1800s**; the user can always interrupt if they need you sooner.',
    // (the line on what you are waiting for, a CI run of ~8 minutes polled at 270s, goes word for word)
    '70:dpoaopudwb': 'The runtime clamps to [60, 3600].',
    '251:plqvi08wtx': 'One short, specific sentence on what you chose and why. Goes to telemetry and is shown back to the user: "watching CI run" beats "waiting."',
  },
  Skill: {
    '759:21wavpfj0dq': "A skill is a packaged set of instructions the user or project has set up for a particular kind of task. Available skills appear in a listing from the system. When the task at hand is one a listed skill covers, call this tool first — its instructions load into the turn for you to follow in place of your default approach; some skills instead run in a subagent and return the finished result. A skill that runs in the background returns only the agent's name — its result arrives later as a task notification, so don't wait on it or invoke it again in the meantime. Users may also ask for one by name (`/<name>`, or \"slash command\"); that's a request to invoke it.",
    // (the same line as Sonnet 5's text words it: "a system-reminder listing")
    '759:1b3bjy8az0k': "A skill is a packaged set of instructions the user or project has set up for a particular kind of task. Available skills appear in a system-reminder listing. When the task at hand is one a listed skill covers, call this tool first — its instructions load into the turn for you to follow in place of your default approach; some skills instead run in a subagent and return the finished result. A skill that runs in the background returns only the agent's name — its result arrives later as a task notification, so don't wait on it or invoke it again in the meantime. Users may also ask for one by name (`/<name>`, or \"slash command\"); that's a request to invoke it.",
  },
  ToolSearch: {
    '435:1aavm8hf7d9': "Deferred tools appear by name in a message from the system; until fetched, one has no parameter schema and cannot be invoked. This tool matches a query against the deferred tool list and returns the matched tools' complete JSONSchema definitions inside a <functions> block. Once a tool's schema appears in that result, it is callable exactly like any tool defined at the top of the prompt.",
    // (the same line as Sonnet 5's text words it: "in <system-reminder> messages")
    '436:21kqt9oxn2f': "Deferred tools appear by name in <system-reminder> messages; until fetched, one has no parameter schema and cannot be invoked. This tool matches a query against the deferred tool list and returns the matched tools' complete JSONSchema definitions inside a <functions> block. Once a tool's schema appears in that result, it is callable exactly like any tool defined at the top of the prompt.",
    // (its "Result format" line, what the tool returns, goes word for word)
  },
  Workflow: {
    '263:1kg0vx1mwwb': 'Execute a workflow script that orchestrates multiple subagents deterministically. Workflows run in the background — this tool returns immediately with a task ID, and a <task-notification> arrives when the workflow completes.',
    // (the example script and the line before it go: the workflow-authoring skill, which the
    // description says to load before writing a script, holds the script API and worked examples)
    '113:1z62bzaliup': '',
    '23:hghrakjdnj': '',
    '27:103o6ngp86p': '',
    '79:oeh4dycwow': '',
    '55:2ezd1nbkwu6': '',
    '3:10xpubjxjfb': '',
    '81:25sx3zodw40': '',
    '33:n8m1dio5fp': '',
    '15:x3kl8wj3qv': '',
    '95:1sjmtll9z02': '',
    '53:bm97r563v1': '',
    '117:2fbje3ec2tk': '',
    '40:3ad0j6fhjo': '',
    '6:m33eefu45x': '',
    '3:2cgybd5zwx2': '',
    '81:vz7d2ociyj': '',
    '22:8g2rrlptq3': '',
    '102:7t6ta1jh56': '',
  },
}

// COMPACT_FRAMES: each description of a tool above that Fewer knows whole (Claude Code 2.1.332,
// as each kind of chat gets it), by length and hash: only one of these is sent compact. Each
// tool's first ones are the texts of Opus 5.5 and its kind, the ones after them Sonnet 5's and
// its kind's (ScheduleWakeup's is the same for both). In Sonnet 5's Agent text only the line on
// `subagent_type` is sent shorter: its lines on running in the background, on not racing an
// agent's result and its examples go word for word
const COMPACT_FRAMES = {
  // (a helper's SendMessage line, or the one of a chat that cannot continue one)
  Agent: ['3175:62uf2ux4ds', '3225:1dm0ol7cwrr', '8227:ylwxzur361', '8146:t1y40osq46'],
  ScheduleWakeup: ['3396:g5t3ty7rql'],
  Skill: ['1417:1ql8cfz26fu', '1417:rzma21t3sc'],
  ToolSearch: ['952:o6auscc0rj', '953:27ty00p8ewl'],
  Workflow: ['3496:pwnmhiveu6', '3480:a2plk35wnh'],
}

// A text's length and hash, as the tables above name a line or a description
function lineKey(s) {
  return `${s.length}:${lineHash(s).toString(36)}`
}

// A line's hash (cyrb53: 53 bits, the same on every machine)
function lineHash(s) {
  let h1 = 0xdeadbeef
  let h2 = 0x41c6ce57
  for (let i = 0; i < s.length; i++) {
    const ch = s.charCodeAt(i)
    h1 = Math.imul(h1 ^ ch, 2654435761)
    h2 = Math.imul(h2 ^ ch, 1597334677)
  }
  h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909)
  h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909)
  return 4294967296 * (2097151 & h2) + (h1 >>> 0)
}

// A tool's description, compact: when it is exactly one Fewer knows whole (COMPACT_FRAMES), each
// line the table knows for that tool replaced or taken out, every other line as it came (then no
// more than one empty line in a row, none at its ends). A tool the table does not name, or any
// other description: the description itself, untouched
export function compactDescription(name, description) {
  if (typeof name !== 'string' || typeof description !== 'string' || !Object.hasOwn(COMPACT_LINES, name)) return description
  if (!(COMPACT_FRAMES[name] ?? []).includes(lineKey(description))) return description
  const known = COMPACT_LINES[name]
  const lines = []
  for (const l of description.split('\n')) {
    const key = lineKey(l)
    if (!Object.hasOwn(known, key)) lines.push(l)
    else if (known[key]) lines.push(known[key])
  }
  return lines.join('\n').replace(/\n{3,}/g, '\n\n').trim()
}

// JSON text read in place, no value built. The index after the text in double quotes that
// starts at s[i] (its closing quote: the first with an even count of backslashes before it); -1
// when it does not close
function textEnd(s, i) {
  for (let j = s.indexOf('"', i + 1); j >= 0; j = s.indexOf('"', j + 1)) {
    let b = j
    while (s[b - 1] === '\\') b--
    if ((j - b) % 2 === 0) return j + 1
  }
  return -1
}

function pastSpace(s, i) {
  while (s[i] === ' ' || s[i] === '\n' || s[i] === '\r' || s[i] === '\t') i++
  return i
}

// The index after the JSON value that starts at s[i]: a text's closing quote, an object's or an
// array's closing bracket (the texts inside it stepped over), the last character of a number or
// a word; -1 when it has no end
function valueEnd(s, i) {
  if (s[i] === '"') return textEnd(s, i)
  if (s[i] !== '{' && s[i] !== '[') {
    let j = i
    while (j < s.length && !',]} \n\r\t'.includes(s[j])) j++
    return j > i ? j : -1
  }
  let depth = 0
  for (let j = i; j < s.length; j++) {
    const c = s[j]
    if (c === '"') {
      j = textEnd(s, j) - 1
      if (j < 0) return -1
    } else if (c === '{' || c === '[') depth++
    else if ((c === '}' || c === ']') && --depth === 0) return j + 1
  }
  return -1
}

// Each member of the object or the array that starts at s[i], given to `each(key, start, end)`:
// its key as JSON.parse reads it (in an array: its place) and where its value's text starts and
// ends. The index after the closing bracket; -1 when s[i] starts neither, or it does not read
function members(s, i, each) {
  const close = s[i] === '{' ? '}' : s[i] === '[' ? ']' : ''
  if (!close) return -1
  let j = pastSpace(s, i + 1)
  if (s[j] === close) return j + 1
  for (let n = 0; ; n++) {
    let key = n
    if (close === '}') {
      const k = s[j] === '"' ? textEnd(s, j) : -1
      if (k < 0) return -1
      key = JSON.parse(s.slice(j, k))
      j = pastSpace(s, k)
      if (s[j] !== ':') return -1
      j = pastSpace(s, j + 1)
    }
    const end = valueEnd(s, j)
    if (end < 0) return -1
    each(key, j, end)
    j = pastSpace(s, end)
    if (s[j] === close) return j + 1
    if (s[j] !== ',') return -1
    j = pastSpace(s, j + 1)
  }
}

// A model request with its tools' descriptions compact; `e` itself when there is nothing to
// change: not a POST to the messages API, a body that does not read as a JSON object, no tool
// list, no line the table knows. The body is its own text with each new description written in
// the old one's place: not a character of the rest changes (the messages, a schema, a number
// JavaScript cannot hold exactly), and nothing but the tool list decides whether it changes.
// `unknown` (an array, when given): each tool the table names whose description is not one Fewer
// knows whole, as `NAME (N characters)`, which went as it came
export function withCompactTools(e, unknown) {
  const init = e?.init ?? {}
  if (typeof init.body !== 'string' || String(init.method ?? 'POST').toUpperCase() !== 'POST' || !messagesUrl(e.url)) return e
  const text = init.body
  try {
    // (the body's last "tools" key, and a tool's last "name" and "description": the ones
    // JSON.parse reads where a key is written twice)
    let list = -1
    const root = pastSpace(text, 0)
    const end = members(text, root, (key, at) => {
      if (key === 'tools') list = at
    })
    if (text[root] !== '{' || end < 0 || pastSpace(text, end) !== text.length || text[list] !== '[') return e
    const anew = []
    const read = members(text, list, (_, at) => {
      let name
      let where = null
      const tool = members(text, at, (key, from, to) => {
        if (key === 'name') name = text[from] === '"' ? JSON.parse(text.slice(from, to)) : undefined
        if (key === 'description') where = text[from] === '"' ? [from, to] : null
      })
      // (not an object, a name that is no text, no description that is one: as it came)
      if (text[at] !== '{' || tool < 0 || typeof name !== 'string' || !where) return
      const description = JSON.parse(text.slice(where[0], where[1]))
      // (Agent's description with the agent types' list at its end, describedWithList: Claude
      // Code's own words compact as ever, the list after them as it was; any other: `own` is it)
      const [own, list] = listApart(name, description)
      if (Array.isArray(unknown) && Object.hasOwn(COMPACT_LINES, name) && !(COMPACT_FRAMES[name] ?? []).includes(lineKey(own))) unknown.push(`${name} (${own.length} characters)`)
      const short = compactDescription(name, own)
      const compact = !list ? short : short === own ? description : describedWithList(short, list)
      if (compact !== description) anew.push([where[0], where[1], JSON.stringify(compact)])
    })
    if (read < 0 || anew.length === 0) return e
    let body = ''
    let from = 0
    for (const [start, stop, written] of anew) {
      body += text.slice(from, start) + written
      from = stop
    }
    return { ...e, init: { ...init, body: body + text.slice(from) } }
  } catch {
    return e
  }
}

// Whether the start is compact by Fewer's config (with Fewer on: `compact_tools = on` or `off`,
// and with no word COMPACT_TOOLS_DEFAULT; a # note after the word left out)
export function compactToolsSwitchOn(cfg) {
  const word = setting(cfg, 'compact_tools').split('#')[0].trim().toLowerCase()
  return stateOf(cfg) === 'on' && (word || COMPACT_TOOLS_DEFAULT) === 'on'
}

// Agent by name only (1.3; off unless `defer_tools = on` in Fewer's config: being measured,
// DEFER_TOOLS_DEFAULT). Claude Code's own tool.describe hook answers isDeferred: true for it, so
// Claude Code itself sends the tool's name alone until the model loads it (ToolSearch
// `select:Agent`), keeps that for the chat, a helper's chat too, and sends every tool whole
// wherever its tool search is off: no tool is removed and no request is edited. It stays whole
// where the person's chats of the last 30 days called it (Fewer's install writes the others into
// its config, DEFER_LINE: no line, none goes by name; a main chat's call since: DEFER_CALLED), and
// in a chat whose first message asks for helpers (asksForHelpers). Workflow stays whole: its own
// description says to call it only when the person asked for it, and Claude Code runs a call of a
// tool not loaded, so its words are never hidden. Fewer off, the guard, an unknown word: nothing
// changes. Decided once a chat (again after /clear and /resume: chatOver), when Claude Code first
// asks: a new chat by its first message (prompt.submit's; a slash command's line is none; asked
// before it, as /context asks: whole), a resumed chat as it started (startedByName), so each of
// its requests stays as it was. The first request's note of deferred tools is made before the hook
// is asked, so Fewer puts the name into the chat's first note, in Claude Code's own form
// (deferredNote), and leaves out Claude Code's own later note that names it again.
export const DEFER_TOOLS = ['Agent']
export const DEFER_TOOLS_DEFAULT = 'off'
const DEFER_LINE = 'savers.defer'
// (in Fewer's folder: a tool of DEFER_TOOLS and when a main chat last called it, in ms, a line)
const DEFER_CALLED = 'defer-called'
const CALLED_DAYS = 30

// Whether the two may go by name (with Fewer on: `defer_tools = on`; an unknown word is off)
export function deferToolsSwitchOn(cfg) {
  const word = setting(cfg, 'defer_tools').split('#')[0].trim().toLowerCase()
  return stateOf(cfg) === 'on' && (word || DEFER_TOOLS_DEFAULT) === 'on'
}

// Whether a chat's first message asks for helpers: helper, subagent, workflow, multi-agent or
// Explore (the agent type, as written; explore agent), the Agent (or Task) tool, agents spawned,
// fanned out, delegated to, or several of them at once; never the bare word agent
export function asksForHelpers(text) {
  const t = String(text ?? '')
  return /\b(?:helpers?|sub-?agents?|workflows?|multi-?agents?|explore agents?|(?:agent|task) tool)\b/i.test(t) || /\bExplore\b/.test(t)
    || /\b(?:spawn|spin up|launch|fan(?:ning)? out|dispatch|delegate|orchestrate)\b[^.?!\n]{0,30}\bagents?\b/i.test(t)
    || /\b(?:parallel|several|multiple|many|\d+|two|three|four|five|six|eight|ten) agents\b/i.test(t) || /\bagents (?:in parallel|at once|at the same time)\b/i.test(t)
}

// The tools that go by name in a chat, by Fewer's config, the chat's first message and the tools
// a main chat called lately (calledLately)
export function toolsByName(cfg, first, called = []) {
  if (!deferToolsSwitchOn(cfg) || asksForHelpers(first)) return []
  const line = setting(cfg, DEFER_LINE).split('#')[0]
  return DEFER_TOOLS.filter((n) => line.split(',').some((w) => w.trim() === n) && !called.includes(n))
}

// The tools of DEFER_TOOLS a main chat called in the last CALLED_DAYS days, by Fewer's note of
// them (DEFER_CALLED, as read), `now` in ms
export function calledLately(text, now) {
  const since = now - CALLED_DAYS * 86_400_000
  return String(text ?? '').split('\n').map((l) => l.trim().split(/\s+/)).filter(([n, at]) => DEFER_TOOLS.includes(n) && Number(at) >= since).map(([n]) => n)
}

// That note with `name` called at `now` (its line, if any, replaced)
export function calledNoted(text, name, now) {
  const kept = String(text ?? '').split('\n').filter((l) => l.trim() !== '' && l.trim().split(/\s+/)[0] !== name)
  return [...kept, `${name} ${now}`].join('\n') + '\n'
}

// How a chat its transcript holds (as read) began: null where it has had no reply yet (a new
// chat); else the tools of DEFER_TOOLS its first request left out, as Claude Code's record of that
// request's tools (an attachment of type prompt_snapshot) says, with ToolSearch among them; none
// where there is no such record (an older Claude Code's chat)
export function startedByName(transcript) {
  const text = String(transcript ?? '')
  let replied = false
  for (let at = 0; at < text.length; ) {
    const end = text.indexOf('\n', at)
    const line = text.slice(at, end < 0 ? text.length : end)
    at = end < 0 ? text.length : end + 1
    if (!line.includes('"prompt_snapshot"') && !line.includes('"type":"assistant"')) continue
    let r
    try {
      r = JSON.parse(line)
    } catch {
      continue
    }
    if (r?.type === 'assistant') replied = true
    const tools = r?.type === 'attachment' && r.attachment?.type === 'prompt_snapshot' ? r.attachment.tools : null
    if (!Array.isArray(tools)) continue
    const names = tools.map((t) => t?.name)
    return names.includes('ToolSearch') ? DEFER_TOOLS.filter((n) => !names.includes(n)) : []
  }
  return replied ? [] : null
}

// A record of a slash command's (its line, its output) as a transcript holds it
const COMMAND_RECORD = /^\s*<(?:command-name|command-message|command-args|local-command-[\w-]+|bash-[\w-]+)>/

// A chat's first message as its transcript holds it: the text of its first record of the
// person's (not a meta one, not a tool's result, not a slash command's); null where there is none
export function firstMessageOf(transcript) {
  const text = String(transcript ?? '')
  for (let at = 0; at < text.length; ) {
    const end = text.indexOf('\n', at)
    const line = text.slice(at, end < 0 ? text.length : end)
    at = end < 0 ? text.length : end + 1
    if (!line.includes('"type":"user"')) continue
    let r
    try {
      r = JSON.parse(line)
    } catch {
      continue
    }
    const c = r?.message?.content
    if (r?.type !== 'user' || r.isMeta || r.message?.role !== 'user') continue
    if (typeof c === 'string') {
      if (COMMAND_RECORD.test(c)) continue
      return c
    }
    if (!Array.isArray(c) || c.some((b) => b?.type === 'tool_result')) continue
    const said = c.filter((b) => b?.type === 'text').map((b) => b.text).join('\n')
    if (COMMAND_RECORD.test(said)) continue
    return said
  }
  return null
}

// Claude Code's note of deferred tools, as its prompt.attachment hook hands it (one name a line)
const DEFERRED_NOTE = /^(The following deferred tools are now available via ToolSearch\.[^\n]*)\n([\w.-]+(?:\n[\w.-]+)*)$/

// A main chat's note of deferred tools (`text`), with `names` going by name and `tools` the ones
// the session has; `added`, the names Fewer put into the chat's first note; `first`, whether this
// is the chat's first note. The first note (none of `names` in it): those of them the session has
// and it does not name put in, each in its sorted place, as Claude Code writes the list. A later
// note of Claude Code's own that names only those added: left out (text null). Any other, a later
// one of other tools among them: as it came. Returns { text, added }
export function deferredNote(text, names, tools, added, first = true) {
  const m = DEFERRED_NOTE.exec(typeof text === 'string' ? text : '')
  if (!m || names.length === 0) return { text, added }
  const listed = m[2].split('\n')
  if (added.length > 0 && listed.every((n) => added.includes(n))) return { text: null, added }
  if (!first || listed.some((n) => names.includes(n))) return { text, added }
  const more = names.filter((n) => tools.includes(n))
  if (more.length === 0) return { text, added: [] }
  const all = [...listed]
  for (const n of more) {
    const i = all.findIndex((x) => x > n)
    all.splice(i < 0 ? all.length : i, 0, n)
  }
  return { text: `${m[1]}\n${all.join('\n')}`, added: more }
}

// The agent types' list rides with the Agent tool (1.3; in a chat where Agent goes by name only,
// by lane TD's own answer for the chat, toolsByNameNow: never a second judgement; off with
// `defer_list = off`, DEFER_LIST_DEFAULT). In every chat's first message Claude Code lists the
// agent types for the Agent tool (its attachment agent_listing_delta: 1,600 to 2,200 characters,
// read again at every request), which there describes a tool the model has not loaded. So the
// prompt.attachment hook leaves that listing out ({ text: null }: Claude Code sends the message
// without it), and the tool.describe hook answers Agent's description with the same listing at
// its end, word for word, a blank line between: the model reads the types the moment it loads
// Agent (ToolSearch `select:Agent`), the same characters in every request after. Only a listing
// Fewer knows moves (listKnown): one that names any other type (a person's or a project's own
// agent, a plugin's), or one of Claude Code's own types in other words than Claude Code's (a
// person's own agent by that name, which takes the type's place), stays in the first message,
// whole. A helper's chat gets no listing from
// Claude Code where Agent goes by name (measured, 2.1.332): nothing moves there, and a helper
// that loads Agent reads the list in its description. The place is the chat's: decided at its
// first listing (Claude Code asks for it before it asks for Agent's description), asked again
// after a compaction and answered the same (the same types in another model's words too, after
// /model: sameList). A chat that had a reply before this process (a resumed one, a fork) keeps
// the list where it began with it, whatever the switches say today: out of its messages only
// where its transcript shows that it began by name and that no message Claude Code sent carried
// the listing (listRode), and the listing names the types its first one named (listBegun), each
// known; with no such record (a fork's transcript is not written yet, and
// Claude Code sends a resumed chat's tools as that chat had them, whatever the hook answers) the
// listing stays in its message. A later listing (an agent added since: "New agent types are now
// available ...") goes as Claude Code wrote it.
export const DEFER_LIST_DEFAULT = 'on'
const LIST_TOOL = 'Agent'
const LIST_HEAD = 'Available agent types for the Agent tool:'
// (Claude Code's own agent types, each by its line in the listing as Claude Code 2.1.332 words
// it, lineKey: Explore's by the model; and the four Fewer's install writes)
const LIST_OWN = {
  claude: ['132:rf82dhnwoj'],
  Explore: ['746:9no6w5lsgf', '539:n2t5mm8nc4'],
  'general-purpose': ['309:25rrfzw3m31'],
  Plan: ['364:2t4y6fkmen'],
  'statusline-setup': ['111:15kibwj68c9'],
}
const LIST_FEWER = ['fewer-lean', 'fewer-lean-workflow', 'fewer-worker', 'fewer-flow']
export const LIST_TYPES = [...Object.keys(LIST_OWN), ...LIST_FEWER]
// (the models whose requests Claude Code sends with its tool search, measured with 2.1.332: an
// older one, claude-3-7-sonnet, gets every tool whole; a provider's own name for a model is not
// among them)
const LIST_MODELS = /^claude-(?:sonnet|opus|haiku|fable)-(?:[5-9]|4-5)(?![0-9])/

// Whether the list may ride with Agent (with `defer_tools = on`: unless `defer_list` says another
// word than on)
export function deferListSwitchOn(cfg) {
  const word = setting(cfg, 'defer_list').split('#')[0].trim().toLowerCase()
  return deferToolsSwitchOn(cfg) && (word || DEFER_LIST_DEFAULT) === 'on'
}

// The agent types a chat's first listing names, as Claude Code's prompt.attachment hook hands it:
// its header, a line `- TYPE: ...` for each type, then nothing or a blank line and Claude Code's
// own closing words (no line of a list among them). null for any other text (a later listing of
// new types, another form)
export function listedTypes(text) {
  const lines = typeof text === 'string' ? text.split('\n') : []
  if (lines[0] !== LIST_HEAD) return null
  const types = []
  let at = 1
  for (; at < lines.length && lines[at].startsWith('- '); at++) {
    const m = /^- (\S+): /.exec(lines[at])
    if (!m) return null
    types.push(m[1])
  }
  const rest = lines.slice(at)
  if (types.length === 0 || (rest.length > 0 && (rest[0] !== '' || rest.some((l) => /^\s*[-*]\s/.test(l))))) return null
  return types
}

// Whether a first listing is one Fewer knows: every type it names is one of LIST_TYPES, each of
// Claude Code's own in Claude Code's own words
export function listKnown(text) {
  const types = listedTypes(text)
  return types !== null && types.every((t) => LIST_TYPES.includes(t)) && listReworded(text).length === 0
}

// The types of Claude Code's own that a first listing names in other words than Claude Code's
// (LIST_OWN): a person's, a project's or a plugin's own agent that took the type's name
export function listReworded(text) {
  if (listedTypes(text) === null) return []
  const out = []
  for (const line of text.split('\n')) {
    const name = /^- (\S+): /.exec(line)?.[1]
    if (name !== undefined && Object.hasOwn(LIST_OWN, name) && !LIST_OWN[name].includes(lineKey(line))) out.push(name)
  }
  return out
}

// Whether a first listing asked again (`text`) is the one that rides (`first`) in another model's
// words: the same types in the same order, each line Claude Code's own or Fewer's (the model
// changed in the middle of the chat: Claude Code words Explore's line by the model)
export function sameList(text, first) {
  const a = listedTypes(text)
  const b = listedTypes(first)
  return a !== null && b !== null && a.length === b.length && a.every((t, i) => t === b[i]) && listKnown(text)
}

// Whether the list rode in the chat a transcript holds (as read): Claude Code's record of the
// messages it sent (api-request-blob) is there, and none of them carried a first listing. With
// no such record (an older Claude Code's chat, a transcript not written yet): not known, so no
export function listRode(transcript) {
  const text = String(transcript ?? '')
  let sent = 0
  for (let at = 0; at < text.length; ) {
    const end = text.indexOf('\n', at)
    const line = text.slice(at, end < 0 ? text.length : end)
    at = end < 0 ? text.length : end + 1
    if (!line.includes('"api-request-blob"')) continue
    try {
      if (JSON.parse(line)?.type !== 'api-request-blob') continue
    } catch {
      continue
    }
    if (line.includes(LIST_HEAD)) return false
    sent++
  }
  return sent > 0
}

// The types of the first listing of the chat a transcript holds (as read), by Claude Code's own
// record of that attachment (agent_listing_delta: its addedTypes); null where there is none
export function listBegun(transcript) {
  const text = String(transcript ?? '')
  for (let at = 0; at < text.length; ) {
    const end = text.indexOf('\n', at)
    const line = text.slice(at, end < 0 ? text.length : end)
    at = end < 0 ? text.length : end + 1
    if (!line.includes('"agent_listing_delta"')) continue
    let r
    try {
      r = JSON.parse(line)
    } catch {
      continue
    }
    if (r?.type !== 'attachment' || r.attachment?.type !== 'agent_listing_delta') continue
    const types = r.attachment.addedTypes
    return Array.isArray(types) && types.length > 0 && types.every((t) => typeof t === 'string') && r.attachment.isInitial !== false ? types : null
  }
  return null
}

// Whether the chat had a reply before this message, by Claude Code's own list of its messages (a
// chat resumed as a fork has them before its transcript holds them); not known: yes
async function hadReply($) {
  try {
    const rows = await $.session.messages()
    return !Array.isArray(rows) || rows.some((r) => r?.role === 'assistant')
  } catch {
    return true
  }
}

// Whether a request of the chat a transcript holds (as read) carried a first listing in a
// message, by Claude Code's record of the messages it sent (api-request-blob): a chat begun
// before the list could ride, or with `defer_list = off`
export function listSent(transcript) {
  const text = String(transcript ?? '')
  for (let at = 0; at < text.length; ) {
    const end = text.indexOf('\n', at)
    const line = text.slice(at, end < 0 ? text.length : end)
    at = end < 0 ? text.length : end + 1
    if (!line.includes('"api-request-blob"') || !line.includes(LIST_HEAD)) continue
    try {
      if (JSON.parse(line)?.type === 'api-request-blob') return true
    } catch {}
  }
  return false
}

// Whether Claude Code's tool search is surely on for a chat's requests: ToolSearch among the
// session's tools (`tools`, their names), ENABLE_TOOL_SEARCH (`mode`) not set or true, and a
// model (`model`, the session's) Claude Code sends with it (LIST_MODELS). With `auto` Claude Code
// decides request by request and sends every tool whole below its threshold (measured, 2.1.332),
// with false it has no ToolSearch, and an older model's requests go without it: there Agent goes
// whole and nothing moves. (Not known before a request is sent: an endpoint that refuses
// deferred tools. Claude Code then sends the request again with every tool whole, and the list
// stands at the end of whole Agent's description: the same words, in one place.)
export function toolSearchSure(tools, mode, model) {
  const word = String(mode ?? '').trim().toLowerCase()
  return Array.isArray(tools) && tools.includes('ToolSearch') && (word === '' || word === 'true') && LIST_MODELS.test(String(model ?? ''))
}

// Whether a chat's first listing (`text`) rides with Agent, in a chat where Agent goes by name:
// the switch on (and tool search surely on), a listing Fewer knows, not a resumed chat whose
// first message carried it
// (`sent`), and Agent's description not answered without it already (`described`: null while
// not asked in this chat, else the listing it ends with, '' for none)
export function listRides(text, on, sent, described) {
  return on && !sent && listKnown(text) && (described === null || described === text)
}

// Agent's description with the listing at its end
export function describedWithList(description, list) {
  return `${description}\n\n${list}`
}

// A tool's description apart from the listing at its end, [description, list]: Agent's, where a
// first listing stands after a blank line (describedWithList); any other, [description, '']
export function listApart(name, description) {
  if (name !== LIST_TOOL || typeof description !== 'string') return [description, '']
  const at = description.lastIndexOf(`\n\n${LIST_HEAD}\n`)
  if (at < 0 || listedTypes(description.slice(at + 2)) === null) return [description, '']
  return [description.slice(0, at), description.slice(at + 2)]
}

// The chat's first message as prompt.submit gave it; the tools going by name in the chat (a
// promise, decided once a chat); whether the chat's first note of deferred tools was seen, and the
// names Fewer put into it; the list's switch, whether the chat's first message carried the
// listing before, and where a resumed chat's list was (null: its transcript holds no reply; the
// types its first listing named: it rode; false: in its message, or not known) (all three read
// with the promise); the chat's
// first listing and whether it rides with Agent ({ text, moved }); the listing Agent's
// description was answered with in this chat
let firstPrompt = null
let byName = null
let noteSeen = false
let noteAdded = []
let listOn = false
let listWas = false
let listBegan = null
let listFirst = null
let listDescribed = null

// A new chat (/clear, Fewer's own fresh chat, /resume): decided of its own, with the config as it
// is then
function chatOver() {
  firstPrompt = null
  byName = null
  noteSeen = false
  noteAdded = []
  listOn = false
  listWas = false
  listBegan = null
  listFirst = null
  listDescribed = null
}

function toolsByNameNow($) {
  if (!byName) {
    byName = (async () => {
      try {
        if (!system) system = (await $.session.info().catch(() => ({})))?.platform ?? ''
        const dir = await store($)
        const file = dir ? join(dir, 'config') : ''
        if (!file || !(await $.fs.exists(file))) return []
        const cfg = await $.fs.read(file)
        if (!deferToolsSwitchOn(cfg) || (await guarded($, system))) return []
        const transcript = (await $.session.info().catch(() => null))?.transcriptPath
        const kept = typeof transcript === 'string' && transcript !== '' && (await $.fs.exists(transcript).catch(() => false))
        const text = kept ? await $.fs.read(transcript) : ''
        // (the agent types' list: its own switch, and a resumed chat's listing where it was)
        listOn = deferListSwitchOn(cfg)
        listWas = listSent(text)
        // (a resumed chat: as it began)
        const started = startedByName(text)
        listBegan = started === null ? null : started.includes(LIST_TOOL) && listRode(text) ? (listBegun(text) ?? false) : false
        if (started !== null) return started
        const first = firstMessageOf(text) ?? firstPrompt
        const calls = join(dir, DEFER_CALLED)
        const called = (await $.fs.exists(calls).catch(() => false)) ? calledLately(await $.fs.read(calls), Number(await $.clock.now().catch(() => Date.now()))) : []
        const names = first === null ? [] : toolsByName(cfg, first, called)
        if (names.length === 0) await logNote($, 'by name only: none in this chat')
        return names
      } catch {
        return []
      }
    })()
  }
  return byName
}

// A main chat's call of a tool of DEFER_TOOLS, noted while the switch is on (DEFER_CALLED): the
// tool whole from the next chat on, until CALLED_DAYS days pass without a call
async function deferCalled($, name) {
  if (!system) system = (await $.session.info().catch(() => ({})))?.platform ?? ''
  const dir = await store($)
  const file = dir ? join(dir, 'config') : ''
  if (!file || !(await $.fs.exists(file)) || !deferToolsSwitchOn(await $.fs.read(file)) || (await guarded($, system))) return
  const calls = join(dir, DEFER_CALLED)
  const was = (await $.fs.exists(calls)) ? await $.fs.read(calls) : ''
  await $.fs.write(calls, calledNoted(was, name, Number(await $.clock.now().catch(() => Date.now()))))
}

// The switch as the first request found it (a promise, asked for once: session.start reads its
// own switches too late for a chat's first request: '' where the start is sent compact, else
// startOffNote's note, logged once: compactOffNoted); whether the API refused a request sent
// compact (none sent so again this session); whose compact requests were noted
let compactToolsOn = null
let compactOffNoted = false
let compactRefused = false
const compactNoted = new Set()
// (turned off in Fewer's config since the first request: Fewer off or `compact_tools = off`)
let compactOff = false
// (the tools whose description went whole because Fewer did not know it, noted once a session)
const compactUnknownNoted = new Set()

// The plugin's note on the tools of a request whose description it sent whole because it is not
// one this version knows (withCompactTools' `unknown`), each tool once a session (`noted`, the
// names said before, gets the new ones); '' when there is no new one. A start that is not
// shortened says why, never silent
export function unknownStartNote(unknown, noted) {
  const fresh = (unknown ?? []).filter((u) => !noted.has(u.split(' ')[0]))
  if (fresh.length === 0) return ''
  for (const u of fresh) noted.add(u.split(' ')[0])
  return `the start: not shortened, sent whole as Claude Code wrote it (not one this version of Fewer knows): the description of ${fresh.join(', the description of ')}`
}

// Whether the start is still on by Fewer's config, looked at with each request while it is on:
// Fewer off, `compact_tools = off` or no config any more, off; a read that fails, on, as it was
async function compactStillOn($) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file))) return false
    return compactToolsSwitchOn(await $.fs.read(file))
  } catch {
    return true
  }
}

// The plugin's note on a session whose start goes as Claude Code wrote it from its first request,
// by Fewer's config as that request found it (`cfg`, null where there is none) and whether the
// session is guarded (asked only with the switch on); '' where the start is sent compact. A
// start that is not shortened says why, never silent
const START_OFF = "the start: Claude Code's own tool descriptions go as it wrote them this session: "
export function startOffNote(cfg, isGuarded) {
  const why = cfg === null || cfg === undefined ? "Fewer's config is not there"
    : stateOf(cfg) !== 'on' ? 'Fewer is not on'
    : !compactToolsSwitchOn(cfg) ? "compact_tools = off in Fewer's config"
    : isGuarded ? 'guarded (managed settings or a managed MCP file on this machine, or a session Fewer started)'
    : ''
  return why ? START_OFF + why : ''
}

async function compactToolsRead($) {
  try {
    // (the first request may come before session.start has named the system)
    if (!system) system = (await $.session.info().catch(() => ({})))?.platform ?? ''
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    const cfg = file && (await $.fs.exists(file)) ? await $.fs.read(file) : null
    return startOffNote(cfg, compactToolsSwitchOn(cfg) && (await guarded($, system)))
  } catch {
    return START_OFF + "Fewer's config could not be read"
  }
}

// A request from the http.fetch hook, as the start sends it on: Claude Code's own with the
// switch on, compact; any other, and any that fails here, as it came
async function compactStart($, e, next) {
  if (next.origin?.plugin !== 'engine') return e
  try {
    compactToolsOn ??= compactToolsRead($)
    if (compactRefused || compactOff) return e
    const off = await compactToolsOn
    if (off) {
      if (!compactOffNoted) {
        compactOffNoted = true
        await logNote($, off)
      }
      return e
    }
    // (turned off since: this request and every later one as Claude Code wrote it, until Claude
    // Code starts again; turned on again, from the next session)
    if (!(await compactStillOn($))) {
      if (!compactOff) {
        compactOff = true
        await logNote($, "the start: turned off in Fewer's config, Claude Code's own tool descriptions from this request on")
      }
      return e
    }
    const unknown = []
    const sent = withCompactTools(e, unknown)
    const agent = Object.keys(e.init?.headers ?? {}).some((h) => h.toLowerCase() === 'x-claude-code-agent-id')
    const who = agent ? 'a helper' : 'the main chat'
    if (sent !== e && !compactNoted.has(who)) {
      compactNoted.add(who)
      await logNote($, `the start: ${who}'s tool descriptions are sent compact (a request of ${e.init.body.length} characters: ${sent.init.body.length})`)
    }
    const why = unknownStartNote(unknown, compactUnknownNoted)
    if (why) await logNote($, why)
    return sent
  } catch {
    return e
  }
}

// One request through the start: `sent` (the request with its start compact, or `e` itself) on
// through `send`; refused for its body with its start compact (BODY_REFUSED), the request as
// Claude Code made it once more, and when that one is not refused the same way, the compact start
// was the cause: `at.refuse()`, and none is sent compact again this session. Any other status is
// passed back as it came, sent once (Claude Code retries on its own), and the start stays on
export async function passCompact(e, sent, send, at) {
  const r = await send(sent)
  const status = r?.value?.status
  if (sent === e || !BODY_REFUSED.includes(status)) return r
  const again = await send(e)
  if (again?.value?.status !== status) {
    at.refuse()
    at.notes?.push(`${at.what ?? 'the start: the API refused the compact tool descriptions'} (${status}), ${at.after ?? 'none sent compact again this session'}: ${String(r?.value?.text ?? '').slice(0, 300)}`)
  }
  return again
}

// One request of the http.fetch hook through the start and the first mark: `compact` (the request
// with its start compact, or `e` itself) and `sent` (`compact` with the first mark, or `compact`
// itself) on through `send`. Without the mark: passCompact, as before the mark. With it and
// refused for its body (BODY_REFUSED): once more as Claude Code wrote it, and no mark again this
// session whatever that one gets (`at.refuseMark()`), so no later request is sent twice for it.
// The compact start is not blamed for it: should the start be the cause, the next request sent
// compact is refused and passCompact finds it. So a request is sent twice at most, as with the
// start alone, and the mark's own retry comes once a session
export async function passStart(e, compact, sent, send, at) {
  if (sent === compact) return passCompact(e, compact, send, { refuse: at.refuseCompact, notes: at.notes })
  const r = await send(sent)
  const status = r?.value?.status
  if (!BODY_REFUSED.includes(status)) return r
  at.refuseMark()
  const again = await send(e)
  const same = again?.value?.status === status ? ', and refused the same way as Claude Code wrote it' : ''
  at.notes?.push(`the first mark: the API refused a request sent with it (${status}), none added again this session${same}: ${String(r?.value?.text ?? '').slice(0, 300)}`)
  return again
}

// The statuses that say a request's own body was refused: 400 (the API's answer to a body it will
// not take), 413 (too large) and 422 (cannot be processed), as a gateway set with
// ANTHROPIC_BASE_URL may answer. Not about the body, so never sent twice by the plugin and the
// start stays on: 401 and 403 (the key or a rule), 404 (the address), 408 (time), 409 (a
// conflict), 429 (a rate limit) and every 5xx (the server)
export const BODY_REFUSED = [400, 413, 422]

// The first mark: the chat's first request with one more cache mark, a copy of Claude Code's own
// last one (its type and time to live), on its last block (on with Fewer's plugin unless
// `first_mark = off` in Fewer's config; only with Fewer on, never where the guard applies, and no
// more in a session once the API refused a request sent with it: passStart). Claude Code
// 2.1.332 with its experimental betas off (CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1, as
// SlopCodeBench's harness, some gateways and providers' setups set it; W8_FACTS: that variable
// alone decides it, not stdin or the command line) marks the message's own block and sends what
// follows it in the chat's first request, its own attachment text and Fewer's read-ahead (a
// message of its own after the person's), as plain input: the second request then writes it into
// the cache. A mark on the last block writes it in the first request and the second reads it: $8
// a million tokens and $0.20 for $4 and $8 (Opus 5.5, an hour's cache). With the betas on
// (`claude -p` as Fewer's own benchmark starts it, SkillsBench, the VS Code extension) its mark is
// on that last block already, and nothing changes.
// A chat that ends after its first request would pay more (its tail written and never read), so
// the mark goes only where a second request is sure: on the chat's first request when Fewer's
// read-ahead noted its session's message as one that surely asks for a change in the project
// (FIRST_MARK_DIR in Fewer's store: hook.rs note_first_mark, ahead.rs first_mark_sure), and
// Claude Code's own mark leaves FIRST_MARK_TAIL tokens or more after it, the request has room for
// one more mark (MARKS: system, tools and messages counted) and no longer time to live follows a
// shorter one. The second request marks the same block again only when its first reply put more
// than FIRST_MARK_REACH blocks between it and Claude Code's last mark, past which the API looks
// for what the first request wrote (about 20 blocks). Every other request, a helper's and a
// workflow agent's, goes as it came; a request refused for its body (BODY_REFUSED) goes once more
// as Claude Code wrote it (passStart). Not seen from the request: a run cut short after its first
// reply (`--max-turns 1`), which pays more with the mark (`first_mark = off` for such runs)
export const FIRST_MARK_DIR = 'first-mark'
export const FIRST_MARK_TAIL = 1000
export const FIRST_MARK_REACH = 16
// What the first mark keeps while the plugin runs: whether the API refused a request sent with
// it, the guard as the first look found it, and the chats whose first request went marked, by
// session (where the mark went and what the chat held up to there)
export function firstMarkState() {
  return { refused: false, guard: null, marked: new Map() }
}
const firstMarkNow = firstMarkState()
const FIRST_MARKED_MOST = 64

// Whether the first mark is on by Fewer's config (with Fewer on: unless `first_mark = off`; a #
// note after the word left out)
export function firstMarkSwitchOn(cfg) {
  const word = setting(cfg, 'first_mark').split('#')[0].trim().toLowerCase()
  return stateOf(cfg) === 'on' && word !== 'off'
}

// The session a request names (its metadata's user_id, which Claude Code writes as JSON); '' for
// none
function sessionOf(body) {
  try {
    const id = JSON.parse(body?.metadata?.user_id ?? '')?.session_id
    return typeof id === 'string' && /^[A-Za-z0-9-]{1,100}$/.test(id) ? id : ''
  } catch {
    return ''
  }
}

// What a chat holds up to its message k, its cache marks left out and a text written as a text
// block (as the API reads it either way)
function chatKey(msgs, k) {
  const blocks = (c) => (typeof c === 'string' ? [{ type: 'text', text: c }] : Array.isArray(c) ? c.map((b) => (b && typeof b === 'object' ? (({ cache_control, ...rest }) => rest)(b) : b)) : c)
  return JSON.stringify(msgs.slice(0, k + 1).map((m) => [m?.role, blocks(m?.content)]))
}

// The time to live of a mark, longer first ('1h', else the 5 minutes)
function ttlRank(mark) {
  return mark?.ttl === '1h' ? 2 : 1
}

// A request with the first mark; undefined to send it as it came (the module's rules above, but
// the switch, the guard and the read-ahead's note: firstMark). `marked`: the chats whose first
// request went marked. What it gives: the request, its session, and for a chat's first request
// what to keep of it (`first`)
export function withFirstMark(e, marked) {
  const init = e?.init ?? {}
  if (typeof init.body !== 'string' || String(init.method ?? 'POST').toUpperCase() !== 'POST' || !messagesUrl(e.url)) return
  if (Object.keys(init.headers ?? {}).some((h) => h.toLowerCase() === 'x-claude-code-agent-id')) return
  const text = init.body
  let body
  try {
    body = JSON.parse(text)
  } catch {
    return
  }
  const msgs = body?.messages
  if (!body || typeof body !== 'object' || !Array.isArray(msgs) || msgs.length === 0 || !Array.isArray(body.tools) || body.tools.length === 0) return
  const session = sessionOf(body)
  if (!session || marksIn(body) >= MARKS) return
  // (each block of the messages in order, a text that is a message's whole content one)
  const parts = []
  msgs.forEach((m, mi) => {
    if (typeof m?.content === 'string') parts.push({ mi, block: m.content })
    else if (Array.isArray(m?.content)) for (const b of m.content) parts.push({ mi, block: b })
  })
  const marks = parts.map((p, i) => (p.block && typeof p.block === 'object' && p.block.cache_control ? i : -1)).filter((i) => i >= 0)
  const last = marks[marks.length - 1]
  const mark = parts[last]?.block?.cache_control
  if (last === undefined || !mark || typeof mark !== 'object' || Array.isArray(mark)) return
  const replies = msgs.filter((m) => m?.role === 'assistant').length
  let k
  if (replies === 0) {
    k = msgs.length - 1
  } else if (replies === 1 && marked.has(session)) {
    const was = marked.get(session)
    k = was.k
    if (msgs[k + 1]?.role !== 'assistant' || chatKey(msgs, k) !== was.key) return
  } else return
  let at = -1
  parts.forEach((p, i) => {
    if (p.mi === k) at = i
  })
  const spot = parts[at]?.block
  // (a block that takes no mark: a thinking block, an empty text, one marked already)
  const takes = typeof spot === 'string' ? spot.length > 0 : spot && typeof spot === 'object' && !['thinking', 'redacted_thinking'].includes(spot.type) && !(spot.type === 'text' && !spot.text) && !spot.cache_control
  if (at < 0 || !takes) return
  // (what follows Claude Code's mark, in characters: about 4 a token)
  let tail = 0
  if (replies === 0) {
    if (at <= last) return
    tail = parts.slice(last + 1).reduce((n, p) => n + (typeof p.block === 'string' ? p.block.length : typeof p.block?.text === 'string' ? p.block.text.length : JSON.stringify(p.block ?? '').length), 0)
    if (tail < FIRST_MARK_TAIL * 4) return
  } else if (last - at <= FIRST_MARK_REACH) return
  // (no longer time to live after a shorter one: the marks in the order the API reads them)
  const order = [...(body.tools ?? []), ...(Array.isArray(body.system) ? body.system : [])].filter((b) => b?.cache_control).map((b) => b.cache_control)
  for (const i of marks) if (i < at) order.push(parts[i].block.cache_control)
  order.push(mark)
  for (const i of marks) if (i > at) order.push(parts[i].block.cache_control)
  if (body.cache_control || order.some((m, i) => i > 0 && ttlRank(m) > ttlRank(order[i - 1]))) return
  // (the body's own text with the mark written in its place: not a character of the rest changes)
  try {
    const root = pastSpace(text, 0)
    let list = -1
    if (members(text, root, (key, from) => key === 'messages' && (list = from)) < 0 || text[list] !== '[') return
    let message = -1
    if (members(text, list, (n, from) => n === k && (message = from)) < 0 || text[message] !== '{') return
    let content = null
    if (members(text, message, (key, from, to) => key === 'content' && (content = [from, to])) < 0 || !content) return
    const markText = JSON.stringify(mark)
    let out
    if (text[content[0]] === '"') {
      out = text.slice(0, content[0]) + `[{"type":"text","text":${text.slice(content[0], content[1])},"cache_control":${markText}}]` + text.slice(content[1])
    } else {
      let block = null
      if (members(text, content[0], (n, from, to) => (block = [from, to])) < 0 || !block || text[block[0]] !== '{' || text[block[1] - 1] !== '}') return
      out = text.slice(0, block[1] - 1) + `,"cache_control":${markText}` + text.slice(block[1] - 1)
    }
    // (read back: the same request with one mark more, on that block)
    const back = JSON.parse(out)
    const got = back.messages?.[k]?.content
    const lastBlock = Array.isArray(got) ? got[got.length - 1] : undefined
    if (marksIn(back) !== marksIn(body) + 1 || JSON.stringify(lastBlock?.cache_control) !== markText) return
    return { e: { ...e, init: { ...init, body: out } }, session, first: replies === 0 ? { k, key: chatKey(msgs, k) } : undefined, tokens: Math.round(tail / 4), reach: last - at }
  } catch {
    return
  }
}

// A request from the http.fetch hook (`sent`: as the start sends it on), with the first mark
// where it goes (withFirstMark: the switch, the guard, the read-ahead's note for a chat's first
// request, which only Claude Code's own requests get); else `sent` itself
export async function firstMark($, sent, next, state = firstMarkNow) {
  if (next.origin?.plugin !== 'engine' || state.refused) return sent
  try {
    const plan = withFirstMark(sent, state.marked)
    if (!plan) return sent
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file)) || !firstMarkSwitchOn(await $.fs.read(file))) return sent
    if (!system) system = (await $.session.info().catch(() => ({})))?.platform ?? ''
    state.guard ??= guarded($, system)
    if (await state.guard) return sent
    if (plan.first) {
      if (!(await $.fs.exists(join(dir, FIRST_MARK_DIR, plan.session)))) return sent
      if (state.marked.size >= FIRST_MARKED_MOST) state.marked.delete(state.marked.keys().next().value)
      state.marked.set(plan.session, plan.first)
      await logNote($, `the first mark: the chat's first request marked on its last block (~${plan.tokens} tokens after Claude Code's own mark)`)
    } else {
      await logNote($, `the first mark: the chat's second request marked on the same block again (${plan.reach} blocks before Claude Code's last mark)`)
    }
    return plan.e
  } catch {
    return sent
  }
}

// A request on from the http.fetch hook: elephant memory's part (noted: Claude Code's requests
// seen, an agent's 1st, 10th, 20th and 40th request with its size, why one passed by as it came)
async function sendOn($, e, next) {
  if (next.origin?.plugin === 'engine' && !engineSeen) {
    engineSeen = true
    await logNote($, `elephant memory: Claude Code's requests are seen (on: ${memoryOn}, guarded: ${managed}, refused: ${refused})`)
  }
  if (next.origin?.plugin !== 'engine') return next(e)
  const agentId = Object.entries(e.init?.headers ?? {}).find(([k]) => k.toLowerCase() === 'x-claude-code-agent-id')?.[1]
  if (agentId) {
    const n = (agentRequests.get(agentId) ?? 0) + 1
    agentRequests.set(agentId, n)
    if ([1, 10, 20, 40].includes(n)) {
      const body = e.init?.body
      const size = typeof body === 'string' ? `~${Math.round(body.length / 4)} tokens` : `a body of ${body && typeof body === 'object' ? 'bytes (base64)' : typeof body}`
      await logNote($, `elephant memory: agent ${agentId}: request ${n} reached the hook (${size})`)
    }
  }
  if (!memoryOn || managed || refused) {
    // (an agent's request passed by: why, noted once for each reason)
    const why = `on: ${memoryOn}, guarded: ${managed}, refused: ${refused}`
    if (agentId && !skipsNoted.has(why)) {
      skipsNoted.add(why)
      await logNote($, `elephant memory: an agent's request passed by as it came (${why})`)
    }
    return next(e)
  }
  const info = await $.session.info().catch(() => null)
  // (what it decided, noted in plugin-log.json: an agent seen, a batch, a refusal)
  const notes = []
  const r = await passOn(e, next, {
    on: memoryOn,
    main: mainMemoryOn,
    mainAt: mainMemoryAt,
    mainBeta: mainMemoryBeta,
    thinking: mainThinking,
    thinkingRefused,
    managed,
    refused,
    engine: true,
    info,
    chats: agentChats,
    refuse: () => (refused = true),
    mainRefused,
    refuseMain: () => (mainRefused = true),
    refuseThinking: () => (thinkingRefused = true),
    notes,
    seen: agentsSeen,
  })
  for (const what of notes) await logNote($, what)
  return r
}

// One request through elephant memory: `at` holds the switch, whether the guard applies, whether
// the API refused the edit, whether the request is Claude Code's own (engine), the session's info
// (its data rules), the agents' batches and what to call when the API refuses the edit. A request
// it does not change: `next(e)` alone, as it came
export async function passOn(e, next, at) {
  const sent = at.on && !at.managed && !at.refused && at.engine ? withClearing(e, at) : undefined
  if (!sent) return next(e)
  const r = await next(sent.e)
  const status = r?.value?.status
  if (status === 400) {
    // Refused (a model without the strategy, say): the request as Claude Code made it, once more;
    // when that one goes through, the edit was the cause, and none is added again. (With deep
    // mode's old-thinking edit in it: that edit alone is left out from then on; should the
    // clearing edit be refused too, the next request finds it)
    const again = await next(e)
    if (again?.value?.status !== 400) {
      if (sent.thinking && at.refuseThinking) {
        at.refuseThinking()
        at.notes?.push(`elephant memory: the API refused the old-thinking edit (400), the main chat's thinking kept from now on this session: ${String(r?.value?.text ?? '').slice(0, 300)}`)
      } else if (sent.main && at.refuseMain) {
        // (the main chat's edit, deep mode's alone: the agents' go on as before)
        at.refuseMain()
        at.notes?.push(`elephant memory: the API refused the edit (400) in the main chat, none added to it again this session (the agents' as before): ${String(r?.value?.text ?? '').slice(0, 300)}`)
      } else {
        at.refuse()
        at.notes?.push(`elephant memory: the API refused the edit (400), none added again this session: ${String(r?.value?.text ?? '').slice(0, 300)}`)
      }
    }
    return again
  }
  if (typeof status === 'number' && status < 300) {
    sent.done()
    // (the old-thinking edit taken: said once a session)
    if (sent.thinking && at.seen && !at.seen.has('main:thinking-taken')) {
      at.seen.add('main:thinking-taken')
      at.notes?.push(`elephant memory: the main chat: the API took the old-thinking edit (status ${status})`)
    }
  }
  return r
}

// What a request is, not what it says: its method, where it goes (host and path, no query), the
// model, streamed or not, how many messages (the last one's role, and whether it holds a cache
// mark) and tools, its size, its request class and its header NAMES (a header's value can be a
// key: never noted)
export function requestShape(e) {
  const init = e?.init ?? {}
  let where
  try {
    const u = new URL(String(e?.url ?? ''))
    where = u.host + u.pathname
  } catch {
    where = String(e?.url ?? '?').split('?')[0].slice(0, 80)
  }
  const headers = Object.entries(init.headers ?? {})
  const names = headers.map(([h]) => h.toLowerCase()).sort()
  const cls = headers.find(([h]) => h.toLowerCase() === 'x-claude-code-request-class')?.[1]
  const body = init.body
  let what = typeof body === 'string' ? `${body.length} characters` : `a body of ${body == null ? 'none' : typeof body}`
  if (typeof body === 'string') {
    try {
      const b = JSON.parse(body)
      const msgs = Array.isArray(b?.messages) ? b.messages : []
      const last = msgs[msgs.length - 1]
      const marked = Array.isArray(last?.content) && last.content.some((c) => c?.cache_control)
      what += `, model ${b?.model ?? '-'}, stream ${b?.stream ?? '-'}, ${msgs.length} messages (last: ${last?.role ?? '-'}${marked ? ', marked' : ''}), ${Array.isArray(b?.tools) ? b.tools.length : 0} tools, max_tokens ${b?.max_tokens ?? '-'}`
    } catch {
      what += ', not JSON'
    }
  }
  return `${String(init.method ?? 'POST').toUpperCase()} ${where}, ${what}, class ${cls ?? '-'}, headers: ${names.join(' ')}`
}

// The request with the clearing, and what to keep once it went through; undefined to send it as
// it came. Only an agent's model request (POST .../v1/messages naming an agent: a helper, a
// workflow's agent; the main chat has fresh chats and the history librarian), with the beta, under
// no data rule the session names (HIPAA: the API's context editing is not covered), with a body
// that reads back the same. A side request that carries an agent's chat (Claude Code's last cache
// mark not on its last message) gets the batch in place alone
function withClearing(e, at) {
  const init = e.init ?? {}
  if (typeof init.body !== 'string' || String(init.method ?? 'POST').toUpperCase() !== 'POST' || !messagesUrl(e.url)) return
  // (headers that are not a plain object, a Headers, a Map or an array of pairs: none read, none
  // spread; the request as it came, a main chat's or an agent's alike, and the plugin's log says
  // so once a session, so that memory never stops without a word. Undefined: no headers)
  if (!plainHeaders(init.headers)) {
    if (at.seen && at.notes && !at.seen.has('headers')) {
      const h = init.headers
      const shape = h === null ? 'null' : Array.isArray(h) ? 'an array of pairs' : `a ${h?.constructor?.name || typeof h}`
      at.seen.add('headers')
      at.notes.push(`elephant memory: nothing added: a request's headers came as ${shape}, not a plain object: none read, each such request as it came`)
    }
    return
  }
  const headers = Object.fromEntries(Object.entries(init.headers ?? {}).map(([k, v]) => [k.toLowerCase(), String(v)]))
  const agentId = headers['x-claude-code-agent-id']
  // (the main chat too in deep mode, `main_memory = on`: observation masking for one long
  // session, as JetBrains' "The Complexity Trap" (arXiv 2508.21433) measured on SWE-bench)
  if (!agentId && (!at.main || at.mainRefused)) return
  const id = agentId ?? 'main'
  const size = Math.round(init.body.length / 4)
  // (noted once an agent: that it was seen, and why nothing is added when that is so)
  const say = (kind, what) => {
    if (!at.seen || !at.notes || at.seen.has(`${id}:${kind}`)) return
    at.seen.add(`${id}:${kind}`)
    at.notes.push(`elephant memory: ${agentId ? `agent ${id}` : 'the main chat'}: ${what}`)
  }
  say('seen', `seen (~${size} tokens a request)`)
  // (deep mode's main chat on Anthropic's own API, where Claude Code sends no context-management
  // beta, as with CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1 in SlopCodeBench's harness, and with
  // `main_memory_beta = on`, a yes of its own: the plugin adds the beta to the request that
  // carries the edit, that one alone; a 400 and none is added again this session (passOn).
  // Without that line: as it came, and once a session what to type. A helper's and a workflow
  // agent's request: as before)
  const hasBeta = (headers['anthropic-beta'] ?? '').split(',').some((b) => b.trim() === CLEAR_BETA)
  const addBeta = !hasBeta && !agentId && at.mainBeta === true && anthropicHost(e.url)
  if (!hasBeta && !addBeta)
    return say(
      'beta',
      agentId
        ? 'nothing added: no context-management beta in its requests'
        : // (the host first: elsewhere than Anthropic's own API, main_memory_beta = on adds nothing)
          !anthropicHost(e.url)
          ? `nothing added: no context-management beta in its requests, and not Anthropic's own API (${ANTHROPIC_HOST})`
          : "nothing added: Claude Code sends no context-management beta here (experimental betas off, or a model without it); main_memory_beta = on in Fewer's config has the plugin add it on Anthropic's own API",
    )
  const point = agentId ? AGENT_AT : at.mainAt ?? MAIN_AT
  if (!at.info || (Array.isArray(at.info.dataRules) && at.info.dataRules.length > 0)) return say('rules', 'nothing added: a data rule, or no session info')
  let body
  try {
    body = JSON.parse(init.body)
  } catch {
    return say('json', 'nothing added: its body is not JSON')
  }
  // (message threads on: the API keeps the chat, the request holds its newest piece only, so
  // nothing old is in it to clear, and the API refused its clearing rule there, 12-04; said once
  // an agent, as the size of such a request never reaches AGENT_AT and it said nothing)
  if (body?.thread?.type === 'continue') return say('thread', 'nothing added: message threads on (the API keeps this chat, a request holds its newest piece only; `fewer threads off` lets elephant memory work)')
  // (what it means must read back the same, not its characters: Claude Code writes some
  // characters as \u escapes, which JSON.stringify writes as themselves; the API reads the same
  // text either way. A2 on GitHub, 2026-12-04: the strict check left every agent as it came)
  const differs = !body || typeof body !== 'object' || Array.isArray(body) ? 'not an object' : sameMeaning(body, init.body)
  if (differs) return say('bytes', `nothing added: its body does not read back the same (${differs}; fields: ${body && typeof body === 'object' ? Object.keys(body).join(',') : '-'})`)
  // (on the real API Claude Code sends a chat's whole history in its first request alone, then
  // only the newest message, with no tools, and the API keeps the rest (run 47480480218,
  // 2026-12-04): nothing old is in those to clear, and the API refused its own clearing rule on
  // them, from the 2nd request (47483086575) and from the first (47484403238), 400 both times. So
  // elephant memory acts only where whole chats are sent, as against a made-up API; long helpers
  // on the real API are kept small by the handoff)
  const last = Array.isArray(body.messages) ? body.messages[body.messages.length - 1] : undefined
  const side = !Array.isArray(last?.content) || !last.content.some((b) => b?.cache_control)
  const why = {}
  // (deep mode's old thinking: the main chat's alone, until the API refused it)
  const thinking = !agentId && !at.thinkingRefused && at.thinking > 0 ? at.thinking : 0
  const plan = planClearing(body, size, at.chats, side, why, point, thinking)
  if (plan) {
    const edit = plan.body.context_management.edits.find((x) => x?.type === CLEAR)
    say('batch', `the API asked to clear old tool uses (keep ${edit?.keep?.value} of ${(edit?.trigger?.value ?? 0) + 1})`)
    if (thinking && !plan.thinking) say('thinking', `old thinking kept: its requests do not ask for thinking (${why.thinking})`)
    // (the main chat: one line each request the edit goes with, numbers only)
    if (!agentId) at.notes?.push(`elephant memory: the main chat: the edit added (~${size} tokens, point ${point}, keep ${edit?.keep?.value} of ${(edit?.trigger?.value ?? 0) + 1}, beta added: ${addBeta ? 'yes' : 'no'}${plan.thinking ? `, thinking turns kept: ${plan.thinking}` : ''})`)
  } else if (size >= point) say('none', `past ${point} tokens, no batch yet: ${why.reason ?? 'no tool uses yet'}`)
  if (!plan) return
  const sent = { ...init, body: JSON.stringify(plan.body) }
  if (addBeta) sent.headers = withBeta(init.headers)
  return { e: { ...e, init: sent }, done: plan.done, thinking: plan.thinking, main: !agentId }
}

// Why `body` written again would not read back as what `text` says ('' when it would): other
// values, or a number past what a double holds exactly (its digits named, nothing of a chat)
function sameMeaning(body, text) {
  try {
    if (JSON.stringify(JSON.parse(JSON.stringify(body))) !== JSON.stringify(JSON.parse(text))) return 'other values'
    // (a long number that a double does not hold exactly; Claude Code's tool schemas hold
    // 9007199254740991, which it does)
    const long = (text.replace(/"(?:[^"\\]|\\.)*"/g, '""').match(/\d{16,}/g) ?? []).find((d) => String(Number(d)) !== d)
    return long ? `a number of ${long.length} digits` : ''
  } catch (err) {
    return `cannot read it: ${String(err?.message ?? err).slice(0, 80)}`
  }
}

function messagesUrl(url) {
  try {
    return /\/v1\/messages$/.test(new URL(url).pathname)
  } catch {
    return false
  }
}

// The body with the clearing: the edit once a batch was cleared, and the cache mark; with what to
// keep of this conversation once the request went through. Undefined: nothing to add.
//
// Between batches each request asks the API to clear the same oldest tool uses (keep: all the
// others), their results and inputs, so what Claude reads stays the same from one request to the
// next and the cache keeps it. A new batch moves that line only at a line between two of Claude's
// messages, and only where the mark fits. Before the first batch nothing is added. From it on the
// mark sits on the last block before the first result not cleared: each request writes the chat
// up to there to the cache, and the request that clears the next batch, its mark still there,
// reads it. A side request (`side`) gets the batch in place alone: no new batch, no mark. With
// `thinking` (deep mode's `main_thinking`, the main chat's alone) and a request that asks for
// thinking, the edit that keeps that many of the newest thinking turns goes first, with it
function planClearing(body, size, chats, side, why, point = AGENT_AT, thinking = 0) {
  const msgs = body.messages
  const no = (reason) => {
    if (why) why.reason = reason
  }
  if (!Array.isArray(msgs) || !Array.isArray(body.tools) || body.tools.length === 0) return no('no messages or no tools')
  const edits = body.context_management?.edits
  if (edits !== undefined && !Array.isArray(edits)) return no('its context_management is not a list of edits')
  if ((edits ?? []).some((x) => x?.type === CLEAR)) return no("Claude Code's own clearing edit is there")
  // the tool uses in order (with their inputs' size), the message each is in, and the lines
  // between Claude's messages
  const uses = []
  const results = new Map()
  const lines = [0]
  msgs.forEach((m, mi) => {
    const blocks = Array.isArray(m?.content) ? m.content : []
    if (m?.role === 'assistant') {
      lines.push(uses.length)
      for (const b of blocks) if (TOOL_USES.includes(b?.type) && typeof b.id === 'string') uses.push({ id: b.id, mi, chars: JSON.stringify(b.input ?? {}).length })
    } else if (m?.role === 'user') {
      blocks.forEach((b, bi) => {
        if (b?.type === 'tool_result') results.set(b.tool_use_id, { mi, bi, chars: textLength(b.content) })
      })
    }
  })
  lines.push(uses.length)
  if (uses.length === 0) return
  const key = uses[0].id
  let chat = chats.get(key)
  // (a conversation that no longer holds the last one cleared, or holds fewer than AGENT_KEEP
  // tool uses after it, as after a rewind or in a side request that ends there: as new, so the
  // newest AGENT_KEEP are never cleared)
  if (!chat || chat.cleared > uses.length - AGENT_KEEP || (chat.cleared > 0 && uses[chat.cleared - 1].id !== chat.lastId)) {
    chat = { cleared: 0, lastId: '', markAt: 0 }
  }
  const out = JSON.parse(JSON.stringify(body))
  const mark = lastMark(out)
  const room = mark !== undefined && marksIn(out) < MARKS
  let { cleared, lastId, markAt } = chat
  // a new batch: the old tool uses, all but the newest AGENT_KEEP, up to a line between messages
  const upto = Math.max(...lines.filter((l) => l <= uses.length - AGENT_KEEP))
  let old = 0
  for (let i = cleared; i < upto; i++) old += (results.get(uses[i].id)?.chars ?? 0) + uses[i].chars
  // (a batch also where the request has no room for one more cache mark: Claude Code's real
  // requests on GitHub (A2, 2026-12-04) had none, and none ever began; the cache is then written
  // again from the batch line once a batch, as Claude Code's own marks find it)
  if (!side && size >= point && upto - cleared >= 2 && old / 4 >= AGENT_BATCH && (!room || markable(out.messages, uses, results, cleared))) {
    // (this request's mark stays where the batch begins: the cache holds the chat up to there)
    markAt = cleared
    cleared = upto
    lastId = uses[upto - 1].id
  }
  // no batch yet: the request as it came, and why (for the plugin's notes)
  if (cleared < 2) {
    if (why) why.reason = `old tool uses ~${Math.round(old / 4)} tokens, ${Math.max(0, upto - cleared)} to clear, ${marksIn(out)} cache marks, ${side ? 'a side request' : 'a request of its own'}`
    return
  }
  if (room && !side) {
    const at = markable(out.messages, uses, results, markAt)
    if (at && !at.cache_control) at.cache_control = { ...mark }
  }
  // (trigger: one tool use fewer than there are, so the API clears on every request; keep: all
  // but the ones cleared; their inputs too: Write's and Edit's texts)
  const edit = { type: CLEAR, trigger: { type: 'tool_uses', value: uses.length - 1 }, keep: { type: 'tool_uses', value: uses.length - cleared }, clear_tool_inputs: true }
  let list = [...(edits ?? []), edit]
  // (old thinking: first, as the API asks; Claude Code's own thinking edit, when there, with its
  // keep set, no second one)
  const think = thinking >= 1 && THINKING_ON.includes(body.thinking?.type)
  if (thinking >= 1 && !think && why) why.thinking = `thinking: ${body.thinking?.type ?? 'none'}`
  // (keep: the thinking turns after the last tool use cleared, N at least, so the thinking left
  // out moves only when a batch does, as the tool uses cleared do, and the cache holds between
  // batches; a keep of N alone moved it on every request, and the cache was written again from
  // the batch line each time)
  let kept = 0
  if (think) {
    const line = uses[cleared - 1].mi
    const after = msgs.filter((m, mi) => mi > line && m?.role === 'assistant' && Array.isArray(m.content) && m.content.some((b) => b?.type === 'thinking' || b?.type === 'redacted_thinking')).length
    kept = Math.max(thinking, after)
    const own = list.find((x) => x?.type === THINK)
    list = [{ ...(own ?? { type: THINK }), keep: { type: 'thinking_turns', value: kept } }, ...list.filter((x) => x?.type !== THINK)]
  }
  out.context_management = { ...(out.context_management ?? {}), edits: list }
  const done = () => {
    if (side) return
    chats.delete(key)
    chats.set(key, { cleared, lastId, markAt: cleared })
    while (chats.size > AGENT_CHATS) chats.delete(chats.keys().next().value)
  }
  return { body: out, done, thinking: kept }
}

// The block the cache mark goes on: the last one before the first result of the tool uses from
// `from` on, that can take a mark (not thinking, not an empty text)
function markable(msgs, uses, results, from) {
  if (from >= uses.length) return
  const kept = new Set(uses.slice(from).map((u) => u.id))
  let first
  for (const [id, r] of results) if (kept.has(id) && (!first || r.mi < first.mi || (r.mi === first.mi && r.bi < first.bi))) first = r
  if (!first) return
  for (let mi = first.mi; mi >= 0; mi--) {
    const blocks = msgs[mi]?.content
    if (!Array.isArray(blocks)) continue
    for (let bi = (mi === first.mi ? first.bi : blocks.length) - 1; bi >= 0; bi--) {
      const b = blocks[bi]
      if (b && typeof b === 'object' && !['thinking', 'redacted_thinking'].includes(b.type) && !(b.type === 'text' && !b.text)) return b
    }
  }
}

// How many cache marks the request carries (a top-level one, the system's, the tools', the
// messages')
function marksIn(body) {
  let n = body.cache_control ? 1 : 0
  for (const list of [Array.isArray(body.system) ? body.system : [], body.tools ?? [], ...(body.messages ?? []).map((m) => (Array.isArray(m?.content) ? m.content : []))]) {
    for (const b of list) if (b?.cache_control) n += 1
  }
  return n
}

// The mark Claude Code put last in the messages (the new one is the same kind: its time to live)
function lastMark(body) {
  let mark
  for (const m of body.messages ?? []) if (Array.isArray(m?.content)) for (const b of m.content) if (b?.cache_control) mark = b.cache_control
  return mark && typeof mark === 'object' ? mark : undefined
}

// A tool result's text, in characters (its text blocks; anything else counts nothing)
function textLength(content) {
  if (typeof content === 'string') return content.length
  return Array.isArray(content) ? content.reduce((n, b) => n + (b?.type === 'text' && typeof b.text === 'string' ? b.text.length : 0), 0) : 0
}

// /clear, then the message held back sent again as the person's own words; where that cannot be
// sent, it goes back into the prompt box, and the person is told
async function resend($) {
  const text = held
  watcher?.cancel()
  watcher = null
  // (busy = fresh: work still runs, and goes on through the /clear)
  const busy = busyMode === 'fresh' && working() ? { mode: 'fresh', size } : null
  if (busy) busyNow = 'fresh'
  let cleared = false
  try {
    await $.command.run({ command: 'clear' })
    if (busy) busyBefore = busy
    cleared = true
  } catch {
    // (not cleared: the message goes on in this chat)
  } finally {
    busyNow = ''
  }
  // (one fresh chat after another: the fresh chat's first request is yet to come)
  if (cleared) {
    fresh = { first: null }
    freshCount++
  }
  try {
    const sent = await $.prompt.submit({ text, asUser: true })
    // (refused, as a Stop or a host's limit refuses it: back into the box too)
    if (sent?.drop !== undefined) throw new Error(sent.drop)
    $.ui.toast('Fewer started a fresh chat for your message; where you were is carried over (fewer autoclear off: never)', { timeoutMs: 8000 })
  } catch {
    await $.prompt.fill({ text, mode: 'replace' }).catch(() => {})
    $.ui.toast('Fewer could not send your message to a fresh chat: it is back in the prompt box, send it again', { timeoutMs: 8000 })
  } finally {
    held = null
  }
}

// Fresh helpers: a stopped helper's note becomes a fresh helper's job, and its report is the
// fresh one's. The fresh helpers run one after another from here, never one inside another
// (Claude Code refuses helpers nested past 3): one that is stopped in its turn hands its note
// back to this loop
async function freshReport($, e, next) {
  const job = jobs.get(e.agentId)
  if (!stopping.has(e.agentId) || !job) return next(e)
  stopping.delete(e.agentId)
  // (stopped by the person, or failed: as it is)
  if (e.status !== 'completed') return next(e)
  // (a fresh helper stopped in its turn: its note goes back to the loop that started it)
  if (job.fresh) {
    stoppedFresh.add(e.agentId)
    return next(e)
  }
  let note = e.text
  for (let k = 1; k <= HELPER_RESTARTS; k++) {
    const prompt = job.prompt + NOTE_INTRO + note
    freshJobs.set(prompt, { ...job, restarts: k, fresh: true })
    $.ui.toast(`Fewer: a helper's chat grew long; a fresh helper goes on from its note (${k} of ${HELPER_RESTARTS})`, { timeoutMs: 6000 })
    let ran
    try {
      ran = await $.agent.call({ tool: 'Agent', input: { description: job.description, subagent_type: job.subagentType, run_in_background: false, prompt } })
    } catch (err) {
      // (a hook's refusal rejects, named "<plugin>: $.agent.call: <reason>": the reason)
      ran = { deny: String(err?.message ?? err).replace(/^[^:]*: \$\.agent\.call: /, '') }
    }
    freshJobs.delete(prompt)
    const report = reportOf(ran)
    if (report === null) {
      const why = String(ran?.deny ?? (typeof ran?.text === 'string' ? ran.text : 'no report')).slice(0, 200)
      return { text: `Fewer stopped this helper because its chat had grown long, and could not start a fresh one (${why}). The note of where it stopped:\n${note}` }
    }
    const id = ran.result?.agentId
    if (!(id && stoppedFresh.has(id))) return { text: report }
    stoppedFresh.delete(id)
    note = report
  }
  return { text: note }
}

// Helpers together: a background helper's report, `result` as the hooks beneath answered it. While
// others the same turn started still run, it is held (consumed: the main chat is not woken for
// it); the last one's carries every report held, so the main chat reads them all in one turn. A
// report with no text (its text not a string, or a hook beneath consumed it: Claude Code 2.1.332
// takes no other answer without one) closes its place in the batch all the same, and is never
// held (it goes on as it came), so the reports held for the others still reach the main chat; in
// that message it has its place, said to have come with no text, whichever order the helpers end
// in (every helper started counted and named). Nothing held by Fewer: the last goes on as it came
// (each report as it reaches the main chat: a handoff held there from before Fewer's last fresh
// chat gets its job too, withJob)
async function together($, e, result) {
  const at = batchOf.get(e.agentId)
  if (!at) return withJob($, e.agentId, result)
  batchOf.delete(e.agentId)
  const batch = batches.get(at.turn)
  if (!batch) return withJob($, e.agentId, result)
  batch.open.delete(e.agentId)
  const texted = result?.consumed === undefined && typeof result?.text === 'string'
  const mine = { id: e.agentId, description: at.description, text: texted ? result.text : '(this report came with no text)', texted }
  if (batch.open.size > 0) {
    batch.held.push(mine)
    if (!texted) return result
    return { consumed: 'Fewer holds this report until the other helpers started with it are done: they reach the main chat in one message' }
  }
  batches.delete(at.turn)
  if (!batch.held.some((h) => h.texted)) return withJob($, e.agentId, result)
  const all = [...batch.held, mine]
  for (const h of all) h.text = (await withJob($, h.id, { text: h.text })).text
  const parts = all.map((h) => `[the helper "${h.description}"]\n${h.text}`)
  // (the last one with no text: the main chat is woken for the reports held all the same)
  const base = texted ? result : Object.fromEntries(Object.entries(result ?? {}).filter(([k]) => k !== 'consumed'))
  return { ...base, text: `Fewer held the reports of the ${all.length} helpers started together, so they reach you in one message. Each report, as its helper wrote it:\n\n${parts.join('\n\n')}` }
}

// ------------------------------------------------------------------ the smaller main chat

// The smaller main chat for background helpers: how long Fewer's hook may take (milliseconds);
// the helpers whose report it may cut (shortNote), each with the folder the main chat started it
// from
const SHORT_MS = 20000
const shortFor = new Map()

// Whether Fewer's config has a switch on whose work is done by Fewer's hook on a helper's report
// (`fewer hook agent-done`): the smaller main chat (`short_report = on`), the notes kept
// (`remember = on`) or the programs kept (`learn = on`); each off unless set; with Fewer on; a #
// note after the word left out, as Fewer reads them (short_on and on in search/src/remember.rs,
// on in search/src/learn.rs)
const DONE_SWITCHES = ['short_report', 'remember', 'learn']
function agentDoneSwitchOn(cfg) {
  return stateOf(cfg) === 'on' && DONE_SWITCHES.some((key) => setting(cfg, key).split('#')[0].trim().toLowerCase() === 'on')
}

// A helper as it starts (agent.spawn's input and the id it got), noted when its report is one
// Fewer's hook is to be run on: with one of its switches on (agentDoneSwitchOn), the main chat's
// own helper in the background (a helper in the foreground has its result given to Fewer's
// PostToolUse hook by Claude Code itself), no fork, no teammate, no workflow's agent, started in
// the session's own folder (where the main chat runs `fewer notes`)
async function shortNote($, e, id) {
  if (!e.background || e.fork || e.isTeammate || e.workflow || e.parentAgentId || e.subagentType === 'fork') return
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file)) || !agentDoneSwitchOn(await $.fs.read(file))) return
    const folder = await $.session.cwd()
    if (typeof folder === 'string' && folder !== '' && (e.cwd === undefined || e.cwd === folder)) shortFor.set(id, folder)
  } catch {
    // (not noted: its report goes on as its helper wrote it)
  }
}

// A helper's report, `result` as the hooks beneath and freshReport answered it. A noted helper's
// (shortNote) that ended by itself, the report its own words: Fewer's hook is run on it as Claude
// Code runs it on a foreground helper's result (`fewer hook agent-done`, with PostToolUse's input
// for the Agent tool: the main chat's transcript, its folder, the helper's id and its text), and
// the report is the text the hook gives back: the lines whose notes Fewer's store now holds word
// for word taken out, one line with `fewer notes KEY` where the first was. As it is: a helper
// that failed or was stopped, a report Fewer or another mod wrote anew (a fresh helper's), a
// session with no transcript, or in another folder now, no fewer program, a hook that fails or
// gives nothing back (the switch off, a handoff, no note kept; `remember = on` or `learn = on`
// without `short_report = on`, whose hook keeps and says nothing). What it did is noted (logNote:
// the sizes, or why a report was left where Fewer's program should have answered; never a word
// of the report)
async function shortReport($, e, result) {
  const folder = shortFor.get(e.agentId)
  shortFor.delete(e.agentId)
  if (!folder || e.status !== 'completed' || typeof result?.text !== 'string' || result.text !== e.text) return result
  let why = 'no fewer program found'
  try {
    const transcript = (await $.session.info())?.transcriptPath
    if (!transcript || (await $.session.cwd()) !== folder) return result
    const bin = await fewerBin($)
    if (bin) {
      const input = { hook_event_name: 'PostToolUse', tool_name: 'Agent', transcript_path: transcript, cwd: folder, tool_response: { status: 'completed', agentId: e.agentId, content: [{ type: 'text', text: result.text }] } }
      const r = await $.process.run([bin, 'hook', 'agent-done'], { stdin: JSON.stringify(input), cwd: folder, timeoutMs: SHORT_MS })
      // (nothing printed: the hook's own answer for a reply it leaves as it is)
      if (r.exitCode === 0 && !r.stdout?.trim()) return result
      const text = r.exitCode === 0 ? shortAnswer(r.stdout) : undefined
      if (typeof text === 'string' && text !== '') {
        await logNote($, `the smaller main chat: a background helper's report without its kept notes (${result.text.length} characters: ${text.length})`)
        return { ...result, text }
      }
      why = r.exitCode === 0 ? 'its hook printed no result' : `its hook ended with ${r.exitCode}`
    }
  } catch (err) {
    why = String(err?.message ?? err).slice(0, 200)
  }
  await logNote($, `the smaller main chat: a background helper's report left as it is (${why})`)
  return result
}

// The report's text in what Fewer's hook printed (its updatedToolOutput: the Agent tool's result
// the plugin gave it, its one text changed); undefined where it printed no such answer
function shortAnswer(stdout) {
  try {
    return JSON.parse(stdout)?.hookSpecificOutput?.updatedToolOutput?.content?.[0]?.text
  } catch {
    return undefined
  }
}

// A workflow agent's job as Fewer's helper hook makes it (`fewer hook agent-job`: its recipe and
// the files the job names, read ahead); null where Fewer's program is not found or adds nothing
async function workflowJob($, e) {
  const bin = await fewerBin($)
  if (!bin) {
    await logNote($, 'workflow agent: no fewer program found')
    return null
  }
  // (named a workflow's agent, whatever agent type its script gave it: Fewer gives a workflow
  // agent whose job changes nothing the parts of its files when they do not fit whole)
  const call = { tool_name: 'Agent', permission_mode: e.permissionMode ?? 'default', tool_input: { description: e.description ?? '', prompt: e.prompt, subagent_type: 'workflow-subagent' } }
  // (twice at most: a busy machine may fail one call; why, noted when both fail)
  let why = ''
  for (let k = 0; k < 2; k++) {
    try {
      const r = await $.process.run([bin, 'hook', 'agent-job'], { stdin: JSON.stringify(call), cwd: e.cwd, timeoutMs: 20000 })
      if (r.exitCode !== 0 || !r.stdout?.trim()) {
        why = `exit ${r.exitCode}, ${String(r.stderr ?? '').trim().slice(0, 200) || 'no output'}`
        continue
      }
      const prompt = JSON.parse(r.stdout)?.hookSpecificOutput?.updatedInput?.prompt
      if (typeof prompt === 'string' && prompt.length > e.prompt.length) return prompt
      why = 'no longer job'
    } catch (err) {
      why = String(err?.message ?? err).slice(0, 200)
    }
  }
  await logNote($, `workflow agent: no recipe (${why})`)
  return null
}

// What the plugin could not do, the newest PLUGIN_LOG_MOST kept in Fewer's store
// (plugin-log.json): for `fewer`'s own checks and the benchmark; nothing of a chat is in it
const PLUGIN_LOG_MOST = 80
const pluginLog = []
// (deep mode's line on each main-chat request that carries the edit: past PLUGIN_LOG_MOST the
// oldest such line goes first, so it never pushes out a note said once, as a refusal)
const ROUTINE = 'elephant memory: the main chat: the edit added ('
export function keepNote(list, note) {
  list.push(note)
  while (list.length > PLUGIN_LOG_MOST) {
    const i = list.findIndex((n) => String(n?.what ?? '').startsWith(ROUTINE))
    list.splice(Math.max(0, i), 1)
  }
  return list
}
async function logNote($, what) {
  try {
    const dir = await store($)
    if (!dir) return
    const at = await $.clock.now().catch(() => 0)
    keepNote(pluginLog, { at, what })
    await $.fs.write(join(dir, 'plugin-log.json'), JSON.stringify(pluginLog, null, 1))
  } catch {
    // (a note is never worth an error)
  }
}

// The workflow card: the guide (`guide`, as Claude Code expanded it) saved in Fewer's store, and
// the card as Fewer prints it; null where Fewer's program is not found or prints no card (the
// guide is then given as it is)
async function workflowCard($, guide) {
  const bin = await fewerBin($)
  const dir = await store($).catch(() => '')
  if (!bin || !dir) return null
  try {
    await $.fs.write(join(dir, 'builtin-skills', 'workflow-authoring.md'), guide)
    const r = await $.process.run([bin, 'skill', 'workflow-authoring'], { timeoutMs: 10000 })
    const card = (r.stdout ?? '').trim()
    return r.exitCode === 0 && card.startsWith("Fewer's card") ? card : null
  } catch {
    return null
  }
}

// Fewer's program: where its install put it (its config's install.bin, FEWER_BIN_DIR, ~/.local/bin)
// or on PATH, the first that answers `--version`; looked for once a session
let found = null
// (looked for again after a miss, FIND_TRIES times at most: a busy machine may time out one
// `--version`; agents starting together share one look)
const FIND_TRIES = 3
let misses = 0
let finding = null
async function fewerBin($) {
  if (found) return found
  if (misses >= FIND_TRIES) return ''
  if (!finding) {
    finding = findFewer($).then((prog) => {
      if (prog) found = prog
      else misses += 1
      finding = null
      return prog
    })
  }
  return finding
}

async function findFewer($) {
  const windows = system === 'windows'
  const exe = windows ? 'fewer.exe' : 'fewer'
  const dir = await store($).catch(() => '')
  const cfg = dir && (await $.fs.exists(join(dir, 'config')).catch(() => false)) ? await $.fs.read(join(dir, 'config')).catch(() => '') : ''
  const places = []
  for (const folder of [setting(cfg, 'install.bin'), await $.env.get('FEWER_BIN_DIR').catch(() => '')]) {
    if (folder && absolute(folder)) places.push(join(folder, exe))
  }
  const home = await homeFolder($).catch(() => '')
  if (home) places.push(join(home, '.local', 'bin', exe))
  places.push('fewer')
  for (const prog of [...new Set(places)]) {
    try {
      const r = await $.process.run([prog, '--version'], { timeoutMs: 10000 })
      if (r.exitCode === 0 && /^fewer \d/.test((r.stdout ?? '').trim())) return prog
    } catch {
      // (not there)
    }
  }
  return ''
}

// Whether a Read takes a text file whole: no offset or limit (exact lines), no pages, not a
// picture, PDF or notebook
function wholeFile(e) {
  return typeof e.file_path === 'string' && e.offset === undefined && e.limit === undefined && e.pages === undefined && !READ_AS_IS.test(e.file_path)
}

// A step's size, as Claude Code counts a chat's: input, cache read and cache written together
function tokensOf(usage) {
  return (usage.input_tokens ?? 0) + (usage.cache_read_input_tokens ?? 0) + (usage.cache_creation_input_tokens ?? 0)
}

// A fresh helper's report: the text of its result (Claude Code's own note of the tools it used
// left out); null where it did not run (refused, or no report)
function reportOf(ran) {
  // (refused, an error, or a helper that did not complete, such as Claude Code's nesting limit)
  if (!ran || ran.deny !== undefined || ran.isError === true) return null
  if (typeof ran.result?.status === 'string' && ran.result.status !== 'completed') return null
  if (typeof ran.text === 'string' && /^\s*Subagent nesting limit reached/.test(ran.text)) return null
  const content = Array.isArray(ran.result?.content) ? ran.result.content : null
  if (content) {
    const text = content
      .filter((b) => b?.type === 'text' && typeof b.text === 'string' && !b.text.startsWith('<tools-used-before-summary>'))
      .map((b) => b.text)
      .join('\n')
      .trim()
    if (text) return text
  }
  return typeof ran.text === 'string' && ran.text.trim() ? ran.text : null
}

// ------------------------------------------------------------------ the line

async function refresh($) {
  let text = line
  let mine = written
  try {
    const dir = await store($)
    if (!dir) {
      seen = ''
      text = ''
      mine = false
    } else {
      const file = join(dir, 'line.json')
      // ($.fs.exists rejects when the look is refused: no line then)
      if (!(await $.fs.exists(file))) {
        seen = ''
        mine = false
        // No line yet. With no store at all, Fewer is not installed: say how to get it (not on a
        // hosted server, where /fewer-install does not run)
        text = hosted || (await $.fs.exists(dir)) ? '' : NOT_INSTALLED
      } else {
        const st = await $.fs.stat(file)
        const key = `${st.mtimeMs}:${st.size}`
        // (the same file as last time: nothing to take from it, and what another refresh took
        // meanwhile stays, as it did in 1.2.11; drawn again, since the chat's size may have moved)
        if (key === seen) {
          draw($)
          return
        }
        seen = key
        text = lineOf(await $.fs.read(file))
        mine = text !== ''
      }
    }
  } catch {
    seen = ''
    text = ''
    mine = false
  }
  line = text
  written = mine
  draw($)
}

// The line drawn now: the line Fewer wrote, or over a text Fewer wrote, from SIZE_SHOWN tokens a
// reply, the chat's size in its place, and from SIZE_CLEAR with /clear (`clear`). Fewer off, not
// installed or with no line written: as it was, the size never shown.
function lineNow() {
  if (!written || size < SIZE_SHOWN) return { text: line, clear: false }
  const n = short(size)
  return size < SIZE_CLEAR
    ? { text: `Fewer: this chat re-reads ${n} tokens a reply`, clear: false }
    : { text: `Fewer: ${n} a reply; /clear when you start your next task`, clear: true }
}

// A redraw asked when the text drawn changed
function draw($) {
  const { text } = lineNow()
  if (text !== shown) {
    shown = text
    $.ui.invalidate('ui.render')
  }
}

// The chat's size in Claude Code's figures (its status line's): the input its last reply read,
// uncached, cache read and cache written together; 0 before the chat's first reply
function sizeOf(context) {
  const n = context?.tokens
  return typeof n === 'number' && Number.isFinite(n) && n > 0 ? n : 0
}

// The chat's size now, as Claude Code says it; null when it does not
async function chatSize($) {
  const usage = await $.session.usage().catch(() => null)
  return usage ? sizeOf(usage.context) : null
}

// A count of 10,000 tokens or more in short, as Fewer writes it (human in search/src/tokens.rs),
// so the line and Fewer's hint say the same number: 870K, 3.1M, 1.2B
function short(n) {
  if (n < 999500) return `${Math.round(n / 1000)}K`
  return n < 999950000 ? `${tenths(n, 1e6)}M` : `${tenths(n, 1e9)}B`
}

// n in units, to one decimal and ".0" left out, as Rust's {:.1} rounds it: an exact half (n/unit
// ending in .25 or .75) to the even tenth
function tenths(n, unit) {
  const k = Math.floor(n / (unit / 10))
  const t = n % (unit / 2) === unit / 4 ? ((k % 2 ? k + 1 : k) / 10).toFixed(1) : (n / unit).toFixed(1)
  return t.replace(/\.0$/, '')
}

// line.json's text: {"v":1,"text":"...","at":"..."}; anything else draws nothing
function lineOf(raw) {
  try {
    const j = JSON.parse(raw)
    if (!j || j.v !== 1 || typeof j.text !== 'string') return ''
    return j.text.replace(/[\u0000-\u001f\u007f]+/g, ' ').trim().slice(0, MOST)
  } catch {
    return ''
  }
}

// Fewer's store, as Fewer finds it: FEWER_HOME (an absolute path), else .fewer in the home
// folder (on Windows USERPROFILE first, then HOME); '' when there is none
async function store($) {
  const own = await $.env.get('FEWER_HOME')
  if (own) return absolute(own) ? own : ''
  const home = await homeFolder($)
  return home ? join(home, '.fewer') : ''
}

async function homeFolder($) {
  const profile = system === 'windows' ? await $.env.get('USERPROFILE') : ''
  const home = profile || (await $.env.get('HOME'))
  return home && absolute(home) ? home : ''
}

function absolute(p) {
  return p.startsWith('/') || /^[A-Za-z]:[\\/]/.test(p) || p.startsWith('\\\\')
}

// A path in a folder, with the folder's own separator (a Windows folder written with \)
function join(dir, ...names) {
  const sep = dir.includes('\\') && !dir.includes('/') ? '\\' : '/'
  return [dir.replace(/[\\/]+$/, ''), ...names].join(sep)
}

// ------------------------------------------------------------------ web answers in short

// The tools; from how many characters an answer is long (SHOW_ALL in search/src/web.rs); how long
// Fewer's program may take; how Claude Code's own note in a WebFetch answer starts (the answer
// covers a part of the page, or comes from a stored copy)
const WEB_TOOLS = ['WebFetch', 'WebSearch']
const WEB_LONG = 6000
const WEB_MS = 10000
const WEB_NOTE = '[WebFetch note:'

// A WebFetch or WebSearch call as Claude Code answered it (`answer`: what next(e) resolved to,
// after its permission check and the tool's own run): a long answer as Fewer's short version of
// it (`fewer hook web-short`: the parts that match the call's question, between marks the web
// cannot know, the whole kept in Fewer's store with the command that reads on). As it came: a
// call refused or failed, an answer that is not long or in a form not known here (one that can
// be cited, an artifact's, a later part of a page, one with Claude Code's own note), one Fewer's
// program gives no short version of, and a short version that is not at most half of what the
// model would have read (a search's links, which all stay, counted); and every answer with Fewer
// off, `web_short = off` or no program found. Nothing is fetched or searched here
async function webShort($, e, answer) {
  try {
    if (!answer || answer.deny !== undefined || answer.isError || typeof answer.text !== 'string' || answer.text.length < WEB_LONG) return answer
    const r = answer.result
    if (!r || typeof r !== 'object') return answer
    const fetched = e.tool === 'WebFetch' && typeof r.result === 'string' && !r.citable && !r.artifactRead && !e.offset && !r.result.includes(WEB_NOTE)
    const search = e.tool === 'WebSearch' ? searchParts(r) : null
    if (!fetched && !search) return answer
    const text = fetched ? r.result : search.text
    if (text.length < WEB_LONG || !(await webShortOn($))) return answer
    const bin = await fewerBin($)
    if (!bin) return answer
    const call = { tool: e.tool, question: String((fetched ? e.prompt : e.query) ?? ''), url: fetched ? String(e.url ?? '') : '', text }
    const ran = await $.process.run([bin, 'hook', 'web-short'], { stdin: JSON.stringify(call), timeoutMs: WEB_MS })
    const short = ran.exitCode === 0 && ran.stdout?.trim() ? JSON.parse(ran.stdout)?.text : ''
    const now = Math.max(0, answer.text.length - text.length) + (typeof short === 'string' ? short.length : 0)
    if (typeof short !== 'string' || !short || now * 2 > answer.text.length) return answer
    await logNote($, `web answers in short: ${e.tool}, ${answer.text.length} characters given as ${now}`)
    const result = fetched ? { ...r, result: short } : { ...r, results: [...search.links, short] }
    return answer.context ? { result, context: answer.context } : { result }
  } catch {
    return answer
  }
}

// Whether web answers are given in short: with Fewer set up and on, unless its config says
// `web_short = off` (a # note after the word left out)
async function webShortOn($) {
  try {
    const dir = await store($)
    const file = dir ? join(dir, 'config') : ''
    if (!file || !(await $.fs.exists(file))) return false
    const cfg = await $.fs.read(file)
    return stateOf(cfg) === 'on' && setting(cfg, 'web_short').split('#')[0].trim().toLowerCase() !== 'off'
  } catch {
    return false
  }
}

// A WebSearch result in two: its links (every hit's title and address, as they came, without the
// hits' page texts) and its texts, in their order (what the search wrote; each hit's page text
// under its title and address). null for a result in a form not known here, and for one whose
// hits Claude Code may give as search results to cite (page texts, with no plainPageText)
function searchParts(r) {
  if (!Array.isArray(r.results)) return null
  const links = []
  const texts = []
  for (const part of r.results) {
    if (typeof part === 'string') {
      texts.push(part)
      continue
    }
    if (!part || typeof part !== 'object' || !Array.isArray(part.content)) return null
    links.push({ ...part, content: part.content.map(({ snippet, ...hit }) => hit) })
    for (const hit of part.content) {
      if (typeof hit.snippet !== 'string' || !hit.snippet) continue
      if (!r.plainPageText) return null
      texts.push(`${hit.title ?? ''} (${hit.url ?? ''})\n${hit.snippet}`)
    }
  }
  return { links, text: texts.join('\n\n') }
}

// ------------------------------------------------------------------ Fewer's own slash commands

// Each command's fixed words after `fewer`, as its file in Claude Code's commands folder runs
// them (SLASH in search/src/savers.rs); how long the program may take (the token card counts
// every chat the first time)
const SLASH = {
  'fewer-tokens': ['tokens'],
  'fewer-analyze': ['analyze', '--no-open'],
  'fewer-off': ['off'],
  'fewer-on': ['on'],
  'fewer-memory': ['memory', '--total'],
  'fewer-claude-md': ['claude-md'],
  'fewer-claude-md-on': ['claude-md', 'on'],
  'fewer-claude-md-off': ['claude-md', 'off'],
  'fewer-subagents-claude-md': ['subagents', 'claude-md'],
  'fewer-subagents-claude-md-on': ['subagents', 'claude-md', 'on'],
  'fewer-subagents-claude-md-off': ['subagents', 'claude-md', 'off'],
}
const SLASH_MS = 120000

// What `fewer WORDS` printed for a slash command, for the person alone; null where the plugin
// cannot answer for the command: no such command, Fewer's program not found, no store with a
// config where the plugin looks (a store given to the install alone is named in the command's
// own file, not here), or the program could not be run
async function slashRun($, name) {
  const words = SLASH[name]
  if (!words) return null
  try {
    const dir = await store($)
    if (!dir || !(await $.fs.exists(join(dir, 'config')))) return null
    const bin = await fewerBin($)
    if (!bin) return null
    const r = await $.process.run([bin, ...words], { timeoutMs: SLASH_MS })
    const said = [r.stdout, r.stderr].map((s) => (s ?? '').trimEnd()).filter(Boolean).join('\n')
    return said || `fewer ${words.join(' ')} printed nothing (exit ${r.exitCode})`
  } catch {
    return null
  }
}

// ------------------------------------------------------------------ /fewer-install

async function install($) {
  const info = await $.session.info().catch(() => ({}))
  if (info?.isHosted) {
    return 'Fewer installs on your own computer, and this session runs on a server: run /fewer-install in Claude Code on your computer.'
  }
  const windows = (info?.platform ?? system) === 'windows'
  const shown = windows ? PS_LINE : SH_LINE
  const where = windows ? 'in PowerShell' : 'in a terminal'
  const have = await installed($, windows)
  if (have.version) return already(have, windows)
  const question =
    (windows
      ? `This runs Fewer's one-line install in Windows PowerShell, started as Fewer's own install script starts it (without your profile, scripts allowed for this run only):  ${shown}  `
      : `This runs Fewer's one-line install, as in a terminal:  ${shown}  `) +
    `It downloads Fewer from GitHub, checks it against the release's checksums, puts it in ${windows ? '%USERPROFILE%\\.local\\bin' : '~/.local/bin'} and adds that folder to your PATH. ` +
    `Then it sets Fewer up in Claude Code: it registers Fewer's MCP server; in Claude Code's settings (a copy is kept first) it adds Fewer's hooks, makes Fewer's agent the main one, ` +
    `allows Fewer's read-only commands (fewer read, table, look, changes, tool, skill), sets two env settings and turns Fewer's own MCP server off; it adds Fewer's agents and slash commands; ` +
    `and it saves your Claude Code chats on this computer, secrets hidden, for Fewer's token count and memory. fewer off takes the settings back out; fewer uninstall takes it all out. Run it now?`
  let answer = NO
  try {
    answer = await $.ui.ask(question, { options: [YES, NO], header: 'Fewer' })
  } catch {
    // dismissed, or a claude -p run with no one to ask: no
  }
  if (!(answer === YES || /^\s*y(es)?\s*$/i.test(answer))) {
    return `Nothing was installed. To install Fewer yourself, run ${where}:\n  ${shown}`
  }
  $.ui.toast('Installing Fewer: this takes about a minute.')
  let r
  try {
    r = windows
      ? await $.process.run(['powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', `${PS_LINE}; exit $LASTEXITCODE`], {
          env: { PSModulePath: await windowsModules($) },
          timeoutMs: INSTALL_MS,
        })
      : await $.process.run(['sh', '-c', SH_LINE], { timeoutMs: INSTALL_MS })
  } catch (err) {
    return `Fewer's install did not finish (${String(err?.message ?? err)}). To install it yourself, run ${where}:\n  ${shown}`
  }
  const printed = `${r.stdout ?? ''}${r.stderr ? '\n' + r.stderr : ''}`
  const said = lastLines(printed)
  // What the install left, not its exit code alone: piped into sh, a download that failed (no
  // network, no curl) leaves sh an empty script, which ends with 0
  const now = await installed($, windows)
  if (now.version && now.state === 'on') {
    return `${said}\n\nFewer is installed. Open a new chat to use it: a chat keeps the setup it began with.`
  }
  if (now.version) return `${said}\n\n${notOn(now, windows, printed)}`
  const stopped = r.exitCode !== 0 ? `Fewer's install stopped (exit ${r.exitCode})` : "Fewer's install did not finish"
  return `${said}\n\n${stopped}. To try again, run ${where}:\n  ${shown}`
}

// Fewer there already: said, with what to run
function already(have, windows) {
  const where = windows ? 'in PowerShell' : 'in a terminal'
  if (have.state === 'on') {
    return `Fewer is installed already (${have.version}). To get the newest version, run ${where}:\n  fewer update`
  }
  if (have.state === 'off') {
    return `Fewer is installed already (${have.version}), and turned off. To turn it on, run ${where}:\n  fewer on\nTo get the newest version: fewer update`
  }
  return notOn(have, windows)
}

// Fewer's program here, Fewer not on in Claude Code: what to run (`printed`: what the install
// printed, when it just ran)
function notOn(have, windows, printed = '') {
  const shell = windows ? 'a new PowerShell window' : 'a new terminal'
  if (have.state === 'off') {
    return `Fewer is installed (${have.version}), and turned off. To turn it on, open ${shell} and run:\n  fewer on`
  }
  // (fewer install's words when it found no claude: "...`claude` was not found on PATH or in a code
  // editor's Claude Code extension: ...", since 1.2.10; "...not found on PATH: ..." before)
  const noClaude = /`claude` was not found on PATH/.test(printed)
  return `Fewer's program is installed (${have.version}), but Fewer is not set up in Claude Code yet. ${noClaude ? CLAUDE_NEEDED : ''}To set it up, open ${shell} and run:\n  fewer install`
}

// The Fewer program here, and whether Fewer is on: { version: 'fewer 1.2.7', state }, the
// version '' when the program is not here. Looked for on PATH, where Fewer's store says it was
// put, in FEWER_BIN_DIR and where the one-line install puts it (`fewer --version` in each).
async function installed($, windows) {
  const exe = windows ? 'fewer.exe' : 'fewer'
  const dir = await store($).catch(() => '')
  const cfg = dir ? await $.fs.read(join(dir, 'config')).catch(() => '') : ''
  const places = ['fewer']
  for (const folder of [setting(cfg, 'install.bin'), await $.env.get('FEWER_BIN_DIR').catch(() => '')]) {
    if (folder && absolute(folder)) places.push(join(folder, exe))
  }
  const home = await homeFolder($).catch(() => '')
  if (home) places.push(join(home, '.local', 'bin', exe))
  for (const prog of [...new Set(places)]) {
    try {
      const r = await $.process.run([prog, '--version'], { timeoutMs: 10000 })
      const v = (r.stdout ?? '').trim()
      if (r.exitCode === 0 && /^fewer \d/.test(v)) return { version: v, state: stateOf(cfg) }
    } catch {
      // (not there)
    }
  }
  return { version: '', state: stateOf(cfg) }
}

// Whether Fewer is on in Claude Code, as its store's config records it (each version since
// 1.0.0): 'on', 'off' (turned off), or '' (never set up, or taken out by fewer uninstall)
function stateOf(cfg) {
  if (setting(cfg, 'savers.off')) return 'off'
  return setting(cfg, 'savers.on') ? 'on' : ''
}

// A setting's value in Fewer's config ("key = value" lines: its first line's), '' when none
function setting(cfg, key) {
  return new RegExp(`^\\s*${key.replace(/\./g, '\\.')}\\s*=[ \\t]*(.*?)\\s*$`, 'm').exec(cfg ?? '')?.[1] ?? ''
}

// Windows PowerShell's own module folders, for the install's PowerShell: not the ones a
// PowerShell 7 passed down to Claude Code, which Windows PowerShell cannot load. (Fewer's own
// install script and `fewer update` take the variable out; a mod can only set it.)
async function windowsModules($) {
  const root = (await $.env.get('SystemRoot').catch(() => '')) || 'C:\\Windows'
  const programs = (await $.env.get('ProgramFiles').catch(() => '')) || 'C:\\Program Files'
  return `${programs}\\WindowsPowerShell\\Modules;${root}\\System32\\WindowsPowerShell\\v1.0\\Modules`
}

function lastLines(text) {
  const lines = text.replace(/\r\n/g, '\n').trimEnd().split('\n')
  const kept = lines.slice(-SHOWN_LINES).join('\n')
  return lines.length > SHOWN_LINES ? `(the last ${SHOWN_LINES} lines of what it printed)\n${kept}` : kept
}
