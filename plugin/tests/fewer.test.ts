import { expect, mock, test } from 'claude-code/testing'
// (elephant memory's own functions: the test kit's engine raises no http.fetch, so its requests
// are passed through them here)
import { mainMemorySwitchOn, managedBy, passOn, requestShape, switchOn } from '../hooks/fewer.mjs'
import { DEFER_TOOLS, DEFER_TOOLS_DEFAULT, asksForHelpers, calledLately, calledNoted, deferToolsSwitchOn, deferredNote, firstMessageOf, startedByName, toolsByName } from '../hooks/fewer.mjs'
import { DEFER_LIST_DEFAULT, LIST_TYPES, deferListSwitchOn, describedWithList, listApart, listBegun, listKnown, listReworded, listRides, listRode, listSent, listedTypes, sameList, toolSearchSure} from '../hooks/fewer.mjs'

// What Claude Code passes to a ui.render hook for the band, apart from the app
const BAND = {
  plugin: 'fewer',
  component: 'AbovePrompt',
  viewport: { columns: 100, rows: 30 },
  props: { hasSurvey: false, isCollapsed: false, isWorking: false, maxRows: 10, bodyColumns: 95, scroll: { offset: 0, bodyRows: 10 }, view: {} },
} as const

const TEXT = 'Fewer: 73% fewer tokens per message, about 2.1M saved'
const SH_LINE = 'curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh -s -- --yes'
const PS_LINE = '$env:FEWER_YES = "1"; irm https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1 | iex'
const MISSING = { deny: 'fs.stat failed: ENOENT' }

type Files = Record<string, string>
type Run = { argv: readonly string[]; env?: Record<string, string> }

// A made-up machine: its files (path -> text; a folder is ''), its system, its variables. (The
// kit hands a stub each path made absolute on the machine the test runs on, so a Windows path
// arrives after the test's folder: it is found by its end.)
function machine(on: any, files: Files, env: Record<string, string>, platform = 'macos', isHosted = false, transcriptPath?: string) {
  mock.env(on, env)
  on('session.info', () => ({ value: transcriptPath === undefined ? { platform, isHosted } : { platform, isHosted, transcriptPath } }))
  const at = (p: string) => (p in files ? p : Object.keys(files).find((k) => /^[A-Za-z]:\\/.test(k) && p.endsWith('/' + k)))
  on('fs.exists', ($: unknown, e: { path: string }) => ({ value: at(e.path) !== undefined }))
  on('fs.stat', ($: unknown, e: { path: string }) => {
    const k = at(e.path)
    return k === undefined ? MISSING : { value: { kind: files[k] === '' ? 'dir' : 'file', size: files[k].length, mtimeMs: 1, isLink: false } }
  })
  on('fs.read', ($: unknown, e: { path: string }) => {
    const k = at(e.path)
    return k === undefined ? { deny: 'fs.read failed: ENOENT' } : { value: files[k] }
  })
  on('session.start', () => ({ cwd: '/work' }))
  on('command.register', () => ({ value: undefined }))
  on('ui.toast', () => ({ value: undefined }))
}

const lineFile = (text: string, v = 1) => JSON.stringify({ v, text, at: '2026-11-30T21:00:00Z' })

async function start($: any) {
  await $.session.start({ surface: 'terminal', isInteractive: true, cwd: '/work' })
}

async function drawn($: any, surface: 'terminal' | 'vscode' | 'desktop' = 'terminal', props = {}) {
  const ui = await $.ui.mount({ ...BAND, props: { ...BAND.props, ...props }, surface })
  const t = await ui.find({ type: 'Text', text: /\S/ })
  await ui.unmount()
  return t?.children?.join('') as string | undefined
}

test('draws the line Fewer wrote, in the terminal, VS Code and the Desktop app', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  await start($)
  for (const surface of ['terminal', 'vscode', 'desktop'] as const) {
    expect(await drawn($, surface)).toBe(TEXT)
  }
  // (dim, and cut at the band's end rather than wrapped)
  const ui = await $.ui.mount({ ...BAND, surface: 'terminal' })
  const t = await ui.find({ type: 'Text', text: TEXT })
  expect(t?.props).toEqual(expect.objectContaining({ dimColor: true, wrap: 'truncate-end' }))
})

test('draws nothing when Fewer wrote no line yet', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '' }
  machine(on, files, { HOME: '/home/u' })
  await start($)
  expect(await drawn($)).toBeUndefined()
})

test('an empty text, another version or a broken file draws nothing', async ($, on) => {
  const clock = mock.clock(on)
  let text = lineFile('')
  mock.env(on, { HOME: '/home/u' })
  on('session.info', () => ({ value: { platform: 'linux' } }))
  let mtime = 1
  on('fs.exists', () => ({ value: true }))
  on('fs.stat', () => ({ value: { kind: 'file', size: text.length, mtimeMs: mtime, isLink: false } }))
  on('fs.read', () => ({ value: text }))
  on('session.start', () => ({ cwd: '/work' }))
  on('command.register', () => ({ value: undefined }))
  await start($)
  expect(await drawn($)).toBeUndefined()
  for (const t of [lineFile(TEXT, 2), '{"v":1,"text":', 'null', JSON.stringify({ v: 1, text: 7 })]) {
    text = t
    mtime += 1
    await clock.advance(30000)
    expect(await drawn($)).toBeUndefined()
  }
  // and a good one after them: drawn
  text = lineFile(TEXT)
  mtime += 1
  await clock.advance(30000)
  expect(await drawn($)).toBe(TEXT)
})

test('says Fewer is not installed only when there is no store at all', async ($, on) => {
  mock.clock(on)
  machine(on, {}, { HOME: '/home/u' })
  await start($)
  expect(await drawn($)).toBe('Fewer is not installed: /fewer-install')
})

test('a store it may not look at is not "not installed": no line', async ($, on) => {
  mock.clock(on)
  mock.env(on, { HOME: '/home/u' })
  on('session.info', () => ({ value: { platform: 'macos' } }))
  on('fs.exists', () => ({ deny: 'an organization rule refused it' }))
  on('fs.stat', () => ({ deny: 'an organization rule refused it' }))
  on('session.start', () => ({ cwd: '/work' }))
  on('command.register', () => ({ value: undefined }))
  await start($)
  expect(await drawn($)).toBeUndefined()
})

test('a hosted session with no store has no line: /fewer-install does not run there', async ($, on) => {
  mock.clock(on)
  machine(on, {}, { HOME: '/home/u' }, 'linux', true)
  await start($)
  expect(await drawn($)).toBeUndefined()
})

test('FEWER_HOME is where the line is read from', async ($, on) => {
  mock.clock(on)
  machine(on, { '/data/fewer': '', '/data/fewer/line.json': lineFile(TEXT), '/home/u/.fewer/line.json': lineFile('not this one') }, { FEWER_HOME: '/data/fewer', HOME: '/home/u' })
  await start($)
  expect(await drawn($)).toBe(TEXT)
})

test('a relative FEWER_HOME draws nothing (Fewer refuses one too)', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { FEWER_HOME: 'store', HOME: '/home/u' })
  await start($)
  expect(await drawn($)).toBeUndefined()
})

test('on Windows the store is found by USERPROFILE first, as Fewer finds it', async ($, on) => {
  mock.clock(on)
  machine(on, { 'C:\\Users\\u\\.fewer': '', 'C:\\Users\\u\\.fewer\\line.json': lineFile(TEXT), '/c/Users/git-bash/.fewer/line.json': lineFile('not this one') }, { USERPROFILE: 'C:\\Users\\u', HOME: '/c/Users/git-bash' }, 'windows')
  await start($)
  expect(await drawn($)).toBe(TEXT)
})

test('a new line is picked up within 30 seconds, with no turn; a turn picks it up at once', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '' }
  machine(on, files, { HOME: '/home/u' })
  on('turn.complete', () => ({ text: '' }))
  await start($)
  expect(await drawn($)).toBeUndefined()
  // Fewer's background count writes it
  files['/home/u/.fewer/line.json'] = lineFile(TEXT)
  await clock.advance(30000)
  expect(await drawn($)).toBe(TEXT)
  // a turn's end reads it again (the stat's time is the same here, its size is not)
  files['/home/u/.fewer/line.json'] = lineFile('Fewer: on; it compares after 10 chats (4 so far)')
  await $.turn.complete({ turnId: 't', answer: 'ok', durationMs: 5, isAborted: false, usage: null })
  expect(await drawn($)).toBe('Fewer: on; it compares after 10 chats (4 so far)')
  // fewer off: the text emptied, the line gone
  files['/home/u/.fewer/line.json'] = lineFile('')
  await clock.advance(30000)
  expect(await drawn($)).toBeUndefined()
})

test('a survey keeps the band', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  await start($)
  expect(await drawn($, 'terminal', { hasSurvey: true })).toBeUndefined()
})

// ------------------------------------------------------------------ the chat's size

const QUIET = (n: string) => `Fewer: this chat re-reads ${n} tokens a reply`
const CLEAR = (n: string) => `Fewer: ${n} a reply; /clear when you start your next task`

// Claude Code's figures for the chat: `tokens`, what its last reply read (input, cache read and
// cache creation tokens together), none before its first reply
const context = (tokens?: number) => (tokens === undefined ? { window: 1000000 } : { tokens, window: 1000000, percent: Math.floor(tokens / 10000) })

// The chat as Claude Code tells it: $.session.usage() answers `now.tokens` (a resumed chat's
// size when the chat starts), the figure the last measure carried; none after a /clear or a
// resume until the next reply
function chat(on: any, tokens?: number) {
  const now = { tokens }
  on('session.usage', () => ({ value: { startedAt: 0, context: context(now.tokens), rateLimits: [] } }))
  on('session.measure', ($: unknown, e: any) => {
    now.tokens = e.context.tokens
    return { changed: e.changed }
  })
  on('session.end', ($: unknown, e: any) => {
    if (e.reason === 'clear' || e.reason === 'resume') now.tokens = undefined
    return { sessionId: e.sessionId }
  })
  on('turn.complete', () => ({ text: '' }))
  return now
}

// A reply of the main conversation that read `tokens`: the measure Claude Code raises after it
async function replied($: any, tokens?: number) {
  await $.session.measure({ context: context(tokens), rateLimits: [], changed: ['context'] })
}

const usage = (tokens: number) => ({ input_tokens: 1, cache_creation_input_tokens: 1000, cache_read_input_tokens: tokens - 1001, output_tokens: 1, model: 'claude-opus-5-5' })

test("a long chat's size: under 100K the line Fewer wrote, from 100K the size, from 150K /clear too", async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on)
  await start($)
  expect(await drawn($)).toBe(TEXT)
  const said: [number, string][] = [
    [99999, TEXT],
    [100000, QUIET('100K')],
    [120000, QUIET('120K')],
    // (149,999 is 150K as Fewer writes it, and not 150K yet)
    [149999, QUIET('150K')],
    [150000, CLEAR('150K')],
    [180600, CLEAR('181K')],
    [640000, CLEAR('640K')],
  ]
  for (const [tokens, text] of said) {
    await replied($, tokens)
    for (const surface of ['terminal', 'vscode', 'desktop'] as const) {
      expect(await drawn($, surface)).toBe(text)
    }
  }
  // and under 100K again (a new chat's reply): the line Fewer wrote
  await replied($, 4200)
  expect(await drawn($)).toBe(TEXT)
})

test('a band on screen is drawn again when its text changes, and only then', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on)
  // (each drawing of the band: the mod's hook passes down to this one, beneath it)
  let draws = 0
  on('ui.render', { component: 'AbovePrompt' }, ($: unknown, e: unknown, next: (e: unknown) => unknown) => {
    draws += 1
    return next(e)
  })
  await start($)
  const ui = await $.ui.mount({ ...BAND, surface: 'terminal' })
  const shows = async () => (await ui.find({ type: 'Text', text: /\S/ }))?.children?.join('')
  expect(await shows()).toBe(TEXT)
  const at = draws
  await replied($, 60000)
  await clock.settle()
  expect([await shows(), draws]).toEqual([TEXT, at])
  await replied($, 120000)
  await clock.settle()
  expect([await shows(), draws]).toEqual([QUIET('120K'), at + 1])
  await replied($, 120400)
  await clock.settle()
  expect([await shows(), draws]).toEqual([QUIET('120K'), at + 1])
  await replied($, 150000)
  await clock.settle()
  expect([await shows(), draws]).toEqual([CLEAR('150K'), at + 2])
  await $.session.end({ reason: 'clear', sessionId: 's-1', resume: { id: 's-1' } })
  await clock.settle()
  expect([await shows(), draws]).toEqual([TEXT, at + 3])
  await ui.unmount()
})

test('the size is dim as the line is; the one that says to /clear is not', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on)
  await start($)
  for (const [tokens, text, dim] of [[120000, QUIET('120K'), true], [150000, CLEAR('150K'), false]] as const) {
    await replied($, tokens)
    const ui = await $.ui.mount({ ...BAND, surface: 'terminal' })
    const t = await ui.find({ type: 'Text', text })
    expect(t?.props).toEqual(expect.objectContaining({ dimColor: dim, wrap: 'truncate-end' }))
    await ui.unmount()
  }
})

test("the size is written as Fewer's hint writes it, and every text is under 60 characters", async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on)
  await start($)
  // (tokens.rs's human: thousands rounded; millions to one decimal, an exact half to the even)
  const written: [number, string][] = [
    [999499, '999K'],
    [999500, '1M'],
    [1050000, '1.1M'],
    [1250000, '1.2M'],
    [1750000, '1.8M'],
    [99950000, '100M'],
    [999949999, '999.9M'],
    [999950000, '1B'],
  ]
  for (const [tokens, n] of written) {
    await replied($, tokens)
    expect(await drawn($)).toBe(CLEAR(n))
  }
  for (const tokens of [100000, 149999, 150000, 999999, 1999999, 999949999, 999999999999]) {
    await replied($, tokens)
    expect((await drawn($))!.length).toBeLessThan(60)
  }
})

test("a subagent's turn does not count: the size is the main conversation's", async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on)
  await start($)
  await replied($, 120000)
  // a helper that read 500K: its turn's end, which has its agentId (Claude Code measures after
  // the main conversation's turns alone)
  await $.turn.complete({ turnId: 't-helper', agentId: 'helper-1', answer: 'done', durationMs: 5, isAborted: false, usage: usage(500000) })
  expect(await drawn($)).toBe(QUIET('120K'))
  // the main conversation's next turn: its end (whose usage sums all its requests: not the
  // chat's size), then its measure
  await $.turn.complete({ turnId: 't-main', answer: 'ok', durationMs: 5, isAborted: false, usage: usage(121000) })
  expect(await drawn($)).toBe(QUIET('120K'))
  await replied($, 121000)
  expect(await drawn($)).toBe(QUIET('121K'))
})

test('Fewer off, not installed, or no line written: no size, the line as it was', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile('') }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  await start($)
  await replied($, 200000)
  // Fewer off (an empty text): no line
  expect(await drawn($)).toBeUndefined()
  // no line written yet: none
  delete files['/home/u/.fewer/line.json']
  await clock.advance(30000)
  expect(await drawn($)).toBeUndefined()
  // a line that does not read: none
  files['/home/u/.fewer/line.json'] = '{"v":1,"text":'
  await clock.advance(30000)
  expect(await drawn($)).toBeUndefined()
  // no store at all: Fewer is not installed, said as before
  delete files['/home/u/.fewer/line.json']
  delete files['/home/u/.fewer']
  await clock.advance(30000)
  expect(await drawn($)).toBe('Fewer is not installed: /fewer-install')
  // Fewer on again, its line written: the size over it
  files['/home/u/.fewer'] = ''
  files['/home/u/.fewer/line.json'] = lineFile(TEXT)
  await clock.advance(30000)
  expect(await drawn($)).toBe(CLEAR('200K'))
  // and fewer off again: no line, whatever the size
  files['/home/u/.fewer/line.json'] = lineFile('')
  await clock.advance(30000)
  expect(await drawn($)).toBeUndefined()
})

test('no figures yet: the line Fewer wrote', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on)
  await start($)
  // (a new chat: none before its first reply)
  expect(await drawn($)).toBe(TEXT)
  await replied($, undefined)
  expect(await drawn($)).toBe(TEXT)
})

test('a Claude Code that does not tell the size: the line Fewer wrote', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  on('session.usage', () => ({ deny: 'not here' }))
  await start($)
  await clock.advance(30000)
  expect(await drawn($)).toBe(TEXT)
})

test('a resumed chat shows its size from the start', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on, 180000)
  await start($)
  expect(await drawn($)).toBe(CLEAR('180K'))
})

test('/clear takes the size away at once, and so does a resume; the next reply brings its own', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  chat(on)
  await start($)
  await replied($, 180000)
  expect(await drawn($)).toBe(CLEAR('180K'))
  await $.session.end({ reason: 'clear', sessionId: 's-1', resume: { id: 's-1' } })
  expect(await drawn($)).toBe(TEXT)
  await replied($, 5000)
  expect(await drawn($)).toBe(TEXT)
  await replied($, 130000)
  expect(await drawn($)).toBe(QUIET('130K'))
  await $.session.end({ reason: 'resume', sessionId: 's-2', resume: { id: 's-2' } })
  expect(await drawn($)).toBe(TEXT)
})

test('a compaction takes the size away within 30 seconds; the 30-second look never brings one', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/line.json': lineFile(TEXT) }, { HOME: '/home/u' })
  const now = chat(on)
  await start($)
  await replied($, 180000)
  await clock.advance(30000)
  expect(await drawn($)).toBe(CLEAR('180K'))
  // compacted: Claude Code has no figure until the next reply
  now.tokens = undefined
  await clock.advance(30000)
  expect(await drawn($)).toBe(TEXT)
  // (a figure the look reads is not drawn: only the measure after a reply sets the size, so a
  // look just as /clear ends cannot bring back the chat before it)
  now.tokens = 180000
  await clock.advance(30000)
  expect(await drawn($)).toBe(TEXT)
  await replied($, 9000)
  expect(await drawn($)).toBe(TEXT)
})

// ------------------------------------------------------------------ /fewer-install

// What the install does on the made-up machine: puts Fewer in and turns it on ('ok'); downloads
// nothing and ends with 0, as `curl | sh` does with no network or no curl ('nothing'); stops with
// 1 before putting anything in ('stopped'); puts the program in but stops at the setup, no Claude
// Code's `claude` found, on PATH or in an editor's Claude Code extension ('noclaude': what
// `fewer install` says then, since Fewer 1.2.10)
type Outcome = 'ok' | 'nothing' | 'stopped' | 'noclaude'
const PRINTED: Record<Outcome, { exitCode: number; stdout: string; stderr: string }> = {
  ok: { exitCode: 0, stdout: 'Installed fewer 1.2.8 and fewer-pack in ~/.local/bin.\n✓ Fewer is on.\n', stderr: '' },
  nothing: { exitCode: 0, stdout: '', stderr: 'curl: (6) Could not resolve host: github.com\n' },
  stopped: { exitCode: 1, stdout: '', stderr: 'install: could not download\n' },
  noclaude: {
    exitCode: 1,
    stdout:
      "Installed fewer 1.2.8 and fewer-pack in ~/.local/bin.\nClaude Code's `claude` was not found on PATH or in a code editor's Claude Code extension: install Claude Code first, or set FEWER_CLAUDE_BIN to the claude program. When Claude Code is installed, run fewer install again (or, for fewer's MCP server alone: the command below).\n  claude mcp add --scope user fewer -- /home/u/.local/bin/fewer mcp\n",
    stderr: '',
  },
}

// Fewer's own /clear: Claude Code beneath the plugin. A message that enters is recorded with
// where it came from; /clear is recorded and ends the chat as Claude Code's does; `refuse`: the
// plugin's own message is refused; the prompt box's fills recorded
function engine(on: any, refuse = false) {
  const entered: { text: string; kind: string; asUser?: true }[] = []
  const commands: string[] = []
  const filled: string[] = []
  on('prompt.submit', ($: unknown, e: any) => {
    if (refuse && e.origin.kind === 'plugin') return { drop: 'a Stop stands' }
    entered.push({ text: e.text, kind: e.origin.kind, asUser: e.origin.asUser })
    return { text: e.text, origin: e.origin }
  })
  on('command.run', async ($: any, e: any) => {
    commands.push(e.command)
    return { text: '' }
  })
  on('prompt.fill', ($: unknown, e: any) => {
    filled.push(e.text)
    return { isFilled: true }
  })
  return { entered, commands, filled }
}

const TYPED = { wait: false, origin: { kind: 'composer' } } as const
const LONG_ASK = 'now review the parser module for unchecked divisions'

// A long chat with autoclear on: a reply that read `tokens`, then its turn's end (the watcher)
async function longChat($: any, tokens: number) {
  await replied($, tokens)
  await $.turn.complete({ turnId: 't', answer: 'ok', durationMs: 5, isAborted: false, usage: usage(tokens) })
}

test('autoclear on: from 80K a reply, the next message goes to a fresh chat, word for word', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nautoclear = on # mine\n' }, { HOME: '/home/u' })
  chat(on)
  const { entered, commands } = engine(on)
  await start($)
  // (under 80K: it stays)
  await longChat($, 79999)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  await longChat($, 90000)
  const r = await $.prompt.submit({ text: LONG_ASK, ...TYPED })
  expect(r.drop).toBe('Fewer: this chat re-reads 90K tokens a reply, so your message goes to a fresh chat; where you were is carried over')
  expect(commands).toEqual([])
  for (let i = 0; i < 4 && entered.length < 2; i++) await clock.advance(250)
  expect(commands).toEqual(['clear'])
  expect(entered).toEqual([
    { text: LONG_ASK, kind: 'composer', asUser: undefined },
    { text: LONG_ASK, kind: 'plugin', asUser: true },
  ])
  // (the watcher stops with it: until the next reply ends, nothing more is held)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
})

// The history librarian: a conversation of `n` exchanges, each a call that read a long file and
// its result, and a Write of a long text, then a few words
const TRIM_MARK = 'fewer: the history librarian'
function history(n: number) {
  const out: any[] = [{ role: 'user', text: 'start the job', toolUses: [], handle: 'h0' }]
  for (let i = 1; i <= n; i++) {
    out.push({ role: 'assistant', text: `step ${i}`, toolUses: [{ tool_use_id: `r${i}`, tool: 'Read', input: { file_path: `/w/f${i}.py` }, text: 'x' }], handle: `a${i}` })
    out.push({ role: 'user', text: '', toolUses: [], toolResults: [{ tool_use_id: `r${i}`, text: `line\n`.repeat(1000), isError: false }], handle: `u${i}` })
    out.push({ role: 'assistant', text: '', toolUses: [{ tool_use_id: `w${i}`, tool: 'Write', input: { file_path: `/w/n${i}.py`, content: 'y'.repeat(3000) } }], handle: `b${i}` })
    out.push({ role: 'user', text: '', toolUses: [], toolResults: [{ tool_use_id: `w${i}`, text: 'written', isError: false }], handle: `v${i}` })
  }
  return out
}

test('the history librarian (trim = on): from 60K a reply, old outputs are cut after the reply, every word kept, no summary', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'trim = on\n' }, { HOME: '/home/u' })
  chat(on)
  engine(on)
  const msgs = history(8)
  const asked: any[] = []
  // (Claude Code beneath: its own summary, which the librarian's compaction never reaches)
  on('session.compact', ($: unknown, e: any) => {
    asked.push(e)
    return { messages: [{ role: 'user', text: 'summary', toolUses: [] }] }
  })
  await start($)
  // (under 60K: none)
  await longChat($, 59999)
  await clock.advance(250)
  // (the librarian's own compaction, as the watcher calls it: Claude Code hands it the chat)
  const r = await $.session.compact({ trigger: 'plugin', instructions: TRIM_MARK, messages: msgs })
  expect(asked).toEqual([])
  const got = r.messages
  expect(got.length).toBe(msgs.length)
  // (the newest 12 whole, with their handles; a kept result's call kept too)
  const kept = msgs.length - 12
  for (let i = kept; i < msgs.length; i++) expect(got[i]).toEqual(msgs[i])
  // (older: every word kept; long outputs and long written texts cut to their start and a note)
  for (let i = 0; i < kept; i++) expect(got[i].text).toBe(msgs[i].text)
  const old = got[2]
  expect(old.handle).toBeUndefined()
  expect(old.toolResults[0].tool_use_id).toBe('r1')
  expect(old.toolResults[0].text.startsWith('line\nline\n')).toBe(true)
  expect(old.toolResults[0].text).toContain('[Fewer cut the rest of this output from the chat to keep it small (1001 lines, 5000 characters)')
  expect(got[3].toolUses[0]).toEqual({ tool_use_id: 'w1', tool: 'Write', input: { file_path: '/w/n1.py', content: 'y'.repeat(400) + '\n[Fewer cut the rest of this text from the chat to keep it small (1 lines, 3000 characters): run the command or read the file again if you need it]' } })
  // (a short result and a call with nothing long: as they were, handles and all)
  expect(got[4]).toEqual(msgs[4])
  expect(got[1]).toEqual(msgs[1])
  // (too little to cut: no trim of the librarian's own; Claude Code's summary is not asked for)
  const few = await $.session.compact({ trigger: 'plugin', instructions: TRIM_MARK, messages: msgs.slice(0, 13) })
  expect(few.skip).toBe('Fewer: nothing long enough to cut')
  expect(asked).toEqual([])
})

test("the history librarian: Claude Code's own compaction cut the same way while on; off, a /compact, or too little to cut: its summary", async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'trim = on\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  engine(on)
  const asked: string[] = []
  on('session.compact', ($: unknown, e: any) => {
    asked.push(e.trigger)
    return { messages: [{ role: 'user', text: 'summary', toolUses: [] }] }
  })
  await start($)
  await longChat($, 90000)
  const msgs = history(8)
  const auto = await $.session.compact({ trigger: 'auto', messages: msgs })
  expect(auto.messages.length).toBe(msgs.length)
  expect(asked).toEqual([])
  // (the person's /compact: theirs, as Claude Code makes it)
  expect((await $.session.compact({ trigger: 'manual', messages: msgs })).messages[0].text).toBe('summary')
  // (too little to cut)
  expect((await $.session.compact({ trigger: 'auto', messages: msgs.slice(0, 13) })).messages[0].text).toBe('summary')
  // (a helper's own)
  expect((await $.session.compact({ trigger: 'auto', agentId: 'h1', messages: msgs })).messages[0].text).toBe('summary')
  expect(asked).toEqual(['manual', 'auto', 'auto'])
  // (off: Claude Code's)
  files['/home/u/.fewer/config'] = 'trim = off\n'
  await longChat($, 90000)
  expect((await $.session.compact({ trigger: 'auto', messages: msgs })).messages[0].text).toBe('summary')
})

test('the history librarian: /compact once the reply has ended, cut by its own hook; again only 30K later; not under 60K, not while work runs in the background, not when off', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'trim = on\nautoclear = on\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  // (Claude Code beneath: /compact raises the compaction, which the plugin's hook hears; its own
  // summary is never reached)
  const commands: string[] = []
  const results: any[] = []
  let summaries = 0
  let release = () => {}
  on('prompt.submit', ($: unknown, e: any) => ({ text: e.text, origin: e.origin }))
  on('command.run', async ($: any, e: any) => {
    commands.push(e.command)
    if (e.command === 'compact') await new Promise<void>((r) => (release = r))
    return { text: 'Compacted' }
  })
  // (the compaction /compact raises, while the command runs)
  const compacting = async () => {
    results.push(await $.session.compact({ trigger: 'manual', messages: history(8) }))
    release()
    await clock.advance(1)
  }
  on('session.compact', () => {
    summaries++
    return { messages: [{ role: 'user', text: 'summary', toolUses: [] }] }
  })
  // (the chat as Claude Code lists it: too little to cut at first, then enough)
  let rows: any[] = history(8).slice(0, 13)
  on('session.messages', () => ({ value: rows }))
  await start($)
  await longChat($, 59999)
  await clock.advance(250)
  expect(commands).toEqual([])
  // (past 60K but nothing long enough to cut: no /compact at all, so nothing shows)
  await longChat($, 61000)
  await clock.advance(250)
  expect(commands).toEqual([])
  rows = history(8)
  await longChat($, 61000)
  await clock.advance(250)
  expect(commands).toEqual(['compact'])
  await compacting()
  expect(results[0].messages.length).toBe(33)
  expect(results[0].messages[2].toolResults[0].text).toContain('[Fewer cut the rest of this output')
  expect(summaries).toBe(0)
  // (the size it took away sends no message to a fresh chat)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  // (the chat measured at 65K after the trim: the next one waits until 95K)
  await longChat($, 65000)
  await clock.advance(250)
  await longChat($, 94999)
  await clock.advance(250)
  expect(commands).toEqual(['compact'])
  await longChat($, 95000)
  await clock.advance(250)
  expect(commands).toEqual(['compact', 'compact'])
  await compacting()
  expect(results[1].messages.length).toBe(33)
  expect(summaries).toBe(0)
  // (the person's own /compact: Claude Code's summary)
  expect((await $.session.compact({ trigger: 'manual', messages: history(8) })).messages[0].text).toBe('summary')
  // (off: none)
  files['/home/u/.fewer/config'] = 'trim = off\n'
  await longChat($, 200000)
  await clock.advance(250)
  expect(commands.length).toBe(2)
})

test('the history librarian: after a trim, with no figure from Claude Code, the reply\'s own requests give the size, and fresh chats still come at 80K', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\ntrim = on\n' }, { HOME: '/home/u' })
  const now = chat(on)
  const commands: string[] = []
  const entered: string[] = []
  let release = () => {}
  on('prompt.submit', ($: unknown, e: any) => {
    entered.push(e.origin.kind)
    return { text: e.text, origin: e.origin }
  })
  on('command.run', async ($: any, e: any) => {
    commands.push(e.command)
    if (e.command === 'compact') await new Promise<void>((r) => (release = r))
    return { text: '' }
  })
  on('session.messages', () => ({ value: history(8) }))
  on('turn.step', async function* ($: unknown, e: any) {
    return { turnId: e.turnId, index: e.index, answer: '', toolUses: [], stopReason: 'end_turn', usage: { input_tokens: 1, cache_read_input_tokens: e.size ?? 0, cache_creation_input_tokens: 0, output_tokens: 1 } }
  })
  // A reply of the main chat whose last request read `tokens`, with no figure from Claude Code
  const reply = async (tokens: number) => {
    const s = $.turn.step({ turnId: 't', index: 0, model: 'claude-opus-5-5', messageCount: 5, size: tokens } as any)
    for await (const _ of s) {
      // (no chunks)
    }
    now.tokens = undefined
    await $.turn.complete({ turnId: 't', answer: 'ok', durationMs: 5, isAborted: false })
  }
  await start($)
  await reply(70000)
  await clock.advance(250)
  expect(commands).toEqual(['compact'])
  await $.session.compact({ trigger: 'manual', messages: history(8) })
  release()
  await clock.advance(1)
  // (the trim took the size away: the next message stays)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  // (the chat grows past 80K after the trim: the next message goes to a fresh chat)
  await reply(85000)
  const r = await $.prompt.submit({ text: LONG_ASK, ...TYPED })
  expect(r.drop).toBe('Fewer: this chat re-reads 85K tokens a reply, so your message goes to a fresh chat; where you were is carried over')
})

test('the history librarian waits while work runs in the background', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'trim = on\n' }, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  on('tool.call', () => ({ result: { stdout: '', stderr: '', interrupted: false } }))
  await start($)
  await $.tool.call({ tool: 'Bash', tool_use_id: 'b1', command: 'sleep 100', run_in_background: true })
  await longChat($, 90000)
  await clock.advance(250)
  expect(commands).toEqual([])
})

test('autoclear keeps in the chat: a short reply, commands, pictures, @files, mid-turn, background work; off: all', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'autoclear = on\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  on('tool.call', () => ({ result: 'ok' }))
  await start($)
  await longChat($, 200000)
  const stays = [
    { text: 'yes do that', ...TYPED },
    { text: '/review the parser module for me', ...TYPED, command: { name: 'review', args: 'the parser module for me' } },
    { text: '! ls the folder of the parser', ...TYPED },
    { text: 'look at @src/parser.rs and say what it does', ...TYPED },
    { text: 'what is in this picture of the screen', ...TYPED, attachments: [{ type: 'image' }] },
    { text: 'and then also check the tests of it', ...TYPED, turnId: 't-running' },
    { text: 'a message from a background task finished', wait: false, origin: { kind: 'task-notification' } },
  ]
  const held: string[] = []
  for (const e of stays) if ((await $.prompt.submit(e as any)).drop !== undefined) held.push(e.text)
  expect(held).toEqual([])
  // work in the background whose result names no task: the chat is not cleared (as before 1.3)
  await $.tool.call({ tool: 'Bash', command: 'sleep 100', run_in_background: true } as any)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  // a /clear typed by the person: a new chat, which may be cleared again
  await $.session.end({ reason: 'clear', sessionId: 's-1', resume: { id: 's-1' } })
  await longChat($, 200000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 1; i++) await clock.advance(250)
  // on by default: Fewer on, no autoclear line
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\n'
  await longChat($, 200000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 2; i++) await clock.advance(250)
  expect(commands).toEqual(['clear', 'clear'])
  // off, Fewer turned off, and Fewer never set up: nothing held
  const kept: string[] = []
  for (const cfg of ['autoclear = off\n', 'autoclear = on\nsavers.off = 2026-12-04\n', '']) {
    files['/home/u/.fewer/config'] = cfg
    await longChat($, 200000)
    if ((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop !== undefined) kept.push(cfg)
  }
  expect(kept).toEqual([])
  expect(commands).toEqual(['clear', 'clear'])
})

test('autoclear: a message Claude Code will not take again goes back into the prompt box', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'autoclear = on\n' }, { HOME: '/home/u' })
  chat(on)
  const { filled, entered } = engine(on, true)
  await start($)
  await longChat($, 120000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && filled.length < 1; i++) await clock.advance(250)
  expect(filled).toEqual([LONG_ASK])
  expect(entered).toEqual([])
})

// Fresh helpers: Claude Code beneath the plugin for helpers. agent.spawn answers the next id;
// a helper's step answers `size` tokens; a helper's tool call runs; a report goes on as it is;
// the main chat's own Agent call ($.agent.call) runs a helper as Claude Code does (its spawn, a
// step that read `fresh(prompt, n).size`, a tool call, its report `fresh(prompt, n).text`, each
// raised so the plugin sees it; n counts the calls), or is refused with `refuse`
type Fresh = (prompt: string, n: number) => { size: number; text: string }
function helpers(on: any, $: any, fresh: Fresh, refuse?: string) {
  let n = 0
  const calls: any[] = []
  const ran: string[] = []
  on('agent.spawn', () => ({ model: 'claude-opus-5-5', agentId: `a${++n}` }))
  on('turn.step', async function* ($: unknown, e: any) {
    return { turnId: e.turnId, index: e.index, answer: '', toolUses: [], stopReason: 'tool_use', usage: { input_tokens: 1, cache_read_input_tokens: e.size ?? 0, cache_creation_input_tokens: 0, output_tokens: 1 } }
  })
  on('tool.call', ($: unknown, e: any) => {
    ran.push(`${e.agentId ?? 'main'}:${e.tool}`)
    return { result: 'ok' }
  })
  on('agent.report', ($: unknown, e: any) => ({ text: e.text, review: 'none' }))
  on('agent.call', async ($x: unknown, e: any) => {
    calls.push(e.input)
    if (refuse) return { deny: refuse }
    const { agentId } = await $.agent.spawn(spawnOf(e.input.prompt, false, e.input.subagent_type))
    const { size, text } = fresh(e.input.prompt, calls.length)
    await helperStep($, agentId, size)
    await $.tool.call({ tool: 'Bash', command: 'x', agentId } as any)
    const r = await $.agent.report(reportOf(text, agentId) as any)
    return { value: { result: { status: 'completed', agentId, content: [{ type: 'text', text: '<tools-used-before-summary>Bash</tools-used-before-summary>\n' }, { type: 'text', text: r.text }] }, text: 'framed' } }
  })
  return { calls, ran }
}

const spawnOf = (prompt: string, background = true, subagentType = 'general-purpose') => ({
  prompt, description: 'review the ledger', subagentType, provider: { plugin: 'engine', tier: 'core' }, parentModel: 'claude-opus-5-5',
  permissionMode: 'default', background, fork: false, cwd: '/work',
})

// A helper's step that read `tokens`, as Claude Code raises it (the stream read to its end)
async function helperStep($: any, agentId: string, tokens: number) {
  const s = $.turn.step({ turnId: 't-' + agentId, index: 0, model: 'claude-opus-5-5', messageCount: 5, agentId, size: tokens } as any)
  for await (const _ of s) {
    // (no chunks)
  }
  return s.result
}

// A tool call Fewer refused (the kit may refuse a helper's call on its own, as no one is there
// to allow it: Fewer's refusal is told by its words); and the words
const said = (r: any) => String(r?.deny ?? r?.text ?? '')
const refused = (r: any) => said(r).includes("Fewer: this helper's chat")

const reportOf = (text: string, agentId: string, status = 'completed') => ({ agentId, subagentType: 'general-purpose', provider: { plugin: 'engine', tier: 'core' }, status, text })

test('fresh helpers (fresh_helpers = on): a helper past 200K a step is stopped, and a fresh one goes on from its note', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nfresh_helpers = on\n' }, { HOME: '/home/u' })
  chat(on)
  const { calls, ran } = helpers(on, $, (p) => ({ size: 20000, text: 'DONE after ' + (p.match(/NOTE-\w+/g) ?? []).join(',') }))
  await start($)
  const { agentId } = await $.agent.spawn(spawnOf('SK-JOB review ledger/l01.py to l40.py'))
  expect(agentId).toBe('a1')
  // (under 200K: its tools run; the step's 1 input token makes it 199,999)
  await helperStep($, 'a1', 199998)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'cat l01.py', agentId: 'a1' } as any))).toBe(false)
  await helperStep($, 'a1', 240000)
  const denied = await $.tool.call({ tool: 'Bash', command: 'cat l02.py', agentId: 'a1' } as any)
  expect(refused(denied)).toBe(true)
  expect(said(denied)).toContain("Fewer: this helper's chat re-reads 240K tokens a step, so a fresh helper goes on with the job. Stop now")
  // (the main chat's own tools are never refused)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'ls' } as any))).toBe(false)
  const report = await $.agent.report(reportOf('NOTE-A: l01 done', 'a1') as any)
  expect(report.text).toBe('DONE after NOTE-A')
  expect(calls.length).toBe(1)
  expect(calls[0]).toEqual(expect.objectContaining({ description: 'review the ledger', subagent_type: 'general-purpose', run_in_background: false }))
  expect(calls[0].prompt.startsWith('SK-JOB review ledger/l01.py to l40.py\n\nA helper before you did part of this job')).toBe(true)
  expect(calls[0].prompt.endsWith('NOTE-A: l01 done')).toBe(true)
  expect(ran).toEqual(['a1:Bash', 'main:Bash', 'a2:Bash'])
})

test('fresh helpers: at most 4 a job; a stopped or failed helper, a fork and a helper of a helper are left alone; off (the default): none', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nfresh_helpers = on # mine\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  // (every fresh helper grows long too: the first 3 are stopped and hand back their notes; the
  // 4th, the last a job may have, is not stopped)
  const { calls } = helpers(on, $, (p, n) => ({ size: 250000, text: `NOTE-${n}` }))
  await start($)
  await $.agent.spawn(spawnOf('SK-JOB long'))
  await helperStep($, 'a1', 250000)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'x', agentId: 'a1' } as any))).toBe(true)
  const last = await $.agent.report(reportOf('NOTE-0', 'a1') as any)
  expect(last.text).toBe('NOTE-4')
  expect(calls.length).toBe(4)
  // (one after another, each from the note before it, the first helper's job kept)
  for (let n = 0; n < 4; n++) {
    expect(calls[n].prompt.startsWith('SK-JOB long\n\nA helper before you')).toBe(true)
    expect(calls[n].prompt.endsWith(`NOTE-${n}`)).toBe(true)
  }
  // a helper the person stopped: no fresh one
  await $.agent.spawn(spawnOf('SK-JOB two'))
  await helperStep($, 'a6', 250000)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'x', agentId: 'a6' } as any))).toBe(true)
  expect((await $.agent.report(reportOf('half', 'a6', 'stopped') as any)).text).toBe('half')
  // a fork and a helper's own helper: never stopped
  await $.agent.spawn({ ...spawnOf('SK-JOB fork'), fork: true })
  await $.agent.spawn({ ...spawnOf('SK-JOB child'), parentAgentId: 'a1' } as any)
  for (const a of ['a7', 'a8']) {
    await helperStep($, a, 300000)
    expect(refused(await $.tool.call({ tool: 'Bash', command: 'x', agentId: a } as any))).toBe(false)
  }
  // off: autoclear off, and no fresh_helpers line (the default)
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\nautoclear = off\nfresh_helpers = on\n'
  await $.turn.complete({ turnId: 't', answer: 'ok', durationMs: 5, isAborted: false, usage: usage(1000) })
  await $.agent.spawn(spawnOf('SK-JOB three'))
  await helperStep($, 'a9', 300000)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'x', agentId: 'a9' } as any))).toBe(false)
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\n'
  await $.agent.spawn(spawnOf('SK-JOB four'))
  await helperStep($, 'a10', 300000)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'x', agentId: 'a10' } as any))).toBe(false)
  expect(calls.length).toBe(4)
})

test("fresh helpers: a workflow's agent is never stopped: its answer goes to the workflow's script, and Claude Code raises no report for it (2.1.332)", async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nfresh_helpers = on\n' }, { HOME: '/home/u' })
  chat(on)
  const { calls, ran } = helpers(on, $, () => ({ size: 20000, text: 'DONE' }))
  await start($)
  // (as the probe of 12-09 saw it: a workflow's agent with the type its script gave, in the
  // foreground, its run named; past 200K its tools still run)
  const wf = await $.agent.spawn({ ...spawnOf('SK-JOB the workflow part', false, 'fewer-worker'), workflow: { runId: 'wf_1', agentIndex: 1 } } as any)
  await helperStep($, wf.agentId, 300000)
  expect(refused(await $.tool.call({ tool: 'Read', file_path: 'l01.py', agentId: wf.agentId } as any))).toBe(false)
  // (a helper the Agent tool started, as long: stopped, as before)
  const helper = await $.agent.spawn(spawnOf('SK-JOB the helper part', false, 'fewer-worker'))
  await helperStep($, helper.agentId, 300000)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'x', agentId: helper.agentId } as any))).toBe(true)
  expect(ran).toEqual([`${wf.agentId}:Read`])
  expect(calls.length).toBe(0)
})

test('fresh helpers: where the fresh helper cannot start, the main chat gets the note and why', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nfresh_helpers = on\n' }, { HOME: '/home/u' })
  chat(on)
  helpers(on, $, () => ({ size: 0, text: 'never' }), 'a Stop stands')
  await start($)
  await $.agent.spawn(spawnOf('SK-JOB'))
  await helperStep($, 'a1', 250000)
  await $.tool.call({ tool: 'Bash', command: 'x', agentId: 'a1' } as any)
  const r = await $.agent.report(reportOf('NOTE-A: half done', 'a1') as any)
  expect(r.text).toBe('Fewer stopped this helper because its chat had grown long, and could not start a fresh one (a Stop stands). The note of where it stopped:\nNOTE-A: half done')
})

test('helpers together: reports of helpers one turn started reach the main chat in one message', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  helpers(on, $, () => ({ size: 1000, text: 'x' }))
  on('turn.start', ($x: unknown, e: any) => ({ turnId: e.turnId }))
  await start($)
  await $.turn.start({ turnId: 'm1', text: 'review the four parts' } as any)
  for (const p of ['part one', 'part two', 'part three']) await $.agent.spawn({ ...spawnOf('SK-JOB ' + p), description: p })
  // (the first two held: the main chat is not woken for them)
  expect((await $.agent.report(reportOf('ONE', 'a1') as any)).consumed).toContain('Fewer holds this report')
  expect((await $.agent.report(reportOf('TWO', 'a2') as any)).consumed).toContain('Fewer holds this report')
  const last = await $.agent.report(reportOf('THREE', 'a3') as any)
  expect(last.text).toBe('Fewer held the reports of the 3 helpers started together, so they reach you in one message. Each report, as its helper wrote it:\n\n[the helper "part one"]\nONE\n\n[the helper "part two"]\nTWO\n\n[the helper "part three"]\nTHREE')
  // a helper alone in its turn, and helpers of two turns: as they come
  await $.turn.start({ turnId: 'm2', text: 'one more' } as any)
  await $.agent.spawn({ ...spawnOf('SK-JOB alone'), description: 'alone' })
  expect((await $.agent.report(reportOf('ALONE', 'a4') as any)).text).toBe('ALONE')
  await $.agent.spawn({ ...spawnOf('SK-JOB first'), description: 'first' })
  await $.turn.start({ turnId: 'm3', text: 'and another' } as any)
  await $.agent.spawn({ ...spawnOf('SK-JOB second'), description: 'second' })
  expect((await $.agent.report(reportOf('FIRST', 'a5') as any)).text).toBe('FIRST')
  expect((await $.agent.report(reportOf('SECOND', 'a6') as any)).text).toBe('SECOND')
  // a foreground helper is never held
  await $.turn.start({ turnId: 'm4', text: 'two in front' } as any)
  await $.agent.spawn({ ...spawnOf('SK-JOB f1', false), description: 'f1' })
  await $.agent.spawn({ ...spawnOf('SK-JOB f2', false), description: 'f2' })
  expect((await $.agent.report(reportOf('F1', 'a7') as any)).text).toBe('F1')
})

test('helpers together: a helper whose report comes with no text still closes its batch, so the report held for its sibling reaches the main chat once', async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  let n = 0
  on('agent.spawn', () => ({ model: 'claude-opus-5-5', agentId: `a${++n}` }))
  // (a report the hooks beneath answer with no text: they consumed it, the one answer with no text
  // Claude Code 2.1.332 takes; its kit skips one with neither, as { text: null })
  on('agent.report', ($x: unknown, e: any) => (e.text === 'NO TEXT' ? { consumed: 'held beneath' } : { text: e.text, review: 'none' }))
  on('turn.start', ($x: unknown, e: any) => ({ turnId: e.turnId }))
  await start($)
  const noText = (agentId: string) => reportOf('NO TEXT', agentId, 'failed')
  // the last of its batch with no text: the held report reaches the main chat with it, it in its
  // place, said to have come with no text
  await $.turn.start({ turnId: 'm1', text: 'two parts' } as any)
  for (const p of ['part one', 'part two']) await $.agent.spawn({ ...spawnOf('SK-JOB ' + p), description: p })
  expect((await $.agent.report(reportOf('ONE', 'a1') as any)).consumed).toContain('Fewer holds this report')
  const last = await $.agent.report(noText('a2') as any)
  expect(last.consumed).toBeUndefined()
  expect(last.text).toBe('Fewer held the reports of the 2 helpers started together, so they reach you in one message. Each report, as its helper wrote it:\n\n[the helper "part one"]\nONE\n\n[the helper "part two"]\n(this report came with no text)')
  // one with no text before the others end: it goes on as the hooks beneath answered it (nothing
  // held by Fewer), and the last of the others carries the ones held, it in its place, said to have
  // come with no text: every helper started counted and named, whichever order they end in
  await $.turn.start({ turnId: 'm2', text: 'three parts' } as any)
  for (const p of ['part three', 'part four', 'part five']) await $.agent.spawn({ ...spawnOf('SK-JOB ' + p), description: p })
  const first = await $.agent.report(noText('a3') as any)
  expect(first.consumed).toBe('held beneath')
  expect(first.text).toBeUndefined()
  expect((await $.agent.report(reportOf('FOUR', 'a4') as any)).consumed).toContain('Fewer holds this report')
  expect((await $.agent.report(reportOf('FIVE', 'a5') as any)).text).toBe('Fewer held the reports of the 3 helpers started together, so they reach you in one message. Each report, as its helper wrote it:\n\n[the helper "part three"]\n(this report came with no text)\n\n[the helper "part four"]\nFOUR\n\n[the helper "part five"]\nFIVE')
  // each held report once: a later helper's report carries none of them
  await $.turn.start({ turnId: 'm3', text: 'one more' } as any)
  await $.agent.spawn({ ...spawnOf('SK-JOB alone'), description: 'alone' })
  expect((await $.agent.report(reportOf('ALONE', 'a6') as any)).text).toBe('ALONE')
  // nothing held by Fewer (the one before came with no text): the last goes on as it came
  await $.turn.start({ turnId: 'm4', text: 'two more' } as any)
  for (const p of ['part six', 'part seven']) await $.agent.spawn({ ...spawnOf('SK-JOB ' + p), description: p })
  expect((await $.agent.report(noText('a7') as any)).consumed).toBe('held beneath')
  expect((await $.agent.report(reportOf('SEVEN', 'a8') as any)).text).toBe('SEVEN')
})

test('read-only helpers: an Explore or Plan helper reads whole files with fewer read; exact lines, pictures and other helpers as before', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  helpers(on, $, () => ({ size: 0, text: 'x' }))
  await start($)
  await $.agent.spawn({ ...spawnOf('SK-JOB look around'), subagentType: 'Explore' })
  await $.agent.spawn({ ...spawnOf('SK-JOB plan it'), subagentType: 'Plan' })
  await $.agent.spawn(spawnOf('SK-JOB fix it'))
  const read = (agentId: string, more = {}) => $.tool.call({ tool: 'Read', file_path: '/w/calc/n01.py', agentId, ...more } as any)
  const steered = (r: any) => said(r).includes('Fewer: in this helper, read files with `fewer read` (Bash), not Read: `fewer read /w/calc/n01.py`')
  expect(steered(await read('a1'))).toBe(true)
  expect(steered(await read('a2'))).toBe(true)
  // (exact lines, a picture, a PDF: Read as before; a general-purpose helper and the main chat too)
  expect(steered(await read('a1', { offset: 10, limit: 20 }))).toBe(false)
  expect(steered(await $.tool.call({ tool: 'Read', file_path: '/w/shot.PNG', agentId: 'a1' } as any))).toBe(false)
  expect(steered(await $.tool.call({ tool: 'Read', file_path: '/w/spec.pdf', agentId: 'a1' } as any))).toBe(false)
  expect(steered(await read('a3'))).toBe(false)
  expect(steered(await $.tool.call({ tool: 'Read', file_path: '/w/calc/n01.py' } as any))).toBe(false)
  // off (autoclear = off): as before
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\nautoclear = off\n'
  await $.agent.spawn({ ...spawnOf('SK-JOB look again'), subagentType: 'Explore' })
  expect(steered(await read('a4'))).toBe(false)
})

test("a workflow's agents start with Fewer's recipe and their files read ahead, as a helper's job does", async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  const started: string[] = []
  const runs: { argv: readonly string[]; stdin?: string }[] = []
  on('agent.spawn', ($x: unknown, e: any) => {
    started.push(e.prompt)
    return { model: 'claude-opus-5-5', agentId: `a${started.length}` }
  })
  on('process.run', ($x: unknown, e: any) => {
    runs.push({ argv: e.argv, stdin: e.init?.stdin })
    if (e.argv[1] === '--version') return e.argv[0] === 'fewer' ? { value: { exitCode: 0, stdout: 'fewer 1.2.19\n', stderr: '' } } : { deny: 'spawn failed: ENOENT' }
    const job = JSON.parse(e.init.stdin).tool_input.prompt
    return { value: { exitCode: 0, stdout: JSON.stringify({ hookSpecificOutput: { hookEventName: 'PreToolUse', updatedInput: { prompt: job + '\n\nRECIPE\n\nAHEAD' } } }), stderr: '' } }
  })
  await start($)
  const wf = { ...spawnOf('Read calc/n01.py whole', false, 'workflow-subagent'), workflow: { runId: 'w1' } }
  await $.agent.spawn(wf as any)
  expect(started).toEqual(['Read calc/n01.py whole\n\nRECIPE\n\nAHEAD'])
  const hook = runs.find((r) => r.argv[1] === 'hook')!
  expect(hook.argv).toEqual(['fewer', 'hook', 'agent-job'])
  expect(JSON.parse(hook.stdin!)).toEqual({ tool_name: 'Agent', permission_mode: 'default', tool_input: { description: 'review the ledger', prompt: 'Read calc/n01.py whole', subagent_type: 'workflow-subagent' } })
  // (a helper the Agent tool starts: Claude Code's PreToolUse hook does it, so as it is)
  await $.agent.spawn(spawnOf('Read calc/n02.py whole'))
  expect(started[1]).toBe('Read calc/n02.py whole')
  // (Fewer's program looked for once; off: as it is)
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\nautoclear = off\n'
  await $.agent.spawn(wf as any)
  expect(started[2]).toBe('Read calc/n01.py whole')
  expect(runs.filter((r) => r.argv[1] === '--version').length).toBeLessThanOrEqual(4)
})

test("a workflow's agent: a failed call to Fewer is made again, a missed look for Fewer is made again, and why it gave up is noted", async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  const written: Record<string, string> = {}
  on('fs.write', ($x: unknown, e: any) => {
    written[e.path] = e.text
    return { value: undefined }
  })
  const started: string[] = []
  on('agent.spawn', ($x: unknown, e: any) => {
    started.push(e.prompt)
    return { model: 'claude-opus-5-5', agentId: `a${started.length}` }
  })
  // (the first look for Fewer finds nothing, as a busy machine's timeout would; then it is there.
  // Its hook fails once, then answers)
  let looks = 0
  let hooks = 0
  let failing = 1
  on('process.run', ($x: unknown, e: any) => {
    if (e.argv[1] === '--version') {
      looks += 1
      // (each look tries ~/.local/bin/fewer, then fewer on PATH: the first look's two fail)
      return looks <= 2 || e.argv[0] !== 'fewer' ? { deny: 'spawn failed: ENOENT' } : { value: { exitCode: 0, stdout: 'fewer 1.2.21\n', stderr: '' } }
    }
    hooks += 1
    if (hooks <= failing) return { value: { exitCode: 1, stdout: '', stderr: 'busy' } }
    const job = JSON.parse(e.init.stdin).tool_input.prompt
    return { value: { exitCode: 0, stdout: JSON.stringify({ hookSpecificOutput: { hookEventName: 'PreToolUse', updatedInput: { prompt: job + '\n\nRECIPE' } } }), stderr: '' } }
  })
  await start($)
  const wf = { ...spawnOf('Read calc/n01.py whole', false, 'workflow-subagent'), workflow: { runId: 'w1' } }
  // (no Fewer found the first time: as it is, and noted)
  await $.agent.spawn(wf as any)
  expect(started[0]).toBe('Read calc/n01.py whole')
  expect(written['/home/u/.fewer/plugin-log.json']).toContain('workflow agent: no fewer program found')
  // (found the next time; its hook fails once and answers the second time)
  await $.agent.spawn(wf as any)
  expect(started[1]).toBe('Read calc/n01.py whole\n\nRECIPE')
  expect(hooks).toBe(2)
  // (both calls fail: as it is, and why noted)
  failing = 99
  await $.agent.spawn(wf as any)
  expect(started[2]).toBe('Read calc/n01.py whole')
  expect(written['/home/u/.fewer/plugin-log.json']).toContain('workflow agent: no recipe (exit 1, busy)')
})

test("the workflow guide is given as Fewer's card, the guide saved for --all; other skills and off: as they are", async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  const written: Record<string, string> = {}
  on('fs.write', ($x: unknown, e: any) => {
    written[e.path] = e.text
    return { value: undefined }
  })
  on('process.run', ($x: unknown, e: any) => {
    if (e.argv[1] === '--version') return e.argv[0] === 'fewer' ? { value: { exitCode: 0, stdout: 'fewer 1.2.19\n', stderr: '' } } : { deny: 'spawn failed: ENOENT' }
    return { value: { exitCode: 0, stdout: "Fewer's card for Claude Code's Workflow tool: ...\n", stderr: '' } }
  })
  on('skill.prompt', ($x: unknown, e: any) => ({ text: e.text }))
  await start($)
  const r = await $.skill.prompt({ skill: 'workflow-authoring', text: 'THE WHOLE GUIDE', frontmatter: {}, source: 'built-in' } as any)
  expect(r.text).toBe("Fewer's card for Claude Code's Workflow tool: ...")
  expect(Object.entries(written).find(([p]) => p.endsWith('/.fewer/builtin-skills/workflow-authoring.md'))?.[1]).toBe('THE WHOLE GUIDE')
  expect((await $.skill.prompt({ skill: 'commit', text: 'COMMIT', frontmatter: {}, source: 'built-in' } as any)).text).toBe('COMMIT')
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\nautoclear = off\n'
  expect((await $.skill.prompt({ skill: 'workflow-authoring', text: 'THE WHOLE GUIDE', frontmatter: {}, source: 'built-in' } as any)).text).toBe('THE WHOLE GUIDE')
})

test('fresh chats wait while a helper runs in the background', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  helpers(on, $, () => 'r')
  await start($)
  await $.agent.spawn(spawnOf('SK-JOB background'))
  await longChat($, 200000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  // its report came: a fresh chat again
  await $.agent.report(reportOf('done', 'a1') as any)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 1; i++) await clock.advance(250)
  expect(commands).toEqual(['clear'])
})

// The smaller main chat for background helpers (1.3; `short_report = on`). Claude Code beneath
// the plugin: a made-up machine as `machine` makes it, whose session keeps its transcript at
// SHORT_TRANSCRIPT and runs in /work, and Fewer's program at `bin` (null: none; a test may set it
// later), which answers --version; each run of its `hook agent-done` is recorded (its input, the
// folder it ran in) and answered by `hook`. SHORT_HOOK answers as Fewer's own hook does: for a
// reply with notes, the Agent tool's own result with the notes' lines out and Fewer's line in
// (SHORT_LINE: for that many files); for any other reply, nothing. `noted`: what the plugin
// wrote down of the smaller main chat (plugin-log.json in Fewer's store), a line each
const SHORT_TRANSCRIPT = '/home/u/.claude/projects/-work/5d0c2a.jsonl'
const SHORT_LINE = (files: number) =>
  `fewer: this helper's notes on ${files === 1 ? '1 file' : `${files} files`} are in fewer's store, not shown here: \`fewer notes 67bd27e2f8741a3ad371cf8a35e8c478-88\` prints them (with FILE... after it: those files' only).`
const SHORT_NOTES_HEAD = 'Notes per file:\n'
const SHORT_TWO_NOTES = SHORT_NOTES_HEAD + '- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1.'
const shortPrinted = (stdout: string, exitCode = 0) => ({ value: { exitCode, stdout, stderr: '' } })
const SHORT_HOOK = (input: any) => {
  const text: string = input.tool_response.content[0].text
  const at = text.indexOf(SHORT_NOTES_HEAD + '- ')
  if (at < 0) return shortPrinted('')
  const head = text.slice(0, at + SHORT_NOTES_HEAD.length)
  const notes = text.slice(head.length).split('\n').filter((l) => l.startsWith('- ')).length
  return shortPrinted(JSON.stringify({ hookSpecificOutput: { hookEventName: 'PostToolUse', updatedToolOutput: { ...input.tool_response, content: [{ type: 'text', text: head + SHORT_LINE(notes) }] } } }))
}
function shortMachine(on: any, files: Files, bin: string | null) {
  let log = '[]'
  const noted = (): string[] => JSON.parse(log).map((n: { what: string }) => n.what).filter((w: string) => w.startsWith('the smaller main chat: '))
  const m = { bin, hook: SHORT_HOOK as (input: any) => unknown, runs: [] as { argv: readonly string[]; cwd?: string; input: any }[], looks: 0, noted }
  on('fs.write', ($: unknown, e: { path: string; text: string }) => {
    if (e.path === '/home/u/.fewer/plugin-log.json') log = e.text
    return { value: undefined }
  })
  mock.env(on, { HOME: '/home/u' })
  on('session.info', () => ({ value: { platform: 'macos', isHosted: false, transcriptPath: SHORT_TRANSCRIPT } }))
  on('session.cwd', () => ({ value: '/work' }))
  on('fs.exists', ($: unknown, e: { path: string }) => ({ value: e.path in files }))
  on('fs.stat', ($: unknown, e: { path: string }) => (e.path in files ? { value: { kind: files[e.path] === '' ? 'dir' : 'file', size: files[e.path].length, mtimeMs: 1, isLink: false } } : MISSING))
  on('fs.read', ($: unknown, e: { path: string }) => (e.path in files ? { value: files[e.path] } : { deny: 'fs.read failed: ENOENT' }))
  on('session.start', () => ({ cwd: '/work' }))
  on('command.register', () => ({ value: undefined }))
  on('ui.toast', () => ({ value: undefined }))
  on('process.run', ($: unknown, e: any) => {
    if (e.argv[1] === '--version') m.looks += 1
    if (e.argv[0] !== m.bin) return { deny: 'spawn failed: ENOENT' }
    if (e.argv[1] === '--version') return shortPrinted('fewer 1.3.0\n')
    if (e.argv[1] !== 'hook' || e.argv[2] !== 'agent-done') return shortPrinted('')
    const input = JSON.parse(e.init.stdin)
    m.runs.push({ argv: e.argv, cwd: e.init.cwd, input })
    return m.hook(input)
  })
  return m
}
const SHORT_ON = 'savers.on = 2026-12-04\nshort_report = on\n'
const SHORT_FEWER = '/home/u/.local/bin/fewer'
const SHORT_REVIEWED = 'RATE is 1 in both.\n\n' + SHORT_TWO_NOTES

test("the smaller main chat (short_report = on): a background helper's report is the text Fewer's hook gives back for it, run with the input Claude Code gives it for a foreground helper's result", async ($, on) => {
  mock.clock(on)
  const m = shortMachine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nshort_report = ON # mine\n' }, SHORT_FEWER)
  chat(on)
  helpers(on, $, () => ({ size: 1000, text: 'x' }))
  await start($)
  await $.agent.spawn(spawnOf('SK-JOB review a.py and b.py'))
  const r = await $.agent.report(reportOf(SHORT_REVIEWED, 'a1') as any)
  expect(r.text).toBe('RATE is 1 in both.\n\n' + SHORT_NOTES_HEAD + SHORT_LINE(2))
  // (Claude Code's own review of the report goes on with it)
  expect(r.review).toBe('none')
  expect(m.runs).toEqual([
    {
      argv: [SHORT_FEWER, 'hook', 'agent-done'],
      cwd: '/work',
      input: { hook_event_name: 'PostToolUse', tool_name: 'Agent', transcript_path: SHORT_TRANSCRIPT, cwd: '/work', tool_response: { status: 'completed', agentId: 'a1', content: [{ type: 'text', text: SHORT_REVIEWED }] } },
    },
  ])
  // (noted for Fewer's own checks and the benchmark: the two sizes, no word of the report)
  expect(m.noted()).toEqual([`the smaller main chat: a background helper's report without its kept notes (${SHORT_REVIEWED.length} characters: ${r.text.length})`])
  // a report the hook gives nothing back for (no note kept): as its helper wrote it
  await $.agent.spawn(spawnOf('SK-JOB say the RATE'))
  expect((await $.agent.report(reportOf('RATE is 1.', 'a2') as any)).text).toBe('RATE is 1.')
  expect(m.runs.length).toBe(2)
  expect(m.noted().length).toBe(1)
  // left as they are, Fewer's hook not run: a helper that was stopped or failed; one in the
  // foreground (Claude Code runs Fewer's hook on its result itself); a fork, a helper's own
  // helper and a teammate; one started in another folder than the session's
  const left = async (spawn: object, status = 'completed') => {
    const { agentId } = await $.agent.spawn(spawn as any)
    return (await $.agent.report(reportOf(SHORT_REVIEWED, agentId, status) as any)).text
  }
  expect(await left(spawnOf('SK-JOB stopped'), 'stopped')).toBe(SHORT_REVIEWED)
  expect(await left(spawnOf('SK-JOB failed'), 'failed')).toBe(SHORT_REVIEWED)
  expect(await left(spawnOf('SK-JOB in front', false))).toBe(SHORT_REVIEWED)
  expect(await left({ ...spawnOf('SK-JOB fork'), fork: true })).toBe(SHORT_REVIEWED)
  expect(await left({ ...spawnOf('SK-JOB child'), parentAgentId: 'a1' })).toBe(SHORT_REVIEWED)
  expect(await left({ ...spawnOf('SK-JOB mate'), name: 'mate', isTeammate: true })).toBe(SHORT_REVIEWED)
  expect(await left({ ...spawnOf('SK-JOB elsewhere'), cwd: '/elsewhere' })).toBe(SHORT_REVIEWED)
  expect(m.runs.length).toBe(2)
  // a helper with no folder of its own runs in the session's: cut
  expect(await left({ ...spawnOf('SK-JOB here'), cwd: undefined })).toBe('RATE is 1 in both.\n\n' + SHORT_NOTES_HEAD + SHORT_LINE(2))
})

test("the smaller main chat: off unless Fewer's config says short_report = on, and never while Fewer is off: the report as its helper wrote it, Fewer's program not run", async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  const m = shortMachine(on, files, SHORT_FEWER)
  chat(on)
  helpers(on, $, () => ({ size: 1000, text: 'x' }))
  await start($)
  // (not set; set to off; Fewer turned off; Fewer never set up)
  const offs = ['savers.on = 2026-12-04\n', 'savers.on = 2026-12-04\nshort_report = off\n', 'savers.on = 2026-12-04\nsavers.off = 2026-12-05\nshort_report = on\n', 'short_report = on\n']
  for (const [i, config] of offs.entries()) {
    files['/home/u/.fewer/config'] = config
    await $.agent.spawn(spawnOf('SK-JOB review a.py and b.py'))
    expect((await $.agent.report(reportOf(SHORT_REVIEWED, `a${i + 1}`) as any)).text).toBe(SHORT_REVIEWED)
  }
  expect(m.runs).toEqual([])
  expect(m.looks).toBe(0)
  expect(m.noted()).toEqual([])
  // turned off while a helper runs: Fewer's own hook reads the switch too, and gives nothing back
  files['/home/u/.fewer/config'] = SHORT_ON
  await $.agent.spawn(spawnOf('SK-JOB review a.py and b.py'))
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\n'
  m.hook = () => shortPrinted('')
  expect((await $.agent.report(reportOf(SHORT_REVIEWED, 'a5') as any)).text).toBe(SHORT_REVIEWED)
  expect(m.runs.length).toBe(1)
})

test("a background helper's report goes to Fewer's hook with remember = on or learn = on alone too (its notes or programs kept), and reaches the main chat byte for byte as its helper wrote it; with none of the three switches, or Fewer off, the hook is not run", async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  const m = shortMachine(on, files, SHORT_FEWER)
  // (Fewer's own hook with remember or learn and no short_report: it keeps, and prints nothing)
  m.hook = () => shortPrinted('')
  chat(on)
  helpers(on, $, () => ({ size: 1000, text: 'x' }))
  await start($)
  const report = async (config: string) => {
    files['/home/u/.fewer/config'] = config
    const { agentId } = await $.agent.spawn(spawnOf('SK-JOB review a.py and b.py'))
    return { agentId, r: await $.agent.report(reportOf(SHORT_REVIEWED, agentId) as any) }
  }
  // none of the three: the report as it is, Fewer's program not run (not set; set to off; Fewer
  // turned off; Fewer never set up)
  const offs = ['savers.on = 2026-12-04\n', 'savers.on = 2026-12-04\nremember = off\nlearn = off # mine\nshort_report = off\n', 'savers.on = 2026-12-04\nsavers.off = 2026-12-05\nremember = on\nlearn = on\n', 'remember = on\nlearn = on\n']
  // (each report's own helper's id left out)
  const same = (r: any) => JSON.stringify({ ...r, agentId: undefined })
  const asIs: string[] = []
  for (const config of offs) asIs.push(same((await report(config)).r))
  expect(m.runs).toEqual([])
  expect(m.looks).toBe(0)
  // remember alone, learn alone: the hook run with the input of a foreground helper's result, and
  // the report the same object as with no switch, byte for byte
  const ons = ['savers.on = 2026-12-04\nremember = on\n', 'savers.on = 2026-12-04\nlearn = ON # mine\n']
  for (const [i, config] of ons.entries()) {
    const { agentId, r } = await report(config)
    expect(r.text).toBe(SHORT_REVIEWED)
    expect(same(r)).toBe(asIs[0])
    expect(m.runs.length).toBe(i + 1)
    expect(m.runs[i]).toEqual({
      argv: [SHORT_FEWER, 'hook', 'agent-done'],
      cwd: '/work',
      input: { hook_event_name: 'PostToolUse', tool_name: 'Agent', transcript_path: SHORT_TRANSCRIPT, cwd: '/work', tool_response: { status: 'completed', agentId, content: [{ type: 'text', text: SHORT_REVIEWED }] } },
    })
  }
  expect(asIs.every((a) => a === asIs[0])).toBe(true)
  // (nothing written down: the hook gave nothing back, as it does for a report it leaves)
  expect(m.noted()).toEqual([])
})

test("the smaller main chat: where Fewer's program is not found, or its hook fails, prints no answer or does not end in time, the report goes on as its helper wrote it", async ($, on) => {
  mock.clock(on)
  const m = shortMachine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': SHORT_ON }, null)
  chat(on)
  helpers(on, $, () => ({ size: 1000, text: 'x' }))
  await start($)
  let n = 0
  const report = async () => {
    await $.agent.spawn(spawnOf('SK-JOB review a.py and b.py'))
    return (await $.agent.report(reportOf(SHORT_REVIEWED, `a${++n}`) as any)).text
  }
  // no program of Fewer's anywhere
  expect(await report()).toBe(SHORT_REVIEWED)
  expect(m.runs).toEqual([])
  expect(m.looks).toBeGreaterThan(0)
  // (there now: looked for again) its hook ends with 1, whatever it printed; prints what is no
  // answer; answers without a result (a handoff's note); cannot be run, or not in time
  m.bin = SHORT_FEWER
  const cut = (SHORT_HOOK({ tool_response: { content: [{ type: 'text', text: SHORT_REVIEWED }] } }) as any).value.stdout
  const fails = [() => shortPrinted(cut, 1), () => shortPrinted('fewer: not a hook'), () => shortPrinted(JSON.stringify({ hookSpecificOutput: { hookEventName: 'PostToolUse', additionalContext: 'fewer: the helper above handed off' } })), () => ({ deny: 'process.run timed out after 20000 ms' })]
  for (const hook of fails) {
    m.hook = hook
    expect(await report()).toBe(SHORT_REVIEWED)
  }
  expect(m.runs.length).toBe(4)
  // (why each was left, noted: never a word of the report or of what the hook printed)
  const left = (why: string) => `the smaller main chat: a background helper's report left as it is (${why})`
  expect(m.noted().slice(0, 4)).toEqual([left('no fewer program found'), left('its hook ended with 1'), left('its hook printed no result'), left('its hook printed no result')])
  expect(m.noted()[4]).toContain('timed out')
  expect(m.noted().join('\n')).not.toContain('RATE')
  // and once the hook answers: its text
  m.hook = SHORT_HOOK
  expect(await report()).toBe('RATE is 1 in both.\n\n' + SHORT_NOTES_HEAD + SHORT_LINE(2))
  expect(m.noted().length).toBe(6)
})

test('the smaller main chat with helpers together: each report is cut by itself, then they reach the main chat in one message; a fresh helper\'s report is left as Fewer made it', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': SHORT_ON }
  const m = shortMachine(on, files, SHORT_FEWER)
  chat(on)
  helpers(on, $, () => ({ size: 20000, text: 'DONE by the fresh helper.\n\n' + SHORT_TWO_NOTES }))
  on('turn.start', ($x: unknown, e: any) => ({ turnId: e.turnId }))
  await start($)
  await $.turn.start({ turnId: 'm1', text: 'review the two parts' } as any)
  for (const p of ['part one', 'part two']) await $.agent.spawn({ ...spawnOf('SK-JOB ' + p), description: p })
  // (the first is held, cut already: the main chat is not woken for it)
  expect((await $.agent.report(reportOf('ONE: RATE is 1.\n\n' + SHORT_NOTES_HEAD + '- a.py: RATE 1, line 1.', 'a1') as any)).consumed).toContain('Fewer holds this report')
  expect(m.runs.length).toBe(1)
  const last = await $.agent.report(reportOf('TWO: RATE is 1 in both.\n\n' + SHORT_NOTES_HEAD + '- b.py: RATE 1, line 1.\n- c.py: RATE 1, line 1.', 'a2') as any)
  expect(last.text).toBe(
    'Fewer held the reports of the 2 helpers started together, so they reach you in one message. Each report, as its helper wrote it:\n\n' +
      `[the helper "part one"]\nONE: RATE is 1.\n\n${SHORT_NOTES_HEAD}${SHORT_LINE(1)}\n\n[the helper "part two"]\nTWO: RATE is 1 in both.\n\n${SHORT_NOTES_HEAD}${SHORT_LINE(2)}`,
  )
  expect(m.runs.map((r) => r.input.tool_response.agentId)).toEqual(['a1', 'a2'])
  // with fresh helpers on, a helper Fewer stopped: its note goes to a fresh helper, whose report
  // is the answer as before (not the stopped helper's own words: Fewer's hook is not run on it)
  files['/home/u/.fewer/config'] = SHORT_ON + 'fresh_helpers = on\n'
  await $.turn.start({ turnId: 'm2', text: 'and a long one' } as any)
  await $.agent.spawn(spawnOf('SK-JOB long'))
  await helperStep($, 'a3', 250000)
  expect(refused(await $.tool.call({ tool: 'Bash', command: 'x', agentId: 'a3' } as any))).toBe(true)
  expect((await $.agent.report(reportOf('NOTE-A: a.py done', 'a3') as any)).text).toBe('DONE by the fresh helper.\n\n' + SHORT_TWO_NOTES)
  expect(m.runs.length).toBe(2)
})

// Background work that has ended (1.3). Claude Code beneath the plugin for the tools that start
// work in the background, each answering the task it started as Claude Code does: a command whose
// text ends with "# <id>" runs in the background as task <id>, "refused" is refused and "failed"
// fails; a monitor's task is its description, a workflow's its name. And a task's notification
// as Claude Code writes it into the chat (no `how`: a monitor's line, the task still runs)
function work(on: any) {
  on('classic.Stop', () => ({}))
  on('tool.call', ($: unknown, e: any) => {
    if (e.tool === 'TaskStop') return { result: { message: 'stopped', task_id: e.task_id, task_type: 'local_bash' } }
    if (e.tool === 'Monitor') return { result: { taskId: e.description, timeoutMs: e.timeout_ms } }
    if (e.tool === 'Workflow') return { result: { status: 'async_launched', taskId: e.name } }
    if (e.command === 'refused') return { deny: 'not allowed here' }
    const id = /# (\S+)$/.exec(e.command)?.[1]
    return { result: { stdout: '', stderr: '', interrupted: false, ...(id ? { backgroundTaskId: id } : {}) }, ...(e.command === 'failed' ? { isError: true } : {}) }
  })
}
const NOTICE = (id: string, how?: string) =>
  `<task-notification>\n<task-id>${id}</task-id>\n<tool-use-id>toolu_${id}</tool-use-id>\n<output-file>/tmp/tasks/${id}.output</output-file>\n` +
  `${how ? `<status>${how}</status>\n` : ''}<summary>Background task "${id}" ${how ?? 'wrote a line'}</summary>\n</task-notification>`
const NOTIFIED = { wait: false, origin: { kind: 'task-notification' } } as const

test('autoclear: while a command, a monitor or a workflow runs in the background the chat stays; once the last has ended, the next message goes to a fresh chat', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  work(on)
  await start($)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.tool.call({ tool: 'Monitor', description: 'm1', timeout_ms: 300000, command: 'tail -f build.log' } as any)
  await $.tool.call({ tool: 'Workflow', name: 'w1' } as any)
  await longChat($, 200000)
  const stays = async () => (await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop === undefined
  expect(await stays()).toBe(true)
  // the command ended: the monitor and the workflow still run
  await $.prompt.submit({ text: NOTICE('b1', 'completed'), ...NOTIFIED } as any)
  expect(await stays()).toBe(true)
  // a line of the monitor is not its end, nor is a word that does not say it ended; the workflow
  // failed: the monitor still runs
  await $.prompt.submit({ text: NOTICE('m1'), ...NOTIFIED } as any)
  await $.prompt.submit({ text: NOTICE('m1', 'running'), ...NOTIFIED } as any)
  await $.prompt.submit({ text: NOTICE('w1', 'failed'), ...NOTIFIED } as any)
  expect(await stays()).toBe(true)
  // the same words typed by the person end nothing
  await $.prompt.submit({ text: NOTICE('m1', 'completed'), ...TYPED, turnId: 't-running' } as any)
  expect(await stays()).toBe(true)
  // Claude stopped the monitor: nothing runs, and the next message goes to a fresh chat
  await $.tool.call({ tool: 'TaskStop', task_id: 'm1' } as any)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 1; i++) await clock.advance(250)
  expect(commands).toEqual(['clear'])
})

test('autoclear: a command the person moved to the background counts until it ends; a refused or failed call, and a helper\'s own command, do not', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  work(on)
  await start($)
  // nothing started: refused, failed, and a helper's own (it ends with the helper)
  await $.tool.call({ tool: 'Bash', command: 'refused', run_in_background: true } as any)
  await $.tool.call({ tool: 'Bash', command: 'failed', run_in_background: true } as any)
  await $.tool.call({ tool: 'Bash', command: 'make all # h1', run_in_background: true, agentId: 'a1' } as any)
  await longChat($, 200000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 1; i++) await clock.advance(250)
  expect(commands).toEqual(['clear'])
  // a command not asked to run in the background, whose result names a task (the person moved it
  // there, or it ran past its time): the chat stays until its notification says how it ended
  await $.tool.call({ tool: 'Bash', command: 'npm test # b2' } as any)
  await longChat($, 200000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  await $.prompt.submit({ text: `two tasks ended\n${NOTICE('zz', 'completed')}\n${NOTICE('b2', 'killed')}`, ...NOTIFIED } as any)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 2; i++) await clock.advance(250)
  expect(commands).toEqual(['clear', 'clear'])
})

test('the history librarian waits for background work too, and cuts once it has ended', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'trim = on\n' }, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  work(on)
  // (a chat with enough to cut: without the wait, the first reply's end would run /compact)
  on('session.messages', () => ({ value: history(8) }))
  await start($)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await longChat($, 90000)
  await clock.advance(250)
  expect(commands).toEqual([])
  await $.prompt.submit({ text: NOTICE('b1', 'completed'), ...NOTIFIED } as any)
  await longChat($, 90000)
  for (let i = 0; i < 4 && commands.length < 1; i++) await clock.advance(250)
  expect(commands).toEqual(['compact'])
})

// Claude Code's own list of the work in flight at an end of a reply (the Stop event's
// background_tasks), as 2.1.332 gives it
const IN_FLIGHT = (...tasks: [string, string, string][]) => ({ stop_hook_active: false, background_tasks: tasks.map(([id, type, description]) => ({ id, type, status: 'running', description })), session_crons: [] })

test('autoclear: a notification that says stopped ends its task, as completed, failed and killed do', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  work(on)
  await start($)
  await $.tool.call({ tool: 'Workflow', name: 'w1' } as any)
  await longChat($, 200000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  await $.prompt.submit({ text: NOTICE('w1', 'stopped'), ...NOTIFIED } as any)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 1; i++) await clock.advance(250)
  expect(commands).toEqual(['clear'])
})

test("autoclear: work Claude Code no longer lists at a reply's end has ended (a monitor at its time limit, a workflow or a helper with no notification, work with no task named); a helper's Stop, or one with no list, changes nothing", async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  const { commands } = engine(on)
  work(on)
  on('agent.spawn', () => ({ model: 'claude-opus-5-5', agentId: 'a1' }))
  await start($)
  await $.tool.call({ tool: 'Monitor', description: 'm1', timeout_ms: 4000, command: 'tail -f build.log' } as any)
  await $.tool.call({ tool: 'Workflow', name: 'w1' } as any)
  await $.tool.call({ tool: 'Bash', command: 'make serve', run_in_background: true } as any)
  await $.agent.spawn(spawnOf('SK-JOB background'))
  const stays = async () => (await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop === undefined
  await $.classic.Stop(IN_FLIGHT(['m1', 'monitor', 'm1'], ['w1', 'workflow', 'w1'], ['bs', 'shell', 'make serve'], ['a1', 'subagent', 'SK-JOB']))
  await longChat($, 200000)
  expect(await stays()).toBe(true)
  // (the monitor reached its time limit: no notification; the rest still runs)
  await $.classic.Stop(IN_FLIGHT(['w1', 'workflow', 'w1'], ['bs', 'shell', 'make serve'], ['a1', 'subagent', 'SK-JOB']))
  await longChat($, 200000)
  expect(await stays()).toBe(true)
  // (a helper's own Stop, and one with no list, as an older Claude Code raises it: nothing ends)
  await $.classic.Stop({ ...IN_FLIGHT(), agent_id: 'a1', agent_type: 'general-purpose' })
  await $.classic.Stop({ stop_hook_active: false })
  await longChat($, 200000)
  expect(await stays()).toBe(true)
  // (the workflow and the helper ended with no notification; the command with no task named still runs)
  await $.classic.Stop(IN_FLIGHT(['bs', 'shell', 'make serve']))
  await longChat($, 200000)
  expect(await stays()).toBe(true)
  expect(commands).toEqual([])
  // (nothing in flight)
  await $.classic.Stop(IN_FLIGHT())
  await longChat($, 200000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && commands.length < 1; i++) await clock.advance(250)
  expect(commands).toEqual(['clear'])
})

// The small chat while work runs (1.3; `busy = compact` or `busy = fresh`). Claude Code beneath
// the plugin: each command recorded; /compact runs until the test has raised its compaction
// (`compacting`: Claude Code's own summary, beneath the plugin's hook, and the compacted chat's
// start, Fewer's card beneath as Fewer's start hook gives it), whose context is kept in `told`;
// /clear the same way (`clearing`: the chat's end and the fresh one's start); the plugin's log
function busy(on: any, $: any, clock: any) {
  const commands: string[] = []
  const told: string[][] = []
  const written: Record<string, string> = {}
  let release = () => {}
  on('prompt.submit', ($x: unknown, e: any) => ({ text: e.text, origin: e.origin }))
  on('session.compact', () => ({ messages: [{ role: 'user', text: 'summary', toolUses: [] }] }))
  on('classic.SessionStart', ($x: unknown, e: any) => ({ additionalContext: [`Carried over from the chat before this ${e.source === 'compact' ? 'compaction' : '/clear'}: where the person was.`] }))
  on('fs.write', ($x: unknown, e: any) => {
    written[e.path] = e.text
    return { value: undefined }
  })
  on('command.run', async ($x: unknown, e: any) => {
    commands.push(e.command)
    if (e.command === 'compact' || e.command === 'clear') await new Promise<void>((r) => (release = r))
    return { text: '' }
  })
  const compacting = async () => {
    const summary = await $.session.compact({ trigger: 'manual', messages: history(2) })
    told.push((await $.classic.SessionStart({ source: 'compact' })).additionalContext)
    release()
    await clock.advance(1)
    return summary
  }
  const clearing = async () => {
    await $.session.end({ reason: 'clear', sessionId: 's1' })
    told.push((await $.classic.SessionStart({ source: 'clear' })).additionalContext)
    release()
    await clock.advance(1)
  }
  const log = () => JSON.parse(written['/home/u/.fewer/plugin-log.json'] ?? '[]').map((n: { what: string }) => n.what).filter((w: string) => w.startsWith('busy '))
  // (the marks of Fewer's own compactions, for what Fewer saved: search/src/saved.rs)
  const marks = () => (written['/home/u/.fewer/saved-marks.jsonl'] ?? '').split('\n').filter((l) => l !== '').map((l) => JSON.parse(l))
  return { commands, told, compacting, clearing, log, marks }
}

test("the small chat while work runs (busy = compact): from 150K a reply while work runs, Claude Code's own /compact once the reply has ended, its workflows named; none under it, none with no work, none with busy = off; the next once the chat was under it again", async ($, on) => {
  const clock = mock.clock(on)
  // (busy = off first: with no line, the default makes a fresh chat while work runs, below)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nbusy = off\n' }
  machine(on, files, { HOME: '/home/u' }, 'macos', false, '/home/u/.claude/projects/-work/5d0c2a.jsonl')
  chat(on)
  work(on)
  const b = busy(on, $, clock)
  await start($)
  const ended = async (tokens: number) => {
    await longChat($, tokens)
    for (let i = 0; i < 4; i++) await clock.advance(250)
  }
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.tool.call({ tool: 'Workflow', name: 'w1' } as any)
  await $.classic.Stop(IN_FLIGHT(['b1', 'shell', 'make all'], ['w1', 'workflow', 'review the ledgers']))
  expect(b.marks()).toEqual([])
  // (busy = off: nothing new, whatever the size)
  await ended(400000)
  expect(b.commands).toEqual([])
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\nbusy = compact\n'
  await ended(149999)
  expect(b.commands).toEqual([])
  await ended(150000)
  expect(b.commands).toEqual(['compact'])
  // (Claude Code's own summary; the compacted chat told of the workflow, beside Fewer's card: the
  // command Claude Code names there itself)
  expect((await b.compacting()).messages[0].text).toBe('summary')
  expect(b.told[0][0]).toBe('Carried over from the chat before this compaction: where the person was.')
  expect(b.told[0][1]).toBe('Fewer: this work, started before the compaction, still runs in the background: it reports with a task notification when it ends, and TaskStop stops it by its id.\n- workflow w1: review the ledgers')
  expect(b.told[0].length).toBe(2)
  // (the mark that tells what Fewer saved this compaction was Fewer's: the session, when, started)
  await clock.advance(1)
  expect(b.marks().map((m: any) => [m.v, m.kind, m.session, typeof m.ms, m.started])).toEqual([[1, 'compact', '5d0c2a', 'number', true]])
  // (its sizes in the plugin's log at the next reply's end, numbers only; still past 150K: the next
  // waits until the chat was under it)
  await ended(160000)
  expect(b.log()).toEqual(['busy compact: 150000 tokens a reply before, 160000 after'])
  expect(b.commands).toEqual(['compact'])
  await ended(20000)
  await ended(150000)
  expect(b.commands).toEqual(['compact', 'compact'])
  // (an agent's own compaction while the plugin's /compact runs: the work's lines are the main
  // chat's, not the agent's; only what the hook beneath gives, here the stand-in for Fewer's)
  await $.session.compact({ trigger: 'auto', agentId: 'a1', messages: history(2) })
  expect((await $.classic.SessionStart({ source: 'compact', agent_id: 'a1', agent_type: 'fewer-worker' })).additionalContext).toEqual(['Carried over from the chat before this compaction: where the person was.'])
  await b.compacting()
  expect(b.told[1].length).toBe(2)
  // (a compaction of no one's: Claude Code's /compact, or its own near the window's end, is told nothing)
  await $.session.compact({ trigger: 'auto', messages: history(2) })
  expect((await $.classic.SessionStart({ source: 'compact' })).additionalContext).toEqual(['Carried over from the chat before this compaction: where the person was.'])
  // (the work ended: no compaction, and the next message goes to a fresh chat as any other)
  await $.prompt.submit({ text: NOTICE('b1', 'completed'), ...NOTIFIED } as any)
  await $.classic.Stop(IN_FLIGHT())
  await ended(20000)
  await ended(400000)
  expect(b.commands).toEqual(['compact', 'compact'])
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && b.commands.length < 3; i++) await clock.advance(250)
  expect(b.commands).toEqual(['compact', 'compact', 'clear'])
  await b.clearing()
  expect(b.told[2]).toEqual(['Carried over from the chat before this /clear: where the person was.'])
})

test('busy = compact: none in a helper, none with a notification come in the same moment (the next reply tries again), none with a message held for a fresh chat; busy_at read, and refused out of bounds', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nbusy = compact\nbusy_at = 100000 # mine\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  work(on)
  const b = busy(on, $, clock)
  await start($)
  await $.tool.call({ tool: 'Monitor', description: 'm1', timeout_ms: 300000, command: 'tail -f build.log' } as any)
  // (a helper's turn: never)
  await replied($, 99999)
  await $.turn.complete({ turnId: 't', answer: 'ok', durationMs: 5, isAborted: false, usage: usage(99999) })
  await $.turn.complete({ turnId: 'h', agentId: 'a1', answer: 'ok', durationMs: 5, isAborted: false, usage: usage(500000) })
  for (let i = 0; i < 4; i++) await clock.advance(250)
  expect(b.commands).toEqual([])
  // (a monitor's line came as the reply ended: none; its own reply's end tries again)
  await longChat($, 100000)
  await $.prompt.submit({ text: NOTICE('m1'), ...NOTIFIED } as any)
  for (let i = 0; i < 4; i++) await clock.advance(250)
  expect(b.commands).toEqual([])
  await longChat($, 100000)
  for (let i = 0; i < 4; i++) await clock.advance(250)
  expect(b.commands).toEqual(['compact'])
  await b.compacting()
  // (busy_at out of bounds, or not a whole number: 150K)
  for (const at of ['49999', '900001', '1e5', '120K']) {
    files['/home/u/.fewer/config'] = `savers.on = 2026-12-04\nbusy = compact\nbusy_at = ${at}\n`
    await longChat($, 20000)
    await longChat($, 149999)
    for (let i = 0; i < 4; i++) await clock.advance(250)
    expect(b.commands).toEqual(['compact'])
  }
  await longChat($, 150000)
  for (let i = 0; i < 4; i++) await clock.advance(250)
  expect(b.commands).toEqual(['compact', 'compact'])
  await b.compacting()
  // (Fewer turned off: none)
  files['/home/u/.fewer/config'] = 'savers.off = 2026-12-05\nbusy = compact\n'
  await longChat($, 20000)
  await longChat($, 400000)
  for (let i = 0; i < 4; i++) await clock.advance(250)
  expect(b.commands).toEqual(['compact', 'compact'])
})

test('busy = fresh: from 150K a reply while work runs, the next message goes to a fresh chat, told of each task still running; the work stays noted there until it ends', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\nbusy = fresh\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  work(on)
  const b = busy(on, $, clock)
  await start($)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.tool.call({ tool: 'Monitor', description: 'm1', timeout_ms: 300000, command: 'tail -f build.log' } as any)
  await $.classic.Stop(IN_FLIGHT(['b1', 'shell', 'make all'], ['m1', 'monitor', 'watch the build log']))
  // (under 150K while work runs: it stays; no compaction with this line)
  await longChat($, 149999)
  for (let i = 0; i < 4; i++) await clock.advance(250)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  await longChat($, 150000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && b.commands.length < 1; i++) await clock.advance(250)
  expect(b.commands).toEqual(['clear'])
  await b.clearing()
  expect(b.told[0]).toEqual([
    'Carried over from the chat before this /clear: where the person was.',
    'Fewer: this fresh chat goes on from a longer one, whose work still ran in the background at its last reply: each task reports here with a task notification when it ends (one the user stopped since, or a monitor at its time limit, may send none), and TaskStop stops it by its id.\n- shell b1: make all\n- monitor m1: watch the build log' +
      TIMED(0, 300000),
  ])
  // (the work still runs in the fresh chat: from 80K its next message stays, until the work ends)
  await longChat($, 90000)
  expect(b.log()).toEqual(['busy fresh: 150000 tokens a reply before, 90000 after'])
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBeUndefined()
  await $.prompt.submit({ text: NOTICE('b1', 'completed'), ...NOTIFIED } as any)
  await $.tool.call({ tool: 'TaskStop', task_id: 'm1' } as any)
  await longChat($, 90000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  for (let i = 0; i < 4 && b.commands.length < 2; i++) await clock.advance(250)
  expect(b.commands).toEqual(['clear', 'clear'])
  await b.clearing()
  // (with nothing running, the fresh chat is told nothing more)
  expect(b.told[1]).toEqual(['Carried over from the chat before this /clear: where the person was.'])
})

// The small chat while work runs by default (1.3: no `busy` line). The words the fresh chat is told
const BUSY_HEAD = 'Fewer: this fresh chat goes on from a longer one, whose work still ran in the background at its last reply: each task reports here with a task notification when it ends (one the user stopped since, or a monitor at its time limit, may send none), and TaskStop stops it by its id.'
const CARRIED = 'Carried over from the chat before this /clear: where the person was.'
// What the fresh chat is told of a monitor after its id and description: when it started and the
// latest its time limit stops it, or that it is persistent (the kit's clock starts at 0)
const utc = (ms: number) => `${new Date(ms).toISOString().slice(0, 19).replace('T', ' ')} UTC`
const TIMED = (at: number, ms: number) =>
  ` (started ${utc(at)}: it ends when its command exits, TaskStop or the user stops it, or by ${utc(at + ms)} at the latest, its time limit, and a notification of its end may not come: before waiting on it, see the time with date -u)`
const PERSISTENT = (at: number) =>
  ` (started ${utc(at)}, persistent: no time limit; it ends when its command exits, TaskStop or the user stops it, or the session ends, and a notification of its end may not come)`
// A helper's handoff report (Claude Code's note of its tools first) and what follows it in a fresh
// chat, for a helper started before it: the job it was given
const HANDOFF_REPORT =
  '<tools-used-before-summary>Read ledger.py</tools-used-before-summary>\nHANDOFF: not finished. Do not send this helper more (its chat is full): start a new general-purpose helper with the Agent tool, giving it the original job and this note.\nDONE: rounding in ledger.py:40 fixed. OPEN: ledger.py:90. FACTS: none. NEXT: ledger.py:90.'
const JOB_HEAD =
  'Fewer: this helper was started in the chat before this fresh one, so the original job its note names is not in this chat. ' +
  'Here it is, whole, word for word, up to the line (end of the original job): give the new helper this job and the note above.'

test('by default (no busy line): from 80K a reply while a command or a workflow runs, the next message goes to a fresh chat told of each task still running, and their ends are heard there; while a helper whose job Fewer did not note (a named one) or a monitor whose time limit it was not given runs, the message stays, until it has ended', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  work(on)
  on('agent.spawn', () => ({ model: 'claude-opus-5-5', agentId: 'a1' }))
  on('agent.report', ($x: unknown, e: any) => ({ text: e.text, review: 'none' }))
  const b = busy(on, $, clock)
  const moved = async (n: number) => {
    for (let i = 0; i < 4 && b.commands.length < n; i++) await clock.advance(250)
    expect(b.commands.length).toBe(n)
    await b.clearing()
  }
  const stays = async (tokens: number) => {
    await longChat($, tokens)
    const r = await $.prompt.submit({ text: LONG_ASK, ...TYPED })
    for (let i = 0; i < 4; i++) await clock.advance(250)
    return r.drop === undefined
  }
  await start($)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.tool.call({ tool: 'Monitor', description: 'm1', command: 'tail -f build.log' } as any)
  await $.tool.call({ tool: 'Workflow', name: 'w1' } as any)
  await $.agent.spawn({ ...spawnOf('SK-JOB background'), name: 'reviewer' })
  const [b1, m1, w1, a1]: [string, string, string][] = [['b1', 'shell', 'make all'], ['m1', 'monitor', 'watch the build log'], ['w1', 'workflow', 'review the ledgers'], ['a1', 'subagent', 'review the ledger']]
  // (a named helper and a monitor whose call's result gave no time limit run: the message stays,
  // whatever the size. The named helper's job is not noted, so its handoff could not bring it; the
  // fresh chat could not be told when the monitor's time limit stops it, with no notification)
  await $.classic.Stop(IN_FLIGHT(b1, m1, w1, a1))
  expect(await stays(200000)).toBe(true)
  // (the helper's report came: the monitor still runs, and the message still stays)
  await $.agent.report(reportOf('done', 'a1') as any)
  await $.classic.Stop(IN_FLIGHT(b1, m1, w1))
  expect(await stays(200000)).toBe(true)
  expect(b.commands).toEqual([])
  // (the monitor reached its time limit: Claude Code no longer lists it. Under 80K it stays; from
  // 80K the next message goes to a fresh chat, told of the command and the workflow)
  await $.classic.Stop(IN_FLIGHT(b1, w1))
  expect(await stays(79999)).toBe(true)
  await longChat($, 80000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBe('Fewer: this chat re-reads 80K tokens a reply, so your message goes to a fresh chat; where you were is carried over')
  await moved(1)
  expect(b.commands).toEqual(['clear'])
  expect(b.told[0]).toEqual([CARRIED, `${BUSY_HEAD}\n- shell b1: make all\n- workflow w1: review the ledgers`])
  // (the fresh chat's first reply: Claude Code still lists the work, and it stays noted)
  await $.classic.Stop(IN_FLIGHT(b1, w1))
  await longChat($, 30000)
  expect(b.log()).toEqual(['busy fresh: 80000 tokens a reply before, 30000 after'])
  // (the command's end comes into the fresh chat and is heard there; the workflow still runs: the
  // next fresh chat is told of it alone)
  await $.prompt.submit({ text: NOTICE('b1', 'completed'), ...NOTIFIED } as any)
  await $.classic.Stop(IN_FLIGHT(w1))
  await longChat($, 90000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  await moved(2)
  expect(b.told[1]).toEqual([CARRIED, `${BUSY_HEAD}\n- workflow w1: review the ledgers`])
  // (its end comes into that one; then nothing runs, and the next fresh chat is told nothing more)
  await $.prompt.submit({ text: NOTICE('w1', 'completed'), ...NOTIFIED } as any)
  await $.classic.Stop(IN_FLIGHT())
  await longChat($, 90000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  await moved(3)
  expect(b.told[2]).toEqual([CARRIED])
  expect(b.log()).toEqual(['busy fresh: 80000 tokens a reply before, 30000 after', 'busy fresh: 90000 tokens a reply before, 90000 after'])
  // (a named helper alone keeps the message too, until its report has come)
  await $.agent.spawn({ ...spawnOf('SK-JOB background'), name: 'reviewer' })
  await $.classic.Stop(IN_FLIGHT(a1))
  expect(await stays(90000)).toBe(true)
  await $.agent.report(reportOf('done', 'a1') as any)
  await $.classic.Stop(IN_FLIGHT())
  await longChat($, 90000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  await moved(4)
  expect(b.told[3]).toEqual([CARRIED])
})

test('by default (no busy line) the message goes to a fresh chat while a helper or a monitor runs too: told when each monitor started and the latest its time limit stops it; a helper started before it that hands off there brings the job it was given, whole; busy = off, autoclear = off and Fewer off still keep the message', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  work(on)
  let n = 0
  on('agent.spawn', () => ({ model: 'claude-opus-5-5', agentId: `a${++n}` }))
  on('agent.report', ($x: unknown, e: any) => ({ text: e.text, review: 'none' }))
  const b = busy(on, $, clock)
  const moved = async (k: number) => {
    for (let i = 0; i < 4 && b.commands.length < k; i++) await clock.advance(250)
    expect(b.commands.length).toBe(k)
    await b.clearing()
  }
  // (`cfg` written once the reply has ended: only the message's own read of the switches sees it)
  const stays = async (tokens: number, cfg?: string) => {
    await longChat($, tokens)
    if (cfg !== undefined) files['/home/u/.fewer/config'] = cfg
    const r = await $.prompt.submit({ text: LONG_ASK, ...TYPED })
    for (let i = 0; i < 4; i++) await clock.advance(250)
    return r.drop === undefined
  }
  const JOB = 'Review the ledger module for rounding errors.\n\nList each with its line.'
  await start($)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.tool.call({ tool: 'Monitor', description: 'm1', timeout_ms: 300000, command: 'tail -f build.log' } as any)
  await $.tool.call({ tool: 'Monitor', description: 'm2', persistent: true, command: 'tail -f deploy.log' } as any)
  await $.agent.spawn(spawnOf(`${JOB}\n\nfewer's recipe for fewer steps: read with fewer read.\n\nfewer, before you started: VIEW`))
  await $.agent.spawn(spawnOf('Count the tests.'))
  const all = IN_FLIGHT(['b1', 'shell', 'make all'], ['m1', 'monitor', 'watch the build log'], ['m2', 'monitor', 'watch the deploy log'], ['a1', 'subagent', 'review the ledger'], ['a2', 'subagent', 'count the tests'])
  await $.classic.Stop(all)
  // (busy = off, autoclear = off and Fewer off: the message stays while all this runs)
  for (const cfg of ['savers.on = 2026-12-04\nbusy = off\n', 'savers.on = 2026-12-04\nautoclear = off\n', 'savers.off = 2026-12-05\n']) {
    files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\n'
    expect(await stays(200000, cfg)).toBe(true)
    await $.classic.Stop(all)
  }
  expect(b.commands).toEqual([])
  // (the default: from 80K the next message goes to a fresh chat, told of each task, a monitor's
  // start and time limit with it)
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\n'
  await longChat($, 80000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBe('Fewer: this chat re-reads 80K tokens a reply, so your message goes to a fresh chat; where you were is carried over')
  await moved(1)
  expect(b.told[0]).toEqual([
    CARRIED,
    `${BUSY_HEAD}\n- shell b1: make all\n- monitor m1: watch the build log${TIMED(0, 300000)}\n- monitor m2: watch the deploy log${PERSISTENT(0)}\n- subagent a1: review the ledger\n- subagent a2: count the tests`,
  ])
  // (there the helper started before it hands off: its report brings its job, whole, without what
  // Fewer's hook added after it)
  expect((await $.agent.report(reportOf(HANDOFF_REPORT, 'a1') as any))?.text).toBe(`${HANDOFF_REPORT}\n\n${JOB_HEAD}\n${JOB}\n(end of the original job)`)
  // (one started before it with an ordinary report: as it is)
  expect((await $.agent.report(reportOf('41 tests.', 'a2') as any))?.text).toBe('41 tests.')
  // (one started in the fresh chat that hands off there: as it is, its job being in this chat)
  await $.agent.spawn(spawnOf(JOB))
  expect((await $.agent.report(reportOf(HANDOFF_REPORT, 'a3') as any))?.text).toBe(HANDOFF_REPORT)
})

test('a helper through a fresh chat: a handoff held for its batch keeps the message by default, and with busy = fresh brings its job; a resumed helper keeps its first job; one Claude Code moved to the background runs; a job with <, > and & reaches the new helper as it was', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  work(on)
  let n = 0
  const given: string[] = []
  on('agent.spawn', ($x: unknown, e: any) => {
    given.push(e.prompt)
    return { model: 'claude-opus-5-5', agentId: e.resume?.agentId ?? `a${++n}` }
  })
  on('agent.report', ($x: unknown, e: any) => ({ text: e.text, review: 'none' }))
  on('turn.start', ($x: unknown, e: any) => ({ turnId: e.turnId }))
  const b = busy(on, $, clock)
  const sent = async (cfg: string) => {
    files['/home/u/.fewer/config'] = cfg
    await longChat($, 200000)
    const k = b.commands.length
    if ((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop === undefined) return false
    for (let i = 0; i < 4 && b.commands.length === k; i++) await clock.advance(250)
    await b.clearing()
    return true
  }
  const usual = 'savers.on = 2026-12-04\n'
  const withJob = (job: string) => `${HANDOFF_REPORT}\n\n${JOB_HEAD}\n${job}\n(end of the original job)`
  await start($)
  // (two helpers started together; the first hands off while the second runs: held)
  await $.turn.start({ turnId: 'm1', text: 'review both' } as any)
  await $.agent.spawn(spawnOf('JOB A'))
  await $.agent.spawn(spawnOf('JOB B'))
  expect((await $.agent.report(reportOf(HANDOFF_REPORT, 'a1') as any)).consumed).toContain('Fewer holds this report')
  await $.classic.Stop(IN_FLIGHT(['a2', 'subagent', 'job b']))
  // (by default the message stays: Fewer's record of a1 is found only from this chat)
  expect(await sent(usual)).toBe(false)
  // (busy = fresh: it goes, and a2's report brings a1's handoff with a1's job)
  expect(await sent(usual + 'busy = fresh\n')).toBe(true)
  expect((await $.agent.report(reportOf('B done.', 'a2') as any)).text).toBe(
    'Fewer held the reports of the 2 helpers started together, so they reach you in one message. Each report, as its helper wrote it:\n\n' +
      `[the helper "review the ledger"]\n${withJob('JOB A')}\n\n[the helper "review the ledger"]\nB done.`,
  )
  // (a helper resumed with SendMessage, before the fresh chat and in it: its job stays its first)
  await $.turn.start({ turnId: 'm2', text: 'one more' } as any)
  await $.agent.spawn(spawnOf('JOB C'))
  await $.agent.spawn({ ...spawnOf('Also check the totals.'), resume: { agentId: 'a3' } } as any)
  await $.classic.Stop(IN_FLIGHT(['a3', 'subagent', 'job c']))
  expect(await sent(usual)).toBe(true)
  await $.agent.spawn({ ...spawnOf('And the dates.'), resume: { agentId: 'a3' } } as any)
  expect((await $.agent.report(reportOf(HANDOFF_REPORT, 'a3') as any)).text).toBe(withJob('JOB C'))
  // (a helper started in the foreground that Claude Code moved to the background: running, the
  // fresh chat told of it, and its handoff there brings its job, whose <, > and & reach the new
  // helper as they were, though the main chat gives them as Claude Code's escaping shows them)
  const JOB = 'Fix `Vec<String>` in parse.rs & run "make" 2>&1.'
  await $.turn.start({ turnId: 'm3', text: 'fix it' } as any)
  await $.agent.spawn(spawnOf(JOB, false))
  await $.classic.Stop(IN_FLIGHT(['a4', 'subagent', 'fix it']))
  expect(await sent(usual)).toBe(true)
  expect(b.told.at(-1)).toEqual([CARRIED, `${BUSY_HEAD}\n- subagent a4: fix it`])
  expect((await $.agent.report(reportOf(HANDOFF_REPORT, 'a4') as any)).text).toBe(withJob(JOB))
  for (const shown of ['Fix `Vec&lt;String&gt;` in parse.rs &amp; run "make" 2&gt;&amp;1.', 'Fix `Vec&lt;String&gt;` in parse.rs &amp; run &quot;make&quot; 2&gt;&amp;1.']) {
    await $.agent.spawn(spawnOf(`${shown}\n\nA helper before you did part of this job.`))
    expect(given.at(-1)).toBe(`${JOB}\n\nA helper before you did part of this job.`)
  }
  // (a job with none of them: as the main chat gives it)
  await $.agent.spawn(spawnOf('Count the tests &amp; the files.'))
  expect(given.at(-1)).toBe('Count the tests &amp; the files.')
})

test("by default the message stays while work runs that its fresh chat could not be told of: no list from Claude Code yet, a task started after its list, work started with no task named", async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  work(on)
  const b = busy(on, $, clock)
  await start($)
  const stays = async () => {
    await longChat($, 200000)
    const r = await $.prompt.submit({ text: LONG_ASK, ...TYPED })
    for (let i = 0; i < 4; i++) await clock.advance(250)
    return r.drop === undefined
  }
  // (a command noted, and no list from Claude Code yet)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  expect(await stays()).toBe(true)
  // (Claude Code's list names it, then a monitor is started and the next list did not come: an
  // older Claude Code's Stop)
  await $.classic.Stop(IN_FLIGHT(['b1', 'shell', 'make all']))
  await $.tool.call({ tool: 'Monitor', description: 'm1', timeout_ms: 300000, command: 'tail -f build.log' } as any)
  await $.classic.Stop({ stop_hook_active: false })
  expect(await stays()).toBe(true)
  // (both named, and a command started with no task named, even where the list names a shell)
  await $.tool.call({ tool: 'Bash', command: 'make serve', run_in_background: true } as any)
  await $.classic.Stop(IN_FLIGHT(['b1', 'shell', 'make all'], ['m1', 'monitor', 'tail'], ['bs', 'shell', 'make serve']))
  expect(await stays()).toBe(true)
  expect(b.commands).toEqual([])
})

test("by default a workflow's agents keep no message, also ones started after the last reply's end: Claude Code 2.1.332 raises each in the foreground with its workflow's run, lists the workflow alone and raises no report for them, and the workflow's task carries them into each fresh chat; a monitor asked for as persistent gets a time limit from it, and is told with it", async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  // (the Workflow tool's answer, and a monitor's asked for as persistent: 2.1.332 bounds it, its
  // default time limit given; as plugin_check.py's real session gave them)
  on('classic.Stop', () => ({}))
  on('tool.call', ($x: unknown, e: any) => {
    if (e.tool === 'Workflow') return { result: { status: 'async_launched', taskId: 'wedeljnu2', taskType: 'local_workflow', workflowName: 'wfbusy', runId: 'wf_f7ac60e6-616', summary: 'three agents wait for their gates' } }
    if (e.tool === 'Monitor') return { result: { taskId: e.description, timeoutMs: 300000, persistent: false } }
    return { result: {} }
  })
  on('agent.spawn', ($x: unknown, e: any) => ({ model: 'claude-opus-5-5', agentId: `a-wf-${e.workflow?.agentIndex}` }))
  const b = busy(on, $, clock)
  const moved = async (k: number) => {
    for (let i = 0; i < 4 && b.commands.length < k; i++) await clock.advance(250)
    expect(b.commands.length).toBe(k)
    await b.clearing()
  }
  // (a workflow's agent as Claude Code 2.1.332 raises agent.spawn for it: in the foreground, with
  // its workflow's run and its index, the Workflow call's id; no name, no parent agent)
  const wfAgent = (n: number) => ({
    tool_use_id: 'toolu_01WfBusyWorkflowCall0000001', description: ['one', 'two', 'three'][n - 1], subagentType: 'workflow-subagent', provider: { plugin: 'engine', tier: 'core' },
    parentModel: 'claude-opus-5-5', permissionMode: 'default', background: false, fork: false, workflow: { runId: 'wf_f7ac60e6-616', agentIndex: n }, prompt: `WFBUSY-AGENT-JOB WAIT-FOR=gate-wf-${n}: wait for the gate, then report`,
  })
  // (Claude Code's list at a reply's end while they run: the monitors and the workflow alone,
  // never its agents)
  const monitor = (n: number) => ({ id: `m${n}`, type: 'monitor', status: 'running', description: `watch the deploy log ${n}`, command: `tail -f deploy-${n}.log` })
  const workflow = { id: 'wedeljnu2', type: 'workflow', status: 'running', description: 'three agents wait for their gates', name: 'wfbusy' }
  const listed = { stop_hook_active: false, background_tasks: [monitor(1), monitor(2), workflow], session_crons: [] }
  const monitors = `- monitor m1: watch the deploy log 1${TIMED(0, 300000)}\n- monitor m2: watch the deploy log 2${TIMED(0, 300000)}`
  const told = `${BUSY_HEAD}\n${monitors}\n- workflow wedeljnu2: wfbusy: three agents wait for their gates`
  await start($)
  await $.tool.call({ tool: 'Monitor', description: 'm1', persistent: true, command: 'tail -f deploy-1.log' } as any)
  await $.tool.call({ tool: 'Monitor', description: 'm2', persistent: true, command: 'tail -f deploy-2.log' } as any)
  await $.tool.call({ tool: 'Workflow', script: "export const meta = { name: 'wfbusy', description: 'three agents wait for their gates' }" } as any)
  await $.classic.Stop(listed)
  await longChat($, 90000)
  // (its first agent starts after the reply's end, and runs: the message goes to a fresh chat)
  await $.agent.spawn(wfAgent(1) as any)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toBe('Fewer: this chat re-reads 90K tokens a reply, so your message goes to a fresh chat; where you were is carried over')
  await moved(1)
  expect(b.told[0]).toEqual([CARRIED, told])
  // (in the fresh chat: Claude Code lists the same; a reply read 90K, then the first agent's end
  // starts two at once, after that reply's end: the next message goes to a second fresh chat)
  await $.classic.Stop(listed)
  await longChat($, 20000)
  await $.classic.Stop(listed)
  await longChat($, 90000)
  await $.agent.spawn(wfAgent(2) as any)
  await $.agent.spawn(wfAgent(3) as any)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  await moved(2)
  expect(b.told[1]).toEqual([CARRIED, told])
  expect(b.log()).toEqual(['busy fresh: 90000 tokens a reply before, 20000 after'])
  // (the workflow's end comes there, its agents' reports in its result: the monitors alone are told next)
  await $.prompt.submit({ text: NOTICE('wedeljnu2', 'completed'), ...NOTIFIED } as any)
  await $.classic.Stop({ ...listed, background_tasks: [monitor(1), monitor(2)] })
  await longChat($, 90000)
  expect((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop).toContain('Fewer:')
  await moved(3)
  expect(b.told[2]).toEqual([CARRIED, `${BUSY_HEAD}\n${monitors}`])
})

test('the default while work runs: busy = off, autoclear = off and Fewer off turn it off; busy_at = N sets its point; busy = fresh written alone starts at 150K, and busy = compact makes no fresh chat while work runs, as before', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': '' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  work(on)
  const b = busy(on, $, clock)
  await start($)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.classic.Stop(IN_FLIGHT(['b1', 'shell', 'make all']))
  const moves = async (cfg: string, tokens: number) => {
    files['/home/u/.fewer/config'] = cfg
    await longChat($, tokens)
    const n = b.commands.length
    if ((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop === undefined) return false
    for (let i = 0; i < 4 && b.commands.length === n; i++) await clock.advance(250)
    await b.clearing()
    return true
  }
  const on_ = 'savers.on = 2026-12-04\n'
  const got: [string, number, boolean][] = []
  for (const [cfg, tokens] of [
    [on_, 79999], [on_, 80000], ['autoclear = on\n', 80000],
    [on_ + 'busy = off\n', 400000], [on_ + 'busy = OFF # mine\n', 400000], [on_ + 'autoclear = off\n', 400000], ['savers.off = 2026-12-05\nautoclear = on\n', 400000],
    [on_ + 'busy_at = 100000 # mine\n', 99999], [on_ + 'busy_at = 100000 # mine\n', 100000],
    [on_ + 'busy = fresh\n', 149999], [on_ + 'busy = fresh\n', 150000], [on_ + 'busy = fresh\nbusy_at = 90000\n', 89999], [on_ + 'busy = fresh\nbusy_at = 90000\n', 90000],
    [on_ + 'busy = compact\n', 140000],
  ] as [string, number][]) got.push([cfg, tokens, await moves(cfg, tokens)])
  expect(got.filter(([, , moved]) => moved).map(([cfg, tokens]) => `${cfg.trim()} @${tokens}`)).toEqual([
    'savers.on = 2026-12-04 @80000', 'autoclear = on @80000', 'savers.on = 2026-12-04\nbusy_at = 100000 # mine @100000',
    'savers.on = 2026-12-04\nbusy = fresh @150000', 'savers.on = 2026-12-04\nbusy = fresh\nbusy_at = 90000 @90000',
  ])
  // (each told of the command; the work still runs and stays noted through each)
  expect(b.told.length).toBe(5)
  for (const told of b.told) expect(told).toEqual([CARRIED, `${BUSY_HEAD}\n- shell b1: make all`])
  // (busy = off: once the work has ended, the next message goes to a fresh chat as before)
  await $.prompt.submit({ text: NOTICE('b1', 'completed'), ...NOTIFIED } as any)
  await $.classic.Stop(IN_FLIGHT())
  expect(await moves(on_ + 'busy = off\n', 80000)).toBe(true)
  expect(b.told[5]).toEqual([CARRIED])
})

test('one fresh chat after another, none: a chat Fewer made fresh whose first request already read 80K stays until it has grown 30K past that first request, while work runs too; one that grew past 80K by its own first reply goes on as before, and a compaction that made it smaller ends the guard', async ($, on) => {
  const clock = mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  chat(on)
  work(on)
  const b = busy(on, $, clock)
  on('turn.step', async function* ($x: unknown, e: any) {
    return { turnId: e.turnId, index: e.index, answer: '', toolUses: [], stopReason: 'end_turn', usage: { input_tokens: 0, cache_read_input_tokens: e.size, cache_creation_input_tokens: 0, output_tokens: 1 } }
  })
  // (a reply of the main chat: its requests, each reading its size, then its end)
  const reply = async (...sizes: number[]) => {
    for (const size of sizes) {
      for await (const _ of $.turn.step({ turnId: 't', index: 0, model: 'claude-opus-5-5', messageCount: 5, size } as any)) {
        // (no chunks)
      }
    }
    await $.turn.complete({ turnId: 't', answer: 'ok', durationMs: 5, isAborted: false })
  }
  const moves = async () => {
    const n = b.commands.length
    if ((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop === undefined) return false
    for (let i = 0; i < 4 && b.commands.length === n; i++) await clock.advance(250)
    await b.clearing()
    return true
  }
  await start($)
  await reply(20000, 90000)
  expect(await moves()).toBe(true)
  // (its first request read 120K, carried over and read ahead: the next typed messages stay, and
  // a task's notification is not one, until the chat has grown 30K past that first request)
  await reply(120000, 121000)
  expect(await moves()).toBe(false)
  await $.prompt.submit({ text: NOTICE('zz', 'completed'), ...NOTIFIED } as any)
  expect(await moves()).toBe(false)
  await reply(122000)
  expect(await moves()).toBe(false)
  await reply(149999)
  expect(await moves()).toBe(false)
  await reply(150000)
  expect(await moves()).toBe(true)
  // (a fresh chat whose first request read 30K and whose own first reply grew it to 95K: as before)
  await reply(30000, 95000)
  expect(await moves()).toBe(true)
  // (while work runs, the same rule)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.classic.Stop(IN_FLIGHT(['b1', 'shell', 'make all']))
  await reply(120000, 125000)
  expect(await moves()).toBe(false)
  await reply(126000)
  expect(await moves()).toBe(false)
  await reply(150000)
  expect(await moves()).toBe(true)
  expect(b.told[3]).toEqual([CARRIED, `${BUSY_HEAD}\n- shell b1: make all`])
  // (and the next fresh chat whose first request read 120K: its next message stays again, until a
  // compaction made it smaller than it started (its next reply read 40K): then from 80K as any other)
  await reply(120000)
  expect(await moves()).toBe(false)
  await reply(40000)
  expect(await moves()).toBe(false)
  await reply(85000)
  expect(await moves()).toBe(true)
  expect(b.commands).toEqual(['clear', 'clear', 'clear', 'clear', 'clear'])
})

test('a chat with no background work: the same with no busy line as with busy = off, busy = fresh, busy = compact or busy_at = 50000: fresh chats from 80K, word for word, and the guard against one fresh chat after another (before 1.3 none: every message there went to another fresh chat)', async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': '' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  const { entered, commands } = engine(on)
  // (a reply of the main chat as Claude Code raises it: its requests, each reading its size, then
  // its end; so a fresh chat's first request is seen, and the guard is reached)
  on('turn.step', async function* ($x: unknown, e: any) {
    return { turnId: e.turnId, index: e.index, answer: '', toolUses: [], stopReason: 'end_turn', usage: { input_tokens: 0, cache_read_input_tokens: e.size, cache_creation_input_tokens: 0, output_tokens: 1 } }
  })
  const reply = async (...sizes: number[]) => {
    for (const size of sizes) {
      for await (const _ of $.turn.step({ turnId: 't', index: 0, model: 'claude-opus-5-5', messageCount: 5, size } as any)) {
        // (no chunks)
      }
    }
    await $.turn.complete({ turnId: 't', answer: 'ok', durationMs: 5, isAborted: false })
  }
  await start($)
  const runs: string[] = []
  for (const more of ['', 'busy = off\n', 'busy = fresh\n', 'busy = compact\n', 'busy = fresh\nbusy_at = 50000\n', 'busy_at = 50000\n']) {
    files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\n' + more
    // (each run from a chat Fewer did not make fresh)
    await $.session.end({ reason: 'resume', sessionId: 's0' })
    const was = [entered.length, commands.length]
    const said: unknown[] = []
    // (under 80K; 80K; a fresh chat whose first request read 120K, at 125K, 140K and 150K; one whose
    // first request read 30K, at 200K)
    for (const sizes of [[50000], [79999], [80000], [120000, 125000], [140000], [150000], [30000, 200000]]) {
      await reply(...sizes)
      said.push((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop)
      for (let i = 0; i < 4; i++) await clock.advance(250)
      // (the watcher stops with a fresh chat: until the next reply ends, nothing more is held)
      said.push((await $.prompt.submit({ text: LONG_ASK, ...TYPED })).drop)
    }
    runs.push(JSON.stringify([said, entered.slice(was[0]), commands.slice(was[1])]))
  }
  const asked = { text: LONG_ASK, kind: 'composer' }
  const sent = { text: LONG_ASK, kind: 'plugin', asUser: true }
  const moved = (k: string) => `Fewer: this chat re-reads ${k} tokens a reply, so your message goes to a fresh chat; where you were is carried over`
  // (JSON: a message that stayed, null)
  expect(JSON.parse(runs[0])).toEqual([
    [null, null, null, null, moved('80K'), null, null, null, null, null, moved('150K'), null, moved('200K'), null],
    [asked, asked, asked, asked, sent, asked, asked, asked, asked, asked, sent, asked, sent, asked],
    ['clear', 'clear', 'clear'],
  ])
  for (const run of runs) expect(run).toBe(runs[0])
})

test("a switch turned off after a reply's end counts for the next message: fewer off (as /fewer-off runs it), fewer autoclear off, and busy = off while work runs", async ($, on) => {
  const clock = mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': '' }
  machine(on, files, { HOME: '/home/u' })
  chat(on)
  work(on)
  const b = busy(on, $, clock)
  await start($)
  const on_ = 'savers.on = 2026-12-04\n'
  // (the reply ends with the switches on; then Fewer's config says `now`, and a message is typed)
  const stays = async (now: string) => {
    files['/home/u/.fewer/config'] = on_
    await longChat($, 200000)
    files['/home/u/.fewer/config'] = now
    const r = await $.prompt.submit({ text: LONG_ASK, ...TYPED })
    for (let i = 0; i < 4; i++) await clock.advance(250)
    return r.drop === undefined
  }
  expect(await stays(on_ + 'savers.off = 2026-12-05\n')).toBe(true)
  expect(await stays(on_ + 'autoclear = off\n')).toBe(true)
  await $.tool.call({ tool: 'Bash', command: 'make all # b1', run_in_background: true } as any)
  await $.classic.Stop(IN_FLIGHT(['b1', 'shell', 'make all']))
  expect(await stays(on_ + 'busy = off\n')).toBe(true)
  expect(b.commands).toEqual([])
  // (the config as it was: the same message goes to a fresh chat)
  expect(await stays(on_)).toBe(false)
  expect(b.commands).toEqual(['clear'])
  await b.clearing()
  expect(b.told[0]).toEqual([CARRIED, `${BUSY_HEAD}\n- shell b1: make all`])
})

// Fewer's own slash commands (1.3). Claude Code beneath the plugin: the commands' own run, as
// their files in the commands folder run them (recorded: a model reply follows it there), and
// Fewer's program at `bin`, which answers --version and prints the words it was run with
function slashes(on: any, bin: string | null) {
  const ran: string[][] = []
  const files: string[] = []
  on('command.run', ($: unknown, e: any) => {
    files.push(e.command)
    return { text: `the file of /${e.command} ran` }
  })
  on('process.run', ($: unknown, e: any) => {
    if (e.argv[0] !== bin) return { deny: 'spawn failed: ENOENT' }
    if (e.argv[1] === '--version') return { value: { exitCode: 0, stdout: 'fewer 1.3.0\n', stderr: '' } }
    ran.push(e.argv.slice(1))
    return { value: { exitCode: 0, stdout: `fewer ${e.argv.slice(1).join(' ')}: said\n`, stderr: '' } }
  })
  return { ran, files }
}
const SLASH_WORDS: Record<string, string[]> = {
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

test("Fewer's slash commands are answered by Fewer's program with no model request, each with its fixed words; what is typed after the name runs nothing", async ($, on) => {
  mock.clock(on)
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }, { HOME: '/home/u' })
  const t = slashes(on, '/home/u/.local/bin/fewer')
  await start($)
  for (const [name, words] of Object.entries(SLASH_WORDS)) {
    const answer = await $.command.run({ command: name, args: 'on; rm -rf /tmp/x --all' })
    expect(answer.text).toBe(`fewer ${words.join(' ')}: said`)
    expect(answer.isTextDisplayOnly).toBe(true)
  }
  expect(t.ran).toEqual(Object.values(SLASH_WORDS))
  // (the commands' own files never ran: no reply of Claude's followed)
  expect(t.files).toEqual([])
  // another command of the person's is not the plugin's to answer
  expect((await $.command.run({ command: 'fewer-tokens-mine', args: '' })).text).toBe('the file of /fewer-tokens-mine ran')
  expect((await $.command.run({ command: 'fewer-subagents-claude-md-maybe', args: '' })).text).toBe('the file of /fewer-subagents-claude-md-maybe ran')
  expect(t.ran).toHaveLength(11)
})

test("Fewer's slash commands go on as their files run them where Fewer's program or its store is not found", async ($, on) => {
  mock.clock(on)
  // no program anywhere
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
  machine(on, files, { HOME: '/home/u' })
  const t = slashes(on, null)
  await start($)
  const answer = await $.command.run({ command: 'fewer-tokens', args: '' })
  expect(answer.text).toBe('the file of /fewer-tokens ran')
  expect(answer.isTextDisplayOnly).toBeUndefined()
  expect(t.files).toEqual(['fewer-tokens'])
})

test("Fewer's slash commands with a program but no store where the plugin looks: the files run them", async ($, on) => {
  mock.clock(on)
  machine(on, {}, { HOME: '/home/u' })
  const t = slashes(on, '/home/u/.local/bin/fewer')
  await start($)
  expect((await $.command.run({ command: 'fewer-on', args: '' })).text).toBe('the file of /fewer-on ran')
  expect(t.ran).toEqual([])
  expect(t.files).toEqual(['fewer-on'])
})

// Web answers in short (1.3). Claude Code beneath the plugin, answering a web call as its core
// does ({ result, text }; a call refused by a rule or by the person: an error, or { deny }), and
// Fewer's program, which answers `hook web-short` as Fewer does: the line of the text with the
// question's first word, between marks, and the file the whole is "kept" in (`kept`: what it was
// handed); nothing for a text without that word. `runs`: how often it was asked
function web(on: any, answers: Record<string, any>) {
  const kept: { tool: string; question: string; url: string; text: string }[] = []
  const t = { kept, runs: 0, written: {} as Record<string, string> }
  on('tool.call', ($: unknown, e: any) => answers[e.url ?? e.query])
  on('fs.write', ($: unknown, e: any) => {
    t.written[e.path] = e.text
    return { value: undefined }
  })
  on('process.run', ($: unknown, e: any) => {
    if (e.argv[1] === '--version') return e.argv[0] === 'fewer' ? { value: { exitCode: 0, stdout: 'fewer 1.3.0\n', stderr: '' } } : { deny: 'spawn failed: ENOENT' }
    if (e.argv.slice(1).join(' ') !== 'hook web-short') return { value: { exitCode: 2, stdout: '', stderr: 'usage' } }
    t.runs += 1
    const call = JSON.parse(e.init.stdin)
    const line = call.text.split('\n').find((l: string) => l.includes(call.question.split(' ')[0]))
    if (!line) return { value: { exitCode: 0, stdout: '', stderr: '' } }
    kept.push(call)
    const file = `/home/u/.fewer/addons/page-${kept.length}.txt`
    return { value: { exitCode: 0, stdout: JSON.stringify({ text: `Fewer: what ${call.tool} gave, in short:\n«data m»\n${line}\n«end m»\nall of it: ${file} (read on with: fewer read ${file} --from LINE)` }) + '\n', stderr: '' } }
  })
  return t
}
const WEB_ON = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-04\n' }
const GUIDE = 'https://zebra.example/guide'
const LIMIT = 'The zebra limit is 42 stripes per request.'
const page = (paragraphs: number, answer = LIMIT) =>
  '# The guide\n\n' + Array.from({ length: paragraphs }, (_, i) => `Paragraph ${i} says nothing that matters to anyone at all, here.\n\n`).join('') + `## Limits\n\n${answer}\n`
// WebFetch's answer as Claude Code's core gives it: the tool's record, and the text the model reads
const fetched = (text: string, more = {}) => ({ result: { bytes: text.length, code: 200, codeText: 'OK', result: text, durationMs: 5, url: GUIDE, ...more }, text })
// WebSearch's, its text as Claude Code writes it for the model from the record
const searched = (results: any[], more = {}) => {
  const written = results.map((r) => (typeof r === 'string' ? r : `Links: ${JSON.stringify(r.content)}`)).join('\n\n')
  return { result: { query: 'zebra limit', results, durationSeconds: 1, ...more }, text: `Web search results for query: "zebra limit"\n\n${written}\n\nREMINDER: You MUST include the sources above in your response to the user using markdown hyperlinks.` }
}
const fetchOf = ($: any, url = GUIDE, more = {}) => $.tool.call({ tool: 'WebFetch', url, prompt: 'zebra limit per request?', ...more } as any)

test('web answers in short: a long page an allowed WebFetch read is given as the parts that match its question, the whole kept', async ($, on) => {
  mock.clock(on)
  machine(on, WEB_ON, { HOME: '/home/u' })
  const long = page(400)
  const t = web(on, { [GUIDE]: fetched(long) })
  await start($)
  const r = await fetchOf($)
  const file = '/home/u/.fewer/addons/page-1.txt'
  expect(r.result.result).toBe(`Fewer: what WebFetch gave, in short:\n«data m»\n${LIMIT}\n«end m»\nall of it: ${file} (read on with: fewer read ${file} --from LINE)`)
  // (the record's other fields as they came; less than half of what Claude would have read)
  expect({ ...r.result, result: '' }).toEqual({ bytes: long.length, code: 200, codeText: 'OK', result: '', durationMs: 5, url: GUIDE })
  expect(r.result.result.length * 2).toBeLessThan(long.length)
  // the whole handed to Fewer once, with the call's question and the page's address
  expect(t.kept).toEqual([{ tool: 'WebFetch', question: 'zebra limit per request?', url: GUIDE, text: long }])
  // (its sizes noted for Fewer's checks: nothing of the page)
  expect(t.written['/home/u/.fewer/plugin-log.json']).toContain(`web answers in short: WebFetch, ${long.length} characters given as ${r.result.result.length}`)
  expect(t.written['/home/u/.fewer/plugin-log.json']).not.toContain('zebra')
})

test('web answers in short: a denied fetch, one refused when asked and a failed one are untouched, and nothing is kept', async ($, on) => {
  mock.clock(on)
  machine(on, WEB_ON, { HOME: '/home/u' })
  const long = page(400)
  const answers: Record<string, any> = {
    // (a deny rule for the page's host, and the person's no at Claude Code's question: errors, as Claude Code 2.1.332 answers them; a refusal from a hook beneath)
    'https://denied.example/': { result: 'Error: Permission to use WebFetch has been denied.', text: 'Permission to use WebFetch has been denied.', isError: true },
    'https://asked.example/': { result: 'Error: not now', text: 'not now', isError: true },
    'https://refused.example/': { deny: 'not allowed here' },
    // (the tool's own error, even a long one that holds the question's words)
    'https://broken.example/': { result: `Error: ${long}`, text: long, isError: true },
  }
  const t = web(on, answers)
  await start($)
  for (const [url, answer] of Object.entries(answers)) {
    const r = await fetchOf($, url)
    expect(r.isError ?? false).toBe(answer.isError ?? false)
    expect(r.deny ?? r.text).toBe(answer.deny ?? answer.text)
    expect(JSON.stringify(r)).not.toContain('Fewer:')
  }
  expect(t.runs).toBe(0)
  expect(t.kept).toEqual([])
})

test("web answers in short: untouched are a short answer, one with no part for the question, a short version not half smaller, a form not known, a helper's call, and all with the switch or Fewer off", async ($, on) => {
  mock.clock(on)
  const files: Files = { ...WEB_ON }
  machine(on, files, { HOME: '/home/u' })
  const long = page(400)
  const answers: Record<string, any> = {
    [GUIDE]: fetched(long),
    'https://short.example/': fetched(page(80)),
    'https://other.example/': fetched(page(400, 'Nothing here is about that animal.')),
    // (the line that answers is more than half of the page)
    'https://tight.example/': fetched(page(40, `${LIMIT} `.repeat(90))),
    'https://cited.example/': fetched(long, { citable: true }),
    'https://artifact.example/': fetched(long, { artifactRead: { slug: 'a1' } }),
    'https://noted.example/': fetched(`${long}\n\n[WebFetch note: this page's text is 90000 characters long and the answer above covers only characters 0 to 50000.]`),
  }
  const t = web(on, answers)
  await start($)
  const same = async (url: string, more = {}) => {
    const r = await fetchOf($, url, more)
    return r.result.result === answers[url].result.result && r.text === answers[url].text
  }
  expect(await same('https://short.example/')).toBe(true)
  expect(t.runs).toBe(0)
  expect(await same('https://other.example/')).toBe(true)
  expect([t.runs, t.kept.length]).toEqual([1, 0])
  // (Fewer's own program keeps nothing then; the plugin counts again all the same)
  expect(await same('https://tight.example/')).toBe(true)
  expect(t.runs).toBe(2)
  for (const url of ['https://cited.example/', 'https://artifact.example/', 'https://noted.example/']) expect(await same(url)).toBe(true)
  // a later part of a page, read on with WebFetch's own offset; a helper's call
  expect(await same(GUIDE, { offset: 50000 })).toBe(true)
  expect(JSON.stringify(await fetchOf($, GUIDE, { agentId: 'a1' }))).not.toContain('Fewer: what')
  expect(t.runs).toBe(2)
  // the switch off, Fewer off, Fewer never set up: as it came; on again: in short
  for (const cfg of ['savers.on = 2026-12-04\nweb_short = off  # my own choice\n', 'savers.on = 2026-12-04\nsavers.off = 2026-12-05\n', 'autoclear = on\n']) {
    files['/home/u/.fewer/config'] = cfg
    expect(await same(GUIDE)).toBe(true)
  }
  expect(t.runs).toBe(2)
  files['/home/u/.fewer/config'] = 'savers.on = 2026-12-04\nweb_short = on\n'
  expect(await same(GUIDE)).toBe(false)
  expect(t.runs).toBe(3)
})

test('web answers in short: a long search keeps every link and gives its texts in short; a short one, and hits that could be cited, as they came', async ($, on) => {
  mock.clock(on)
  machine(on, WEB_ON, { HOME: '/home/u' })
  const links = (n: number, more = (i: number) => ({})) => ({ tool_use_id: `srvtoolu_${n}`, content: Array.from({ length: 5 }, (_, i) => ({ title: `Stripes ${n}.${i}`, url: `https://stripes.example/${n}/${i}`, ...more(i) })) })
  const said = page(300)
  const answers: Record<string, any> = {
    'zebra limit': searched([links(1), said, links(2)]),
    'zebra short': searched([links(1), page(20)]),
    // (each hit's page text in the result, as plain text: plainPageText; without it they could be cited)
    'zebra pages': searched([links(1, (i) => ({ snippet: page(60, i === 3 ? LIMIT : 'Nothing here.') }))], { plainPageText: true }),
    'zebra cited': searched([links(1, (i) => ({ snippet: page(60, i === 3 ? LIMIT : 'Nothing here.') }))]),
  }
  const t = web(on, answers)
  await start($)
  const search = (query: string) => $.tool.call({ tool: 'WebSearch', query, mode: 'standard' } as any)
  const short = (n: number) => `Fewer: what WebSearch gave, in short:\n«data m»\n${LIMIT}\n«end m»\nall of it: /home/u/.fewer/addons/page-${n}.txt (read on with: fewer read /home/u/.fewer/addons/page-${n}.txt --from LINE)`
  // every link as it came, then the texts in short: what the search wrote was handed to Fewer
  let r = await search('zebra limit')
  expect(r.result).toEqual({ query: 'zebra limit', results: [links(1), links(2), short(1)], durationSeconds: 1 })
  expect(t.kept).toEqual([{ tool: 'WebSearch', question: 'zebra limit', url: '', text: said }])
  // a short search: as it came
  r = await search('zebra short')
  expect(r.result).toEqual(answers['zebra short'].result)
  expect(t.runs).toBe(1)
  // page texts under their hits' titles and addresses; the links without them
  r = await search('zebra pages')
  expect(r.result).toEqual({ query: 'zebra limit', results: [links(1), short(2)], durationSeconds: 1, plainPageText: true })
  expect(t.kept[1].text.startsWith(`Stripes 1.0 (https://stripes.example/1/0)\n# The guide\n`)).toBe(true)
  expect(t.kept[1].text).toContain(`\n\nStripes 1.3 (https://stripes.example/1/3)\n# The guide\n`)
  r = await search('zebra cited')
  expect(r.result).toEqual(answers['zebra cited'].result)
  expect(t.runs).toBe(2)
})

// The answer to /fewer-install's question (null: dismissed), the Fewer programs on the machine
// (path -> what --version prints) and what the install does; `home` the home folder
function installer(on: any, answer: string | null, files: Files, versions: Record<string, string> = {}, outcome: Outcome = 'ok', home = '/home/u') {
  const runs: Run[] = []
  const asked: string[] = []
  const sep = home.includes('\\') ? '\\' : '/'
  on('tool.call', ($: unknown, e: any) => {
    if (e.tool !== 'AskUserQuestion') return { result: 'ok' }
    asked.push(e.questions[0].question)
    if (answer === null) return { deny: 'dismissed' }
    return { result: { answers: { [e.questions[0].question]: answer } } }
  })
  on('process.run', ($: unknown, e: any) => {
    runs.push({ argv: e.argv, env: e.init?.env })
    if (e.argv[1] === '--version') {
      return e.argv[0] in versions ? { value: { exitCode: 0, stdout: versions[e.argv[0]] + '\n', stderr: '' } } : { deny: 'spawn failed: ENOENT' }
    }
    if (outcome === 'ok' || outcome === 'noclaude') versions[[home, '.local', 'bin', sep === '\\' ? 'fewer.exe' : 'fewer'].join(sep)] = 'fewer 1.2.8'
    if (outcome === 'ok') files[[home, '.fewer', 'config'].join(sep)] = 'sessions = on\nsavers.on = 2026-11-30T21:00:00\n'
    return { value: PRINTED[outcome] }
  })
  return { runs, asked, installs: () => runs.filter((r) => r.argv[1] !== '--version') }
}

test('/fewer-install shows the command, asks, and runs it only after a yes (Mac and Linux)', async ($, on) => {
  mock.clock(on)
  const files: Files = {}
  machine(on, files, { HOME: '/home/u' })
  const t = installer(on, 'Yes, install Fewer', files)
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(t.asked).toHaveLength(1)
  expect(t.asked[0]).toContain(SH_LINE)
  // (what the yes also covers: what it changes in Claude Code, its chats saved, how to undo it)
  expect(t.asked[0]).toContain("in Claude Code's settings (a copy is kept first) it adds Fewer's hooks, makes Fewer's agent the main one")
  expect(t.asked[0]).toContain("allows Fewer's read-only commands (fewer read, table, look, changes, tool, skill)")
  expect(t.asked[0]).toContain("turns Fewer's own MCP server off")
  expect(t.asked[0]).toContain('saves your Claude Code chats on this computer')
  expect(t.asked[0]).toContain('fewer uninstall')
  expect(t.asked[0].endsWith('?')).toBe(true)
  expect(t.installs()).toEqual([{ argv: ['sh', '-c', SH_LINE], env: undefined }])
  expect(answer.isTextDisplayOnly).toBe(true)
  expect(answer.text).toContain('✓ Fewer is on.')
  expect(answer.text).toContain('Fewer is installed. Open a new chat to use it')
})

test('/fewer-install does not say Fewer is installed when the download did not happen (exit 0)', async ($, on) => {
  mock.clock(on)
  const files: Files = {}
  machine(on, files, { HOME: '/home/u' })
  const t = installer(on, 'Yes, install Fewer', files, {}, 'nothing')
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(t.installs()).toHaveLength(1)
  expect(answer.text).toContain('curl: (6) Could not resolve host: github.com')
  expect(answer.text).toContain(`Fewer's install did not finish. To try again, run in a terminal:\n  ${SH_LINE}`)
  expect(answer.text).not.toContain('Fewer is installed')
})

test('/fewer-install with the program put in but Fewer not set up says what to run, not the same line again', async ($, on) => {
  mock.clock(on)
  const files: Files = {}
  machine(on, files, { HOME: '/home/u' })
  const t = installer(on, 'Yes, install Fewer', files, {}, 'noclaude')
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  // (what its setup needs, as Fewer finds it since 1.2.10: the claude on PATH or the one in an
  // editor's Claude Code extension; neither found, Claude Code to install)
  expect(answer.text).toContain(
    "Fewer's program is installed (fewer 1.2.8), but Fewer is not set up in Claude Code yet. Its setup needs Claude Code's `claude` command, and none was found on your PATH or in Claude Code's extension for VS Code, Cursor, Windsurf or VSCodium: install Claude Code first (https://code.claude.com/docs/en/setup). To set it up, open a new terminal and run:\n  fewer install",
  )
  expect(answer.text).not.toContain('which the VS Code extension')
  expect(answer.text).not.toContain('To try again')
  expect(answer.text).not.toContain('Fewer is installed.')
  // and again: not "installed already", no question, nothing run
  const again = await $.command.run({ command: 'fewer-install', args: '' })
  expect(again.text).toBe("Fewer's program is installed (fewer 1.2.8), but Fewer is not set up in Claude Code yet. To set it up, open a new terminal and run:\n  fewer install")
  expect(t.asked).toHaveLength(1)
  expect(t.installs()).toHaveLength(1)
})

test('/fewer-install runs nothing on a no, a dismissed question, or another answer', async ($, on) => {
  mock.clock(on)
  machine(on, {}, { HOME: '/home/u' })
  let answer: string | null = 'No'
  const runs: string[][] = []
  on('tool.call', ($: unknown, e: any) => (answer === null ? { deny: 'dismissed' } : { result: { answers: { [e.questions[0].question]: answer } } }))
  on('process.run', ($: unknown, e: any) => {
    runs.push(e.argv)
    return { deny: 'spawn failed: ENOENT' }
  })
  await start($)
  for (const a of ['No', null, 'maybe later']) {
    answer = a
    const r = await $.command.run({ command: 'fewer-install', args: '' })
    expect(r.text).toBe(`Nothing was installed. To install Fewer yourself, run in a terminal:\n  ${SH_LINE}`)
  }
  // (only looked for the program: fewer --version, never the install)
  expect(runs.every((a) => a[1] === '--version')).toBe(true)
})

test('/fewer-install on Windows runs the PowerShell line, its question answered by FEWER_YES', async ($, on) => {
  mock.clock(on)
  const files: Files = {}
  machine(on, files, { USERPROFILE: 'C:\\Users\\u', SystemRoot: 'D:\\Win', ProgramFiles: 'D:\\Programs' }, 'windows')
  const t = installer(on, 'yes', files, {}, 'ok', 'C:\\Users\\u')
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(t.asked[0]).toContain(PS_LINE)
  // (how its PowerShell is started, said in the question too)
  expect(t.asked[0]).toContain('in Windows PowerShell, started as Fewer\'s own install script starts it (without your profile, scripts allowed for this run only)')
  expect(t.asked[0]).toContain('%USERPROFILE%\\.local\\bin')
  // (Windows PowerShell's own module folders, not the ones a PowerShell 7 passed down)
  const modules = 'D:\\Programs\\WindowsPowerShell\\Modules;D:\\Win\\System32\\WindowsPowerShell\\v1.0\\Modules'
  expect(t.installs()).toEqual([{ argv: ['powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', PS_LINE + '; exit $LASTEXITCODE'], env: { PSModulePath: modules } }])
  // (looked for where the install puts it: %USERPROFILE%\.local\bin\fewer.exe)
  expect(t.runs.some((r) => r.argv[0] === 'C:\\Users\\u\\.local\\bin\\fewer.exe')).toBe(true)
  expect(answer.text).toContain('Fewer is installed. Open a new chat')
})

test('/fewer-install on Windows, with no network: not installed, and the line to run in PowerShell', async ($, on) => {
  mock.clock(on)
  const files: Files = {}
  machine(on, files, { USERPROFILE: 'C:\\Users\\u' }, 'windows')
  installer(on, 'yes', files, {}, 'nothing', 'C:\\Users\\u')
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(answer.text).toContain(`Fewer's install did not finish. To try again, run in PowerShell:\n  ${PS_LINE}`)
  expect(answer.text).not.toContain('Fewer is installed')
})

test('/fewer-install with Fewer there already says so and names fewer update', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'sessions = on\nsavers.on = 2026-11-29T10:00:00\nsavers.off = \n' }
  machine(on, files, { HOME: '/home/u' })
  // (not on PATH: where the one-line install puts it)
  const t = installer(on, 'Yes, install Fewer', files, { '/home/u/.local/bin/fewer': 'fewer 1.2.7' })
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(answer.text).toBe('Fewer is installed already (fewer 1.2.7). To get the newest version, run in a terminal:\n  fewer update')
  expect(t.asked).toHaveLength(0)
  expect(t.installs()).toHaveLength(0)
})

test('/fewer-install with Fewer there and turned off says how to turn it on', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-11-29T10:00:00\r\nsavers.off = 2026-11-30T09:00:00\r\n' }
  machine(on, files, { HOME: '/home/u' })
  const t = installer(on, 'Yes, install Fewer', files, { '/home/u/.local/bin/fewer': 'fewer 1.2.7' })
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(answer.text).toBe('Fewer is installed already (fewer 1.2.7), and turned off. To turn it on, run in a terminal:\n  fewer on\nTo get the newest version: fewer update')
  expect(t.asked).toHaveLength(0)
  expect(t.installs()).toHaveLength(0)
})

test('/fewer-install finds Fewer where its store says it was put', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer': '', '/home/u/.fewer/config': 'sessions = on\ninstall.bin = /opt/tools/bin\nsavers.on = 2026-11-29T10:00:00\n' }
  machine(on, files, { HOME: '/home/u', FEWER_BIN_DIR: '/srv/bin' })
  const t = installer(on, 'Yes, install Fewer', files, { '/opt/tools/bin/fewer': 'fewer 1.2.4' })
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(answer.text).toContain('Fewer is installed already (fewer 1.2.4)')
  expect(t.installs()).toHaveLength(0)
  expect(t.runs.map((r) => r.argv[0])).toEqual(['fewer', '/opt/tools/bin/fewer'])
})

test('/fewer-install finds Fewer in FEWER_BIN_DIR, where the one-line install puts it when that is set', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer/config': 'savers.on = 2026-11-29T10:00:00\n' }
  machine(on, files, { HOME: '/home/u', FEWER_BIN_DIR: '/srv/bin' })
  const t = installer(on, 'Yes, install Fewer', files, { '/srv/bin/fewer': 'fewer 1.2.5' })
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(answer.text).toContain('Fewer is installed already (fewer 1.2.5)')
  expect(t.installs()).toHaveLength(0)
})

test('/fewer-install finds Fewer on PATH too', async ($, on) => {
  mock.clock(on)
  const files: Files = { '/home/u/.fewer/config': 'savers.on = 2026-11-29T10:00:00\n' }
  machine(on, files, { HOME: '/home/u' })
  const t = installer(on, 'Yes, install Fewer', files, { fewer: 'fewer 1.3.0' })
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(answer.text).toContain('Fewer is installed already (fewer 1.3.0)')
  expect(answer.text).toContain('fewer update')
  expect(t.installs()).toHaveLength(0)
})

test('/fewer-install says when the install stopped, with the command to run', async ($, on) => {
  mock.clock(on)
  const files: Files = {}
  machine(on, files, { HOME: '/home/u' })
  const t = installer(on, 'Yes, install Fewer', files, {}, 'stopped')
  await start($)
  const answer = await $.command.run({ command: 'fewer-install', args: '' })
  expect(t.installs()).toHaveLength(1)
  expect(answer.text).toContain('install: could not download')
  expect(answer.text).toContain(`Fewer's install stopped (exit 1). To try again, run in a terminal:\n  ${SH_LINE}`)
  expect(answer.text).not.toContain('Fewer is installed')
})

// ------------------------------------------------------------------ elephant memory for agents

const API = 'https://api.anthropic.com/v1/messages?beta=true'
const MAIN_HEADERS = {
  'anthropic-beta': 'claude-code-20250219,interleaved-thinking-2025-05-14,context-management-2025-06-27,effort-2025-11-24',
  'anthropic-version': '2023-06-01',
  'content-type': 'application/json',
  'x-claude-code-session-id': '[redacted]',
  'x-claude-code-request-class': 'main',
}
// (an agent's: a workflow's agent, as Claude Code 2.1.332 sends it; signed with a claude.ai plan)
const AGENT_HEADERS = { ...MAIN_HEADERS, 'x-claude-code-request-class': 'workflow', 'x-claude-code-agent-id': 'a453fbfc39e467cd6', 'x-claude-code-agent-type': 'workflow-subagent', authorization: '[redacted]' }
const CLEAR_EDIT = 'clear_tool_uses_20250919'

// An agent's model request as Claude Code 2.1.332 makes it: its job, then `rounds` steps of one
// tool call each (its result `chars` characters), Claude Code's own cache marks and its own
// context_management
function agentRequest(rounds: number, chars = 8000) {
  const messages: any[] = [{ role: 'user', content: [{ type: 'text', text: 'Review the files' }] }]
  for (let i = 1; i <= rounds; i++) {
    const id = `toolu_01Old${String(i).padStart(4, '0')}`
    messages.push({ role: 'assistant', content: [{ type: 'text', text: `Reading f${i}` }, { type: 'tool_use', id, name: 'Bash', input: { command: `cat f${i}.txt` } }] })
    messages.push({ role: 'user', content: [{ type: 'tool_result', tool_use_id: id, content: `f${i} `.padEnd(chars, 'x') }] })
  }
  const last = messages[messages.length - 1].content
  last[last.length - 1].cache_control = { type: 'ephemeral' }
  return {
    model: 'claude-opus-5-5',
    messages,
    system: [
      { type: 'text', text: 'x-anthropic-billing-header: cc_version=2.1.332' },
      { type: 'text', text: 'You are Claude Code.', cache_control: { type: 'ephemeral' } },
      { type: 'text', text: 'How to work.', cache_control: { type: 'ephemeral' } },
    ],
    tools: [{ name: 'Bash', description: 'Runs a command', input_schema: { type: 'object', properties: { command: { type: 'string' } } } }],
    metadata: { user_id: 'u' },
    max_tokens: 32000,
    thinking: { type: 'adaptive' },
    context_management: { edits: [{ type: 'clear_thinking_20251015', keep: 'all' }] },
    stream: true,
  }
}

// The network beneath the mod: each request body that reached it, answered with the status
// `status` gives it (an engine request's answer: its body streams on to Claude Code)
function network(status: (body: string) => number = () => 200) {
  const got: string[] = []
  const next = async (e: any) => {
    got.push(e.init.body)
    const s = status(e.init.body)
    return { value: { status: s, ok: s < 300, headers: {}, text: '', isStreaming: true } }
  }
  return { got, next }
}

// What the mod holds when a request comes: the switch on, no guard, the API not having refused the
// edit, one of Claude Code's own requests, a session with no data rule, no batch yet
function held(over: object = {}) {
  const at: any = { on: true, managed: false, refused: false, engine: true, info: { platform: 'macos', isHosted: false }, chats: new Map(), ...over }
  at.refuse = () => (at.refused = true)
  return at
}

async function sendThrough(at: any, net: ReturnType<typeof network>, body: object, headers: Record<string, string> = AGENT_HEADERS) {
  const text = JSON.stringify(body)
  const answer: any = await passOn({ url: API, init: { method: 'POST', headers, body: text } }, net.next, at)
  return { text, answer }
}

// What reached the network less what elephant memory adds (its edit, the mark at `at`: message,
// block): the request as Claude Code made it, byte for byte
function less(sent: string, at: [number, number]) {
  const j = JSON.parse(sent)
  j.context_management.edits = j.context_management.edits.filter((x: any) => x.type !== CLEAR_EDIT)
  delete j.messages[at[0]].content[at[1]].cache_control
  return JSON.stringify(j)
}

const clearsOf = (sent: string) => JSON.parse(sent).context_management.edits.filter((x: any) => x.type === CLEAR_EDIT)

test('elephant memory: on by default with Fewer on; off with agent_memory = off or autoclear = off; never while Fewer is off', async () => {
  expect(switchOn('')).toBe(false)
  expect(switchOn('savers.on = 2026-12-04\n')).toBe(true)
  expect(switchOn('savers.on = 2026-12-04\nagent_memory = off # mine\n')).toBe(false)
  expect(switchOn('savers.on = 2026-12-04\nautoclear = off\n')).toBe(false)
  expect(switchOn('savers.on = 2026-12-04\nautoclear = off\nagent_memory = on\n')).toBe(true)
  expect(switchOn('agent_memory = on # mine\n')).toBe(true)
  expect(switchOn('agent_memory = off\n')).toBe(false)
  expect(switchOn('savers.on = 2026-12-04\nsavers.off = 2026-12-05\nagent_memory = on\n')).toBe(false)
  // (managed settings: any setting, or an answer that is not settings, counts as there)
  expect([managedBy({}), managedBy({ a: 1 }), managedBy(null), managedBy('x')]).toEqual([false, true, true, true])
})

test("elephant memory: an agent past 60K, a batch: its old tool uses' results and inputs cleared by the API, a cache mark, the rest byte for byte", async () => {
  const net = network()
  const at = held()
  // 30 results of 8,000 characters: the oldest 27 hold ~54,000 tokens
  let { text } = await sendThrough(at, net, agentRequest(30))
  let sent = net.got.at(-1)!
  expect(clearsOf(sent)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 29 }, keep: { type: 'tool_uses', value: 3 }, clear_tool_inputs: true }])
  // (Claude Code's own edit first, as the API asks; the mark on the block before the batch's
  // first result: the first tool call)
  expect(JSON.parse(sent).context_management.edits[0]).toEqual({ type: 'clear_thinking_20251015', keep: 'all' })
  expect(JSON.parse(sent).messages[1].content[1].cache_control).toEqual({ type: 'ephemeral' })
  expect(less(sent, [1, 1])).toBe(text)
  // the next request: the same 27 cleared (keep 4 of 31), the mark before the first result kept
  ;({ text } = await sendThrough(at, net, agentRequest(31)))
  sent = net.got.at(-1)!
  expect(clearsOf(sent)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 30 }, keep: { type: 'tool_uses', value: 4 }, clear_tool_inputs: true }])
  expect(less(sent, [55, 1])).toBe(text)
  // one more batch once the old tool uses not cleared hold 20K again: 27 to 37 of 40
  ;({ text } = await sendThrough(at, net, agentRequest(40)))
  sent = net.got.at(-1)!
  expect(clearsOf(sent)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 39 }, keep: { type: 'tool_uses', value: 3 }, clear_tool_inputs: true }])
  expect(less(sent, [55, 1])).toBe(text)
})

test("deep mode: with main_memory = on the main chat past 60K gets the same batch an agent does; off by default, and never with Fewer off", async () => {
  expect(mainMemorySwitchOn('savers.on = yes\nmain_memory = on # deep mode\n')).toBe(true)
  expect(mainMemorySwitchOn('savers.on = yes\n')).toBe(false)
  expect(mainMemorySwitchOn('savers.on = yes\nmain_memory = off\n')).toBe(false)
  expect(mainMemorySwitchOn('savers.on = yes\nsavers.off = 2026-12-01\nmain_memory = on\n')).toBe(false)
  const net = network()
  const { text } = await sendThrough(held({ main: true, mainBeta: true }), net, agentRequest(30), MAIN_HEADERS)
  const sent = net.got.at(-1)!
  expect(clearsOf(sent)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 29 }, keep: { type: 'tool_uses', value: 3 }, clear_tool_inputs: true }])
  expect(less(sent, [1, 1])).toBe(text)
  const off = network()
  const o = await sendThrough(held(), off, agentRequest(30), MAIN_HEADERS)
  expect(off.got).toEqual([o.text])
})

import { anthropicHost, mainMemoryPoint } from '../hooks/fewer.mjs'

// (Claude Code's requests with CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1: no context-management beta)
const NO_BETA = 'claude-code-20250219,interleaved-thinking-2025-05-14,effort-2025-11-24'
const MAIN_NO_BETA = { ...MAIN_HEADERS, 'anthropic-beta': NO_BETA }
const AGENT_NO_BETA = { ...AGENT_HEADERS, 'anthropic-beta': NO_BETA }
const WITH_BETA = `${NO_BETA},context-management-2025-06-27`

// The network beneath the mod: each request as it reached it (its URL, headers and body)
function wire(status: (body: string) => number = () => 200) {
  const got: any[] = []
  const next = async (e: any) => {
    got.push(e)
    const s = status(e.init.body)
    return { value: { status: s, ok: s < 300, headers: {}, text: '', isStreaming: true } }
  }
  return { got, next }
}

async function through(at: any, net: ReturnType<typeof wire>, body: object, headers: Record<string, string>, url = API) {
  const e = { url, init: { method: 'POST', headers, body: JSON.stringify(body) } }
  await passOn(e, net.next, at)
  return e
}

test("deep mode's point: main_memory_at, a whole number from 20000 to 900000; else 40000", () => {
  expect(mainMemoryPoint('')).toBe(40000)
  expect(mainMemoryPoint('savers.on = yes\nmain_memory_at = 30000 # mine\n')).toBe(30000)
  expect(mainMemoryPoint('main_memory_at = 20000\n')).toBe(20000)
  expect(mainMemoryPoint('main_memory_at = 900000\n')).toBe(900000)
  for (const v of ['19999', '900001', '3e4', '-30000', 'off', '30000.5', '']) expect(mainMemoryPoint(`main_memory_at = ${v}\n`)).toBe(40000)
})

test("deep mode's host: Anthropic's own API over https alone; Bedrock, Vertex, a gateway or a proxy: no", () => {
  expect(anthropicHost(API)).toBe(true)
  expect(anthropicHost('https://api.anthropic.com:8443/v1/messages')).toBe(true)
  for (const url of [
    'http://api.anthropic.com/v1/messages',
    'https://bedrock-runtime.us-east-1.amazonaws.com/model/claude/invoke-with-response-stream',
    'https://us-east5-aiplatform.googleapis.com/v1/projects/p/locations/us-east5/publishers/anthropic/models/claude:streamRawPredict',
    'https://gateway.example.com/v1/messages',
    'http://127.0.0.1:8080/v1/messages',
    'https://api.anthropic.com.example.com/v1/messages',
    'https://example.com/api.anthropic.com/v1/messages',
    'not a url',
    '',
  ])
    expect(anthropicHost(url)).toBe(false)
})

test("deep mode: where Claude Code sends no context-management beta, the main chat's request past its point gets the beta and the edit, on Anthropic's own API alone; one line in the plugin's log each time", async () => {
  const net = wire()
  const notes: string[] = []
  const at = held({ main: true, mainBeta: true, notes })
  // (20 results of 8,000 characters: ~41,000 tokens, past the main chat's 40,000, under the helpers' 60,000)
  const e = await through(at, net, agentRequest(20), MAIN_NO_BETA)
  let sent = net.got.at(-1)
  expect(sent.url).toBe(API)
  expect(sent.init.headers).toEqual({ ...MAIN_NO_BETA, 'anthropic-beta': WITH_BETA })
  expect(clearsOf(sent.init.body)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 19 }, keep: { type: 'tool_uses', value: 3 }, clear_tool_inputs: true }])
  expect(less(sent.init.body, [1, 1])).toBe(e.init.body)
  // (Claude Code's own request as it made it)
  expect(e.init.headers).toEqual(MAIN_NO_BETA)
  // the next request: the beta and the edit again
  await through(at, net, agentRequest(21), MAIN_NO_BETA)
  sent = net.got.at(-1)
  expect(sent.init.headers['anthropic-beta']).toBe(WITH_BETA)
  expect(clearsOf(sent.init.body)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 20 }, keep: { type: 'tool_uses', value: 4 }, clear_tool_inputs: true }])
  const lines = notes.filter((n) => n.includes('the main chat: the edit added'))
  expect(lines).toEqual([
    `elephant memory: the main chat: the edit added (~${Math.round(e.init.body.length / 4)} tokens, point 40000, keep 3 of 20, beta added: yes)`,
    expect.stringMatching(/^elephant memory: the main chat: the edit added \(~\d+ tokens, point 40000, keep 4 of 21, beta added: yes\)$/),
  ])
  // (the header named in other letters keeps its name; none at all: one made)
  const upper: Record<string, string> = { 'Anthropic-Beta': NO_BETA, 'content-type': 'application/json' }
  await through(held({ main: true, mainBeta: true }), net, agentRequest(20), upper)
  expect(net.got.at(-1).init.headers).toEqual({ 'Anthropic-Beta': WITH_BETA, 'content-type': 'application/json' })
  await through(held({ main: true, mainBeta: true }), net, agentRequest(20), { 'content-type': 'application/json' })
  expect(net.got.at(-1).init.headers).toEqual({ 'content-type': 'application/json', 'anthropic-beta': 'context-management-2025-06-27' })
  // (the beta there already: the headers as they came)
  const had = await through(held({ main: true, mainBeta: true }), net, agentRequest(20), MAIN_HEADERS)
  expect(net.got.at(-1).init.headers).toBe(had.init.headers)
  expect(clearsOf(net.got.at(-1).init.body)).toHaveLength(1)
})

test("deep mode: main_memory_at moves the main chat's point alone; under it, on another host, off, guarded or refused, the request goes as it came", async () => {
  const net = wire()
  // (under the point: main_memory_at = 50000)
  let e = await through(held({ main: true, mainBeta: true, mainAt: 50000 }), net, agentRequest(20), MAIN_NO_BETA)
  expect(net.got.at(-1)).toBe(e)
  // (a lower point: a batch from 30,000)
  e = await through(held({ main: true, mainBeta: true, mainAt: 30000 }), net, agentRequest(16), MAIN_NO_BETA)
  expect(net.got.at(-1).init.headers['anthropic-beta']).toBe(WITH_BETA)
  expect(clearsOf(net.got.at(-1).init.body)).toHaveLength(1)
  // (Bedrock's and Vertex's own URLs, a gateway, a proxy on this machine, http)
  for (const url of ['https://gateway.example.com/v1/messages', 'http://127.0.0.1:8080/v1/messages', 'http://api.anthropic.com/v1/messages', 'https://bedrock-runtime.us-east-1.amazonaws.com/v1/messages']) {
    e = await through(held({ main: true, mainBeta: true }), net, agentRequest(30), MAIN_NO_BETA, url)
    expect(net.got.at(-1)).toBe(e)
  }
  // (deep mode off; Fewer off, the guard, refused before, not Claude Code's own, a data rule)
  for (const over of [{}, { on: false, main: true }, { managed: true, main: true }, { refused: true, main: true }, { engine: false, main: true }, { info: { dataRules: ['hipaa'] }, main: true }]) {
    e = await through(held({ mainBeta: true, ...over }), net, agentRequest(30), MAIN_NO_BETA)
    expect(net.got.at(-1)).toBe(e)
  }
})

test("deep mode: a helper's and a workflow agent's requests stay as before, byte for byte, whatever the main chat's point", async () => {
  const net = wire()
  // (no beta: nothing added, as before)
  let e = await through(held({ main: true, mainBeta: true, mainAt: 20000 }), net, agentRequest(30), AGENT_NO_BETA)
  expect(net.got.at(-1)).toBe(e)
  // (with the beta, under the helpers' 60,000: as it came)
  e = await through(held({ main: true, mainBeta: true, mainAt: 20000 }), net, agentRequest(20), AGENT_HEADERS)
  expect(net.got.at(-1)).toBe(e)
  // (past 60,000: the same request whether deep mode is on or off, its headers Claude Code's own)
  const before = wire()
  await through(held(), before, agentRequest(30), AGENT_HEADERS)
  e = await through(held({ main: true, mainBeta: true, mainAt: 20000 }), net, agentRequest(30), AGENT_HEADERS)
  expect(net.got.at(-1).init.body).toBe(before.got[0].init.body)
  expect(net.got.at(-1).init.headers).toBe(e.init.headers)
  expect(net.got.at(-1).url).toBe(e.url)
})

test('deep mode: a request the API refuses with the beta and the edit goes again as Claude Code made it, and none is added after', async () => {
  const net = wire((body) => (body.includes(CLEAR_EDIT) ? 400 : 200))
  const notes: string[] = []
  const at = held({ main: true, mainBeta: true, notes })
  let e = await through(at, net, agentRequest(20), MAIN_NO_BETA)
  expect(net.got).toHaveLength(2)
  expect(net.got[0].init.headers['anthropic-beta']).toBe(WITH_BETA)
  expect(net.got[1]).toBe(e)
  expect(at.refused).toBe(true)
  expect(notes.some((n) => n.includes('the API refused the edit (400)'))).toBe(true)
  e = await through(at, net, agentRequest(21), MAIN_NO_BETA)
  expect(net.got.at(-1)).toBe(e)
})

import { mainMemoryBetaOn } from '../hooks/fewer.mjs'

test("deep mode's yes to the beta: main_memory_beta = on alone; no line or any other value: off; it never turns deep mode on", () => {
  expect(mainMemoryBetaOn('savers.on = yes\nmain_memory = on\nmain_memory_beta = on # mine\n')).toBe(true)
  for (const cfg of ['', 'savers.on = yes\nmain_memory = on\n', 'main_memory_beta = off\n', 'main_memory_beta = yes\n', 'main_memory_beta = 1\n', 'main_memory_beta =\n', 'main_memory_beta_x = on\n'])
    expect(mainMemoryBetaOn(cfg)).toBe(false)
  expect(mainMemorySwitchOn('savers.on = yes\nmain_memory_beta = on\n')).toBe(false)
  expect(mainMemorySwitchOn('savers.on = yes\nmain_memory = on\nmain_memory_beta = off\n')).toBe(true)
})

const BETA_NOTE =
  "elephant memory: the main chat: nothing added: Claude Code sends no context-management beta here (experimental betas off, or a model without it); main_memory_beta = on in Fewer's config has the plugin add it on Anthropic's own API"

test("deep mode without main_memory_beta = on: where Claude Code sends no context-management beta, the main chat's request goes as it came, byte for byte, and the plugin's log says once what to type", async () => {
  for (const over of [{}, { mainBeta: false }, { thinking: 1 }]) {
    const net = wire()
    const notes: string[] = []
    const at = held({ main: true, notes, seen: new Set(), ...over })
    // (past the point, on Anthropic's own API and elsewhere: the very request Claude Code made)
    for (const [body, url] of [[agentRequest(20), API], [bareRequest(21), API], [agentRequest(30), API], [agentRequest(30), 'https://gateway.example.com/v1/messages']] as const) {
      const e = await through(at, net, body, MAIN_NO_BETA, url)
      expect(net.got.at(-1)).toBe(e)
    }
    expect(net.got).toHaveLength(4)
    expect(notes.filter((n) => n.includes('the main chat: nothing added') || n.includes('the edit added'))).toEqual([BETA_NOTE])
  }
  // (where Claude Code sends the beta itself: the same request with the line and without it)
  const own = wire()
  const ownNotes: string[] = []
  const e = await through(held({ main: true, notes: ownNotes }), own, agentRequest(20), MAIN_HEADERS)
  const yes = wire()
  await through(held({ main: true, mainBeta: true }), yes, agentRequest(20), MAIN_HEADERS)
  expect(own.got[0].init.body).toBe(yes.got[0].init.body)
  expect(clearsOf(own.got[0].init.body)).toHaveLength(1)
  expect(own.got[0].init.headers).toBe(e.init.headers)
  expect(ownNotes.filter((n) => n.includes('the edit added'))[0]).toMatch(/beta added: no\)$/)
  // (a helper's and a workflow agent's requests: the line changes nothing, byte for byte)
  for (const headers of [AGENT_HEADERS, AGENT_NO_BETA]) {
    const was = wire()
    await through(held({ main: true }), was, agentRequest(30), headers)
    const now = wire()
    await through(held({ main: true, mainBeta: true }), now, agentRequest(30), headers)
    expect(now.got[0].init.body).toBe(was.got[0].init.body)
    expect(now.got[0].init.headers).toBe(was.got[0].init.headers)
  }
})

// (fetch's Headers where the runtime has one; else a class of the same kind: its names in a field
// of its own, none of them an own property)
const HeadersOf: any =
  (globalThis as any).Headers ??
  class Headers {
    #map: Map<string, string>
    constructor(h: Record<string, string>) {
      this.#map = new Map(Object.entries(h).map(([k, v]) => [k.toLowerCase(), v]))
    }
    get(k: string) {
      return this.#map.get(k.toLowerCase()) ?? null
    }
  }

test("elephant memory: headers that are not a plain object (a Headers, an array of pairs, a Map, null) are not read: the request goes as it came, a main chat's or an agent's", async () => {
  for (const headers of [MAIN_NO_BETA, MAIN_HEADERS, AGENT_HEADERS, AGENT_NO_BETA])
    for (const odd of [new HeadersOf(headers), Object.entries(headers), new Map(Object.entries(headers)), null])
      for (const at of [held({ main: true, mainBeta: true, thinking: 1 }), held()]) {
        const net = wire()
        const e = await through(at, net, agentRequest(30), odd as any)
        expect(net.got).toHaveLength(1)
        expect(net.got[0]).toBe(e)
      }
  // (a plain object of no prototype: read as one)
  const net = wire()
  await through(held({ main: true, mainBeta: true }), net, agentRequest(20), Object.assign(Object.create(null), MAIN_NO_BETA))
  expect({ ...net.got.at(-1).init.headers }).toEqual({ ...MAIN_NO_BETA, 'anthropic-beta': WITH_BETA })
})

// (review finding: the note's host checked first. Elsewhere than Anthropic's own API the one note
// says so, with main_memory_beta = on or without it: that line adds nothing there)
test("deep mode on Bedrock, Vertex, a gateway or a proxy set as ANTHROPIC_BASE_URL: the main chat's request goes as it came, and the one note says it is not Anthropic's own API, not what to type", async () => {
  const NOT_HERE = "elephant memory: the main chat: nothing added: no context-management beta in its requests, and not Anthropic's own API (api.anthropic.com)"
  for (const over of [{}, { mainBeta: false }, { mainBeta: true }, { thinking: 1 }]) {
    const net = wire()
    const notes: string[] = []
    const at = held({ main: true, notes, seen: new Set(), ...over })
    for (const [body, url] of [[agentRequest(30), 'https://gateway.example.com/v1/messages'], [agentRequest(30), 'http://api.anthropic.com/v1/messages'], [agentRequest(31), API]] as const) {
      const e = await through(at, net, body, MAIN_NO_BETA, url)
      if (url !== API || (over as any).mainBeta !== true) expect(net.got.at(-1)).toBe(e)
    }
    expect(notes.filter((n) => n.includes('the main chat: nothing added'))).toEqual([NOT_HERE])
  }
})

// (review finding: odd headers no longer stop elephant memory without a word. The plugin's log
// says so once a session; every such request still goes as it came)
test("elephant memory: headers that are not a plain object: the plugin's log says so once a session, the requests as they came", async () => {
  for (const odd of [new HeadersOf(AGENT_HEADERS), Object.entries(AGENT_HEADERS), new Map(Object.entries(MAIN_NO_BETA)), null]) {
    const net = wire()
    const notes: string[] = []
    const at = held({ main: true, mainBeta: true, notes, seen: new Set() })
    for (const n of [20, 30]) {
      const e = await through(at, net, agentRequest(n), odd as any)
      expect(net.got.at(-1)).toBe(e)
    }
    expect(notes).toHaveLength(1)
    expect(notes[0]).toMatch(/^elephant memory: nothing added: a request's headers came as (a|an|null).*, not a plain object: none read, each such request as it came$/)
  }
  // (a request that is not a messages request: no note, as before)
  const notes: string[] = []
  const e: any = { url: 'https://api.anthropic.com/v1/models', init: { method: 'GET', headers: new HeadersOf(AGENT_HEADERS) } }
  await passOn(e, wire().next, held({ notes, seen: new Set() }))
  expect(notes).toEqual([])
})

test('elephant memory: a request with no headers at all (undefined) is read, as before, as the main chat with none: with main_memory_beta = on the edit goes with the beta header alone (it had no other); without the line, as it came', async () => {
  const net = wire()
  const send = async (at: any) => {
    const e: any = { url: API, init: { method: 'POST', body: JSON.stringify(agentRequest(20)) } }
    await passOn(e, net.next, at)
    return e
  }
  await send(held({ main: true, mainBeta: true }))
  expect(net.got.at(-1).init.headers).toEqual({ 'anthropic-beta': 'context-management-2025-06-27' })
  expect(clearsOf(net.got.at(-1).init.body)).toHaveLength(1)
  for (const at of [held({ main: true }), held()]) {
    const e = await send(at)
    expect(net.got.at(-1)).toBe(e)
  }
})

import { mainThinkingTurns } from '../hooks/fewer.mjs'

const THINK_EDIT = 'clear_thinking_20251015'
const CLEAR_20 = { type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 19 }, keep: { type: 'tool_uses', value: 3 }, clear_tool_inputs: true }
// (the main chat's request as Claude Code makes it with no context-management beta: no edits of
// its own, thinking asked for)
function bareRequest(rounds: number) {
  const { context_management, ...body } = agentRequest(rounds)
  return body
}
const editsOf = (sent: string) => JSON.parse(sent).context_management.edits
const typesOf = (sent: string) => editsOf(sent).map((x: any) => x.type)

test("deep mode's old thinking: main_thinking, a whole number from 1; no line: 0 (off); anything else: -1 (off)", () => {
  expect(mainThinkingTurns('')).toBe(0)
  expect(mainThinkingTurns('savers.on = yes\nmain_memory = on\n')).toBe(0)
  expect(mainThinkingTurns('main_thinking = 1 # mine\n')).toBe(1)
  expect(mainThinkingTurns('savers.on = yes\nmain_thinking = 3\n')).toBe(3)
  for (const v of ['0', '-1', '1.5', '1e2', 'off', 'on', 'two', '99999999999999999999']) expect(mainThinkingTurns(`main_thinking = ${v}\n`)).toBe(-1)
})

test("deep mode's old thinking: with main_thinking = N the main chat's request that carries the clearing edit gets the thinking edit first, keep N; the rest byte for byte; a line each time, and one when the API took it", async () => {
  const net = wire()
  const notes: string[] = []
  const at = held({ main: true, mainBeta: true, thinking: 2, notes, seen: new Set() })
  const e = await through(at, net, bareRequest(20), MAIN_NO_BETA)
  const sent = net.got.at(-1)
  expect(sent.init.headers['anthropic-beta']).toBe(WITH_BETA)
  expect(editsOf(sent.init.body)).toEqual([{ type: THINK_EDIT, keep: { type: 'thinking_turns', value: 2 } }, CLEAR_20])
  // (less the edits and the cache mark: Claude Code's own request)
  const j = JSON.parse(sent.init.body)
  delete j.context_management
  delete j.messages[1].content[1].cache_control
  expect(JSON.stringify(j)).toBe(e.init.body)
  expect(notes.filter((n) => n.includes('the main chat: the edit added'))).toEqual([
    `elephant memory: the main chat: the edit added (~${Math.round(e.init.body.length / 4)} tokens, point 40000, keep 3 of 20, beta added: yes, thinking turns kept: 2)`,
  ])
  expect(notes.filter((n) => n.includes('old-thinking'))).toEqual(['elephant memory: the main chat: the API took the old-thinking edit (status 200)'])
  // the next request: first again; "took" said once a session
  await through(at, net, bareRequest(21), MAIN_NO_BETA)
  expect(typesOf(net.got.at(-1).init.body)).toEqual([THINK_EDIT, CLEAR_EDIT])
  expect(notes.filter((n) => n.includes('old-thinking'))).toHaveLength(1)
  // (under the point, before any batch: as it came)
  const under = await through(held({ main: true, mainBeta: true, thinking: 1 }), net, bareRequest(10), MAIN_NO_BETA)
  expect(net.got.at(-1)).toBe(under)
  // (Claude Code's own thinking edit, keep 'all', with its own beta: its keep set, no second one)
  const own = await through(held({ main: true, mainBeta: true, thinking: 1 }), net, agentRequest(20), MAIN_HEADERS)
  expect(net.got.at(-1).init.headers).toBe(own.init.headers)
  expect(editsOf(net.got.at(-1).init.body)).toEqual([{ type: THINK_EDIT, keep: { type: 'thinking_turns', value: 1 } }, CLEAR_20])
  // (a request that does not ask for thinking: the clearing edit alone, and why, said once)
  const { thinking: _off, ...plain } = bareRequest(20)
  const told: string[] = []
  await through(held({ main: true, mainBeta: true, thinking: 1, notes: told, seen: new Set() }), net, plain, MAIN_NO_BETA)
  expect(typesOf(net.got.at(-1).init.body)).toEqual([CLEAR_EDIT])
  expect(told).toContain('elephant memory: the main chat: old thinking kept: its requests do not ask for thinking (thinking: none)')
  expect(told.filter((n) => n.includes('the edit added'))[0]).toMatch(/beta added: yes\)$/)
  // (a helper's and a workflow agent's requests: as without it, byte for byte)
  const before = wire()
  await through(held(), before, agentRequest(30), AGENT_HEADERS)
  await through(held({ main: true, mainBeta: true, thinking: 1 }), net, agentRequest(30), AGENT_HEADERS)
  expect(net.got.at(-1).init.body).toBe(before.got[0].init.body)
})

test("deep mode's old thinking: without main_thinking (no line, or a value that is not a whole number from 1), or refused before, every request is byte for byte as without it", async () => {
  for (const body of [bareRequest(20), bareRequest(30), agentRequest(20), bareRequest(10)])
    for (const headers of [MAIN_NO_BETA, MAIN_HEADERS, AGENT_HEADERS]) {
      const was = wire()
      await through(held({ main: true, mainBeta: true }), was, body, headers)
      for (const over of [{ thinking: 0 }, { thinking: -1 }, { thinking: 2, thinkingRefused: true }]) {
        const now = wire()
        await through(held({ main: true, mainBeta: true, ...over }), now, body, headers)
        expect(now.got[0].init.body).toBe(was.got[0].init.body)
        expect(now.got[0].init.headers).toEqual(was.got[0].init.headers)
        expect(now.got[0].url).toBe(was.got[0].url)
      }
    }
})

test("deep mode's old thinking: refused by the API (400), the request goes again as Claude Code made it, and from then on the clearing edit goes alone", async () => {
  const net = wire((body) => (body.includes(THINK_EDIT) ? 400 : 200))
  const notes: string[] = []
  const at = held({ main: true, mainBeta: true, thinking: 1, notes, seen: new Set() })
  at.refuseThinking = () => (at.thinkingRefused = true)
  let e = await through(at, net, bareRequest(20), MAIN_NO_BETA)
  expect(net.got).toHaveLength(2)
  expect(typesOf(net.got[0].init.body)).toEqual([THINK_EDIT, CLEAR_EDIT])
  expect(net.got[1]).toBe(e)
  expect([at.thinkingRefused, at.refused]).toEqual([true, false])
  expect(notes.filter((n) => n.includes('refused'))).toEqual([expect.stringMatching(/^elephant memory: the API refused the old-thinking edit \(400\), the main chat's thinking kept from now on this session: /)])
  e = await through(at, net, bareRequest(21), MAIN_NO_BETA)
  expect(net.got).toHaveLength(3)
  expect(typesOf(net.got.at(-1).init.body)).toEqual([CLEAR_EDIT])
  expect(notes.some((n) => n.includes('took the old-thinking edit'))).toBe(false)
})

test("deep mode's old thinking: a main_thinking that is not a whole number from 1: nothing added, and one plain note in the plugin's log", async ($, on) => {
  mock.clock(on)
  let log = '[]'
  on('fs.write', ($x: unknown, e: { path: string; text: string }) => {
    if (e.path === '/home/u/.fewer/plugin-log.json') log = e.text
    return { value: undefined }
  })
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-09\nmain_memory = on\nmain_thinking = two\n' }, { HOME: '/home/u' })
  await start($)
  const said = () => JSON.parse(log).map((n: { what: string }) => n.what).filter((w: string) => w.includes('main_thinking'))
  expect(said()).toEqual(["elephant memory: main_thinking in Fewer's config is not a whole number from 1, so the main chat's old thinking is not cleared"])
})

test('elephant memory: a rewind, or a side request that ends at the last tool use cleared, never clears the newest 3 tool uses', async () => {
  const net = wire()
  const at = held({ main: true, mainBeta: true })
  await through(at, net, agentRequest(30), MAIN_NO_BETA)
  expect(clearsOf(net.got.at(-1).init.body)[0].keep.value).toBe(3)
  // (the main chat sent again at 29, 28 and 27 tool uses: a batch of its own, the newest 3 kept)
  for (const n of [29, 28, 27]) {
    await through(at, net, agentRequest(n), MAIN_NO_BETA)
    expect(clearsOf(net.got.at(-1).init.body).map((x: any) => x.keep.value)).toEqual([3])
  }
  // (a helper's side request that ends one tool use after its batch: as it came)
  const helper = held()
  await through(helper, net, agentRequest(30), AGENT_HEADERS)
  expect(clearsOf(net.got.at(-1).init.body)[0].keep.value).toBe(3)
  const side: any = agentRequest(28)
  delete side.messages.at(-1).content.at(-1).cache_control
  const e = await through(helper, net, side, AGENT_HEADERS)
  expect(net.got.at(-1)).toBe(e)
})

test("deep mode: the API refusing the main chat's edit stops it in the main chat alone; the agents' memory goes on", async () => {
  // (the main chat's request with the edit refused; an agent's, with Claude Code's own thinking edit in it, taken)
  const net = wire((body) => (body.includes(CLEAR_EDIT) && !body.includes('"keep":"all"') ? 400 : 200))
  const notes: string[] = []
  const at = held({ main: true, mainBeta: true, notes })
  at.refuseMain = () => (at.mainRefused = true)
  let e = await through(at, net, bareRequest(20), MAIN_NO_BETA)
  expect(net.got).toHaveLength(2)
  expect(net.got[1]).toBe(e)
  expect([at.mainRefused, at.refused]).toEqual([true, false])
  expect(notes.filter((n) => n.includes('refused'))).toEqual([expect.stringMatching(/^elephant memory: the API refused the edit \(400\) in the main chat, none added to it again this session \(the agents' as before\): /)])
  e = await through(at, net, bareRequest(21), MAIN_NO_BETA)
  expect(net.got.at(-1)).toBe(e)
  await through(at, net, agentRequest(30), AGENT_HEADERS)
  expect(clearsOf(net.got.at(-1).init.body)).toHaveLength(1)
})

// (the main chat's request with thinking in each of Claude's messages, as with adaptive thinking)
function thoughtRequest(rounds: number) {
  const body: any = bareRequest(rounds)
  for (const m of body.messages) if (m.role === 'assistant') m.content.unshift({ type: 'thinking', thinking: 'why', signature: 'sig' })
  return body
}

test("deep mode's old thinking: what is left out moves only with a batch (keep: the thinking turns after the batch line, N at least), so the cache holds between batches", async () => {
  const net = wire()
  const at = held({ main: true, mainBeta: true, thinking: 1 })
  for (const [n, keep] of [[20, 3], [21, 4], [22, 5]]) {
    await through(at, net, thoughtRequest(n), MAIN_NO_BETA)
    const edits = editsOf(net.got.at(-1).init.body)
    expect(edits[0]).toEqual({ type: THINK_EDIT, keep: { type: 'thinking_turns', value: keep } })
    expect(edits[1].keep.value).toBe(keep)
  }
  // (fewer thinking turns after the line than N: N)
  await through(held({ main: true, mainBeta: true, thinking: 9 }), net, thoughtRequest(20), MAIN_NO_BETA)
  expect(editsOf(net.got.at(-1).init.body)[0].keep.value).toBe(9)
})

test("deep mode's old thinking: main_thinking with deep mode off: every request goes as it came", async () => {
  const net = wire()
  for (const over of [{ thinking: 1 }, { thinking: 2, main: false }])
    for (const body of [bareRequest(20), bareRequest(30), thoughtRequest(30), agentRequest(30)]) {
      const e = await through(held(over), net, body, MAIN_NO_BETA)
      expect(net.got.at(-1)).toBe(e)
    }
})

import { keepNote } from '../hooks/fewer.mjs'

test("the plugin's log: deep mode's line on each request never pushes out a note said once; past 80 the oldest such line goes first", () => {
  const list: any[] = []
  keepNote(list, { what: "elephant memory: the API refused the old-thinking edit (400), the main chat's thinking kept from now on this session: x" })
  for (let i = 1; i <= 100; i++) keepNote(list, { what: `elephant memory: the main chat: the edit added (~${i} tokens, point 40000, keep 3 of 20, beta added: yes)` })
  expect(list).toHaveLength(80)
  expect(list[0].what).toMatch(/refused the old-thinking edit/)
  expect(list[1].what).toContain('(~22 tokens')
  expect(list.at(-1).what).toContain('(~100 tokens')
  // (other notes alone: the oldest goes, as before)
  const other: any[] = []
  for (let i = 1; i <= 81; i++) keepNote(other, { what: `note ${i}` })
  expect(other.map((n) => n.what)).toEqual(Array.from({ length: 80 }, (_, i) => `note ${i + 2}`))
})

test("deep mode's point: a main_memory_at that is not a whole number from 20000 to 900000: 40000, and one plain note in the plugin's log", async ($, on) => {
  mock.clock(on)
  let log = '[]'
  on('fs.write', ($x: unknown, e: { path: string; text: string }) => {
    if (e.path === '/home/u/.fewer/plugin-log.json') log = e.text
    return { value: undefined }
  })
  machine(on, { '/home/u/.fewer': '', '/home/u/.fewer/config': 'savers.on = 2026-12-09\nmain_memory = on\nmain_memory_at = 10000\n' }, { HOME: '/home/u' })
  await start($)
  const said = JSON.parse(log).map((n: { what: string }) => n.what).filter((w: string) => w.includes('main_memory_at'))
  expect(said).toEqual(["elephant memory: main_memory_at in Fewer's config is not a whole number from 20000 to 900000, so the main chat's point stays 40000"])
})

test("elephant memory: the main chat's requests, an agent under 60K or with under 20K of old tool uses, and anything off or guarded go as they came", async () => {
  const net = network()
  // (the main chat: fresh chats and the history librarian keep it small)
  let r = await sendThrough(held(), net, agentRequest(30), MAIN_HEADERS)
  expect(net.got.at(-1)).toBe(r.text)
  // (an agent under 60K: 10 results)
  r = await sendThrough(held(), net, agentRequest(10))
  expect(net.got.at(-1)).toBe(r.text)
  // (past 60K, but the old ones small: 300 results of 200 characters... hold 15K)
  r = await sendThrough(held(), net, agentRequest(300, 200))
  expect(net.got.at(-1)).toBe(r.text)
  // (off, guarded, refused before, not Claude Code's own, a data rule)
  for (const over of [{ on: false }, { managed: true }, { refused: true }, { engine: false }, { info: { dataRules: ['hipaa'] } }, { info: null }]) {
    r = await sendThrough(held(over), net, agentRequest(30))
    expect(net.got.at(-1)).toBe(r.text)
  }
})

test('elephant memory: a body Claude Code wrote with \\u escapes (as real requests have) still gets the batch', async () => {
  const net = network()
  const body: any = agentRequest(30)
  body.system[2].text = 'How to work — with care é'
  // (Claude Code's tool schemas hold the largest exact whole number: kept as it is)
  body.tools[0].input_schema.properties.offset = { type: 'integer', minimum: 0, maximum: 9007199254740991 }
  // (Claude Code's own text: every character past ASCII written as a \u escape)
  const text = JSON.stringify(body).replace(/[\u007f-￿]/g, (c) => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0'))
  expect(text).toContain('\\u2014')
  await passOn({ url: API, init: { method: 'POST', headers: AGENT_HEADERS, body: text } }, net.next, held())
  const sent = net.got.at(-1)!
  expect(clearsOf(sent)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 29 }, keep: { type: 'tool_uses', value: 3 }, clear_tool_inputs: true }])
  expect(JSON.parse(sent).system[2].text).toBe('How to work — with care é')
  // (a number past what a double holds exactly: as it came)
  const big = text.replace('"max_tokens":32000', '"max_tokens":12345678901234567890')
  await passOn({ url: API, init: { method: 'POST', headers: AGENT_HEADERS, body: big } }, net.next, held())
  expect(net.got.at(-1)).toBe(big)
})

test('elephant memory: a request already holding 4 cache marks (as real ones on GitHub) still gets the batch, with no mark added', async () => {
  const net = network()
  const body: any = agentRequest(30)
  body.tools[0].cache_control = { type: 'ephemeral' }
  const text = JSON.stringify(body)
  expect((text.match(/"cache_control"/g) ?? []).length).toBe(4)
  await passOn({ url: API, init: { method: 'POST', headers: AGENT_HEADERS, body: text } }, net.next, held())
  const sent = net.got.at(-1)!
  expect(clearsOf(sent)).toEqual([{ type: CLEAR_EDIT, trigger: { type: 'tool_uses', value: 29 }, keep: { type: 'tool_uses', value: 3 }, clear_tool_inputs: true }])
  expect((sent.match(/"cache_control"/g) ?? []).length).toBe(4)
})

test('elephant memory: a request the API refuses with the edit goes again as it came, and none is added after', async () => {
  const net = network((body) => (body.includes(CLEAR_EDIT) ? 400 : 200))
  const at = held()
  const { text, answer } = await sendThrough(at, net, agentRequest(30))
  expect(net.got.length).toBe(2)
  expect(net.got[1]).toBe(text)
  expect(answer.value.status).toBe(200)
  expect(at.refused).toBe(true)
  const again = await sendThrough(at, net, agentRequest(31))
  expect(net.got.at(-1)).toBe(again.text)
})

test("elephant memory: in a chat the API keeps (the newest piece only, as on the real API from a chat's 2nd request), every request goes as it came: the API refused its own clearing rule there", async () => {
  // (one message, the newest tool result, no tools)
  const piece = () => {
    const body: any = agentRequest(0)
    body.messages = [{ role: 'user', content: [{ type: 'tool_result', tool_use_id: 'toolu_01Old0001', content: 'f1 '.padEnd(8000, 'x'), cache_control: { type: 'ephemeral' } }] }]
    delete body.tools
    return body
  }
  for (const headers of [{ ...AGENT_HEADERS, 'anthropic-routing-hint': '[redacted]', 'anthropic-dispatch-id': '[redacted]' }, AGENT_HEADERS]) {
    const net = network()
    const { text } = await sendThrough(held(), net, piece(), headers)
    expect(net.got).toEqual([text])
  }
  const main = network()
  const m = await sendThrough(held(), main, piece(), { ...MAIN_HEADERS, 'anthropic-routing-hint': '[redacted]' })
  expect(main.got[0]).toBe(m.text)
  const own = piece()
  own.context_management.edits.push({ type: CLEAR_EDIT, trigger: { type: 'input_tokens', value: 100000 } })
  const net = network()
  const o = await sendThrough(held(), net, own, { ...AGENT_HEADERS, 'anthropic-routing-hint': '[redacted]' })
  expect(net.got[0]).toBe(o.text)
  const off = network()
  const f = await sendThrough(held({ on: false }), off, piece(), { ...AGENT_HEADERS, 'anthropic-routing-hint': '[redacted]' })
  expect(off.got[0]).toBe(f.text)
  // (message threads on, as Claude Code 2.1.332 marks the request of a chat it continues, its
  // tools in: as it came, and why said once an agent, however large its newest piece)
  const at = held({ notes: [], seen: new Set() })
  for (const chars of [8000, 400000]) {
    const t: any = { ...agentRequest(0), thread: { type: 'continue', previous_message_id: 'msg_1' } }
    t.messages = [{ role: 'user', content: [{ type: 'tool_result', tool_use_id: 'toolu_01Old0001', content: 'f1 '.padEnd(chars, 'x'), cache_control: { type: 'ephemeral' } }] }]
    const tn = network()
    const tt = await sendThrough(at, tn, t)
    expect(tn.got).toEqual([tt.text])
  }
  expect(at.notes.filter((n: string) => n.includes('nothing added: message threads on')).length).toBe(1)
})

test("a request's shape: where it goes, the model, its messages and tools, its header names, never a header value or the query", () => {
  const body = JSON.stringify({
    model: 'claude-opus-5-5',
    stream: true,
    max_tokens: 32000,
    tools: [{ name: 'Read' }],
    messages: [{ role: 'user', content: 'hi' }, { role: 'assistant', content: [{ type: 'text', text: 'ok', cache_control: { type: 'ephemeral' } }] }],
  })
  const shape = requestShape({
    url: 'https://api.anthropic.com/v1/messages?beta=true',
    init: { method: 'POST', headers: { 'X-Api-Key': 'sk-made-up-secret', 'x-claude-code-agent-id': 'a1', 'x-claude-code-request-class': 'side' }, body },
  })
  expect(shape).toContain('POST api.anthropic.com/v1/messages, ')
  expect(shape).toContain(`${body.length} characters, model claude-opus-5-5, stream true, 2 messages (last: assistant, marked), 1 tools, max_tokens 32000`)
  expect(shape).toContain('class side, headers: x-api-key x-claude-code-agent-id x-claude-code-request-class')
  expect(shape).not.toContain('sk-made-up-secret')
  expect(shape).not.toContain('beta=true')
  expect(requestShape({ url: 'not a url', init: { body: '{' } })).toContain('POST not a url, 1 characters, not JSON, class -, headers: ')
})

// The start: Claude Code's tool descriptions sent compact (on unless compact_tools = off)
import { COMPACT_TOOLS_DEFAULT, compactDescription, compactToolsSwitchOn, passCompact, withCompactTools } from '../hooks/fewer.mjs'

// (Claude Code 2.1.332's own Bash and Workflow descriptions as a chat gets them with Opus 5.5:
// Bash goes whole, its lines on `cd` and on a background command's timeout word for word; two
// lines of ScheduleWakeup's; one of a user's setup)
const BASH_CD = "- `cd` carries to the next call only in the main session, if the command succeeds and ends inside the working directories. Outside them the shell returns to the start folder; otherwise it stays where it was. Prefer absolute paths — `cd` in a compound command can trigger a permission prompt. Shell state (env vars, functions) does not persist; the shell is initialized from the user's profile."
const BASH_AVOID = '- IMPORTANT: Avoid using this tool to run `cat`, `head`, `tail`, `sed`, `awk`, or `echo` commands, unless explicitly instructed or after you have verified that a dedicated tool cannot accomplish your task. Instead, use the appropriate dedicated tool as this will provide a much better experience for the user.'
const BASH_BG = '- `run_in_background` runs the command detached: it keeps running across turns and re-invokes you when it exits. With it, `timeout` is how long the command may run in the background (default 600000, max 7200000); at that limit it is stopped and you are re-invoked. No `&` needed. Foreground `sleep` is blocked; use Monitor with an until-loop to wait on a condition.'
const BASH_HEAD = ['Executes a bash command and returns its output.', '', BASH_CD, BASH_AVOID, '- Command output is displayed to you, not reliably to the user.', '- `timeout` is in milliseconds: default 120000, max 600000 for a foreground command.', BASH_BG, '']
const BASH_GIT = [
  '# Git',
  '- Interactive flags (`-i`, e.g. `git rebase -i`, `git add -i`) are not supported in this environment.',
  '- Use the `gh` CLI for GitHub operations (PRs, issues, API).',
  '- GitHub notifies the owner of any `@name` written in a PR, issue, or comment. Write a bare `@name` only for a real login you mean to notify. Put roles, placeholders, and code (`@human`, `@reviewer`, `@types/node`) in backticks or drop the `@`, even when copied from project files.',
  '- Commit or push only when the user asks. If on the default branch, branch first.',
  '- Do not commit files that likely contain secrets (.env, credentials.json, .claude/settings.local.json, etc). Warn the user if they specifically request to commit those files.',
  '- End git commit messages with:',
  'Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>',
  '- End PR bodies with:',
  '🤖 Generated with [Claude Code](https://claude.com/claude-code)',
]
const BASH_TEXT = [...BASH_HEAD, ...BASH_GIT].join('\n')
const WORKFLOW = [
  'Execute a workflow script that orchestrates multiple subagents deterministically. Workflows run in the background — this tool returns immediately with a task ID, and a <task-notification> arrives when the workflow completes. Use /workflows to watch live progress.',
  '',
  'ONLY call this tool when the user has explicitly opted into multi-agent orchestration. Workflows can spawn dozens of agents and consume a large amount of tokens; the user must request that scale, not have it inferred. Explicit opt-in means one of:',
  "- The user included the keyword \"ultracode\" in their prompt (you'll see a message from the system confirming it).",
  '- Ultracode is on for the session (a message from the system confirms it) — see **Ultracode** in the workflow authoring reference.',
  "- The user directly asked you to run a workflow or use multi-agent orchestration in their own words (\"use a workflow\", \"run a workflow\", \"fan out agents\", \"orchestrate this with subagents\"). The ask must be in the user's words — a task that would merely benefit from a workflow does not count.",
  '- The user invoked a skill or slash command whose instructions tell you to call Workflow.',
  '- The user asked you to run a specific named or saved workflow.',
  '',
  'For any other task — even one that would clearly benefit from parallelism — do NOT call this tool. Use the Agent tool (if available) for individual subagents, or briefly describe what a multi-agent workflow could do and how much it would roughly cost, and ask the user whether to run it. Mention they can ask for one with "use a workflow" in a future message to skip the ask.',
  '',
  "Every script must begin with `export const meta = {...}`: a PURE LITERAL (no variables, calls or interpolation) giving the workflow's `name`, a one-line `description` (shown in the permission dialog) and optionally `phases` — one `{ title, detail? }` per phase() call, titles matched exactly. Pass the script inline via `script` — do not Write it to a file first, and do not also set the tool's `name` input (that selects a saved workflow); it is plain JavaScript, not TypeScript.",
  '',
  'The canonical multi-stage pattern — pipeline by default, each dimension verifies as soon as its review completes:',
  '  export const meta = {',
  "    name: 'review-changes',",
  "    description: 'Review changed files across dimensions, verify each finding',",
  "    phases: [{ title: 'Review' }, { title: 'Verify' }],",
  '  }',
  "  const DIMENSIONS = [{key: 'bugs', prompt: '...'}, {key: 'perf', prompt: '...'}]",
  '  const results = await pipeline(',
  '    DIMENSIONS,',
  "    d => agent(d.prompt, {label: `review:${d.key}`, phase: 'Review', schema: FINDINGS_SCHEMA}),",
  '    review => parallel(review.findings.map(f => () =>',
  "      agent(`Adversarially verify: ${f.title}`, {label: `verify:${f.file}`, phase: 'Verify', schema: VERDICT_SCHEMA})",
  '        .then(v => ({...f, verdict: v}))',
  '    ))',
  '  )',
  '  const confirmed = results.flat().filter(Boolean).filter(f => f.verdict?.isReal)',
  '  return { confirmed }',
  "  // Dimension 'bugs' findings verify while dimension 'perf' is still reviewing. No wasted wall-clock.",
  '',
  'Before writing a script, load the `workflow-authoring` skill — the workflow authoring reference: script API and gotchas, resume, the **Ultracode** section, quality patterns, worked examples.',
  '',
  'This session has the default workflow size guideline: medium — keep workflows under 10 agents. This is a guideline, not a hard limit — follow it unless the user\'s prompt calls for a different scale. The user can raise or remove it with "Dynamic workflow size" in /config.',
]
const WORKFLOW_TEXT = WORKFLOW.join('\n')
const WAKE_CLAMP = "The runtime clamps to [60, 3600], so you don't need to clamp yourself."
const WAKE_THINK = `Think about what you're actually waiting for, not just "how long should I sleep." If you're polling a CI run that takes ~8 minutes, sleeping 60s burns the cache 8 times before it finishes — sleep ~270s twice instead.`
const VERIFY_LINE = '- Always run `/verify` right before the `commit` command (never for docs or tests).'

test('the start: on with Fewer unless compact_tools = off (COMPACT_TOOLS_DEFAULT), and never with Fewer off or not set up', async () => {
  expect(COMPACT_TOOLS_DEFAULT).toBe('on')
  expect(compactToolsSwitchOn('savers.on = 2026-11-30T21:00:00\ncompact_tools = on # the start\n')).toBe(true)
  // (no word: the default, on since 1.3.0)
  expect(compactToolsSwitchOn('savers.on = 2026-11-30T21:00:00\n')).toBe(true)
  expect(compactToolsSwitchOn('savers.on = 2026-11-30T21:00:00\ncompact_tools =  # none\n')).toBe(true)
  expect(compactToolsSwitchOn('savers.on = 2026-11-30T21:00:00\ncompact_tools = off\n')).toBe(false)
  expect(compactToolsSwitchOn('savers.on = 2026-11-30T21:00:00\ncompact_tools = OFF # mine\n')).toBe(false)
  expect(compactToolsSwitchOn('savers.on = 2026-11-30T21:00:00\nsavers.off = 2026-12-01\ncompact_tools = on\n')).toBe(false)
  expect(compactToolsSwitchOn('savers.on = 2026-11-30T21:00:00\nsavers.off = 2026-12-01\n')).toBe(false)
  expect(compactToolsSwitchOn('compact_tools = on\n')).toBe(false)
  expect(compactToolsSwitchOn('')).toBe(false)
  expect(compactToolsSwitchOn(undefined)).toBe(false)
})

test("the start: a description Fewer knows whole goes compact, what asks for the yes, guards, limits and returns word for word; any other, whole; a tool the table does not know is untouched", async () => {
  expect([BASH_CD.length, BASH_TEXT.length, WORKFLOW_TEXT.length, WAKE_CLAMP.length, WAKE_THINK.length]).toEqual([393, 2151, 3496, 70, 216])
  // (Bash as Claude Code wrote it, whatever the model and the attribution after "# Git": where the
  // shell runs after a `cd` that does not carry over, and that a background command is stopped at
  // its timeout, word for word)
  const fable = BASH_TEXT.replace('Claude Opus 5.5', 'Claude Fable 5.2')
  const attributed = [...BASH_HEAD, '# Git', '- End git commit messages and PR bodies with the attribution lines given in the conversation\'s system-reminder, when one is present.'].join('\n')
  for (const bash of [BASH_TEXT, fable, attributed]) expect(compactDescription('Bash', bash)).toBe(bash)
  for (const kept of ['Outside them the shell returns to the start folder; otherwise it stays where it was.', "the shell is initialized from the user's profile", 'it keeps running across turns', 'at that limit it is stopped and you are re-invoked']) expect(compactDescription('Bash', BASH_TEXT)).toContain(kept)
  // (Workflow: the example script and the line before it go, and the hint at /workflows; the
  // opt-in, the permission dialog, the skill to load and the size guideline word for word)
  const flow = compactDescription('Workflow', WORKFLOW_TEXT)
  expect(flow).toBe([WORKFLOW[0].replace(' Use /workflows to watch live progress.', ''), ...WORKFLOW.slice(1, 13), ...WORKFLOW.slice(32)].join('\n'))
  expect(WORKFLOW_TEXT.length - flow.length).toBe(1006)
  for (const kept of WORKFLOW.slice(2, 13).concat(WORKFLOW.slice(32))) expect(flow).toContain(kept)
  expect(compactDescription('Workflow', flow)).toBe(flow)
  // (another Claude Code, or a user's own setup: a line worded anew, one more line, one line
  // less, another size guideline: the description whole, never half cut)
  for (const [name, other] of [
    ['Bash', BASH_TEXT.replace('not reliably to the user', 'not always to the user')],
    ['Bash', BASH_TEXT.replace(BASH_CD, `${BASH_CD}\n${VERIFY_LINE}`)],
    ['Bash', BASH_TEXT.replace(`${BASH_BG}\n`, '')],
    ['Bash', BASH_HEAD.join('\n')],
    ['Bash', BASH_TEXT.replace('# Git', '## Git')],
    ['Workflow', WORKFLOW_TEXT.replace('medium — keep workflows under 10 agents', 'large — keep workflows under 25 agents')],
    ['Workflow', WORKFLOW_TEXT.replace('  return { confirmed }\n', '')],
  ]) expect(compactDescription(name, other)).toBe(other)
  // (a known line in a description Fewer does not know whole: no line of it changes)
  const wake = ["A line of the user's own.", '', WAKE_CLAMP, '', WAKE_THINK, '', '## The reason field', ''].join('\n')
  expect(compactDescription('ScheduleWakeup', wake)).toBe(wake)
  // (another tool's lines, an MCP server's tool, a tool or a line no table knows: as they came)
  expect(compactDescription('Bash', wake)).toBe(wake)
  expect(compactDescription('Bash', WORKFLOW_TEXT)).toBe(WORKFLOW_TEXT)
  expect(compactDescription('Workflow', BASH_TEXT)).toBe(BASH_TEXT)
  expect(compactDescription('mcp__plugin_files_files__Workflow', WORKFLOW_TEXT)).toBe(WORKFLOW_TEXT)
  expect(compactDescription('mcp__files__Bash', BASH_TEXT)).toBe(BASH_TEXT)
  expect(compactDescription('Read', BASH_TEXT)).toBe(BASH_TEXT)
  expect(compactDescription('constructor', BASH_TEXT)).toBe(BASH_TEXT)
  const odd = '  spaced \n\n\n\n end \n'
  expect(compactDescription('Bash', odd)).toBe(odd)
  expect(compactDescription('Bash', undefined as any)).toBe(undefined)
})

// Claude Code 2.1.332's texts for Claude Sonnet 5 (and Sonnet 4.5, Haiku 4.5): the system's
// messages named <system-reminder>, as it sent them in SkillsBench's containers (the made-up API
// of the runner's wiring check, run 48452632351) and here
import { unknownStartNote } from '../hooks/fewer.mjs'
const SONNET_SKILL = [
  'Invoke a skill.',
  '',
  "A skill is a packaged set of instructions the user or project has set up for a particular kind of task (deploy steps, a review checklist, a repo-specific workflow). Available skills appear in a system-reminder listing with one-line descriptions. When the task at hand is one a listed skill covers, call this tool first — the skill's instructions load into the turn for you to follow in place of your default approach; some skills instead run in a subagent and return the finished result. A skill that runs in the background returns only the agent's name — its result arrives later as a task notification, so don't wait on it or invoke it again in the meantime. Users may also ask for one by name (`/<name>`, or \"slash command\"); that's a request to invoke it.",
  '',
  "- `skill`: exact name from the listing, no leading slash. Plugin skills use `plugin:skill`. Directory-scoped skills are listed with a path prefix (`apps/web:deploy`); when both scoped and unscoped variants of a name exist, pick the one whose directory contains the files you're working on (most specific wins; unscoped otherwise).",
  '- `args`: optional arguments to pass through.',
  '',
  "Only names from the listing (or that the user typed explicitly) are valid. Built-in CLI commands (`/help`, `/clear`, …) aren't skills. If a `<command-name>` block is already present this turn, the skill is loaded — follow it directly rather than calling again.",
  '',
]
const SONNET_TOOLSEARCH = [
  'Fetches full schema definitions for deferred tools so they can be called.',
  '',
  "Deferred tools appear by name in <system-reminder> messages. Until fetched, only the name is known — there is no parameter schema, so the tool cannot be invoked. This tool takes a query, matches it against the deferred tool list, and returns the matched tools' complete JSONSchema definitions inside a <functions> block. Once a tool's schema appears in that result, it is callable exactly like any tool defined at the top of the prompt.",
  '',
  'Result format: each matched tool appears as one <function>{"description": "...", "name": "...", "parameters": {...}}</function> line inside the <functions> block — the same encoding as the tool list at the top of this prompt.',
  '',
  'Query forms:',
  '- "select:Read,Edit,Grep" — fetch these exact tools by name',
  '- "notebook jupyter" — keyword search, up to max_results best matches',
  '- "+slack send" — require "slack" in the name, rank by remaining terms',
]
// (Workflow's: Opus 5.5's with its two lines on ultracode worded for <system-reminder>)
const SONNET_WORKFLOW_TEXT = WORKFLOW_TEXT.replace("you'll see a message from the system confirming it", "you'll see a system-reminder confirming it").replace('(a message from the system confirms it)', '(a system-reminder confirms it)')

test("the start: Claude Code's texts for Claude Sonnet 5 (<system-reminder>) go compact too, each line in its own words; one changed anywhere goes whole, and the plugin says once a session which it did not know", async () => {
  const skill = SONNET_SKILL.join('\n')
  const search = SONNET_TOOLSEARCH.join('\n')
  expect([skill.length, search.length, SONNET_WORKFLOW_TEXT.length]).toEqual([1417, 953, 3480])
  const shortSkill = compactDescription('Skill', skill)
  expect(shortSkill).toBe([...SONNET_SKILL.slice(0, 2), "A skill is a packaged set of instructions the user or project has set up for a particular kind of task. Available skills appear in a system-reminder listing. When the task at hand is one a listed skill covers, call this tool first — its instructions load into the turn for you to follow in place of your default approach; some skills instead run in a subagent and return the finished result. A skill that runs in the background returns only the agent's name — its result arrives later as a task notification, so don't wait on it or invoke it again in the meantime. Users may also ask for one by name (`/<name>`, or \"slash command\"); that's a request to invoke it.", ...SONNET_SKILL.slice(3)].join('\n').trim())
  expect(skill.length - shortSkill.length).toBe(97)
  const shortSearch = compactDescription('ToolSearch', search)
  expect(shortSearch).toBe([...SONNET_TOOLSEARCH.slice(0, 2), "Deferred tools appear by name in <system-reminder> messages; until fetched, one has no parameter schema and cannot be invoked. This tool matches a query against the deferred tool list and returns the matched tools' complete JSONSchema definitions inside a <functions> block. Once a tool's schema appears in that result, it is callable exactly like any tool defined at the top of the prompt.", ...SONNET_TOOLSEARCH.slice(3)].join('\n'))
  expect(search.length - shortSearch.length).toBe(46)
  // (Workflow: the same lines go as in Opus 5.5's, its ultracode lines in Sonnet 5's words)
  const flow = compactDescription('Workflow', SONNET_WORKFLOW_TEXT)
  expect(flow).toBe(compactDescription('Workflow', WORKFLOW_TEXT).replace("you'll see a message from the system confirming it", "you'll see a system-reminder confirming it").replace('(a message from the system confirms it)', '(a system-reminder confirms it)'))
  expect(SONNET_WORKFLOW_TEXT.length - flow.length).toBe(1006)
  for (const kept of ['Only names from the listing (or that the user typed explicitly) are valid.', "don't wait on it or invoke it again in the meantime", 'Result format: each matched tool appears as one <function>', 'cannot be invoked']) expect(shortSkill + shortSearch).toContain(kept)
  // (Sonnet 5's Skill text with Opus 5.5's words is Opus 5.5's own, known: its compact text)
  expect(compactDescription('Skill', skill.replace('a system-reminder listing', 'a listing from the system'))).toBe(shortSkill.replace('a system-reminder listing', 'a listing from the system'))
  // (a line worded anew, Opus 5.5's line inside Sonnet 5's text, a line of one more or one less,
  // another size guideline: whole, never half cut)
  for (const [name, other] of [
    ['Skill', skill.replace('a system-reminder listing', 'a reminder listing')],
    ['Skill', skill.replace('\n- `args`', '\n- `args`: twice.\n- `args`')],
    ['ToolSearch', search.replace('<system-reminder> messages', '<system-note> messages')],
    ['ToolSearch', SONNET_TOOLSEARCH.slice(0, -1).join('\n')],
    ['Workflow', SONNET_WORKFLOW_TEXT.replace('medium — keep workflows under 10 agents', 'large — keep workflows under 25 agents')],
    ['Workflow', WORKFLOW_TEXT.replace("you'll see a message from the system confirming it", "you'll see a system-reminder confirming it")],
  ]) expect(compactDescription(name, other)).toBe(other)
  // (a request: the known texts compact, one not known whole, and that one named)
  const tools = [
    { name: 'Skill', description: skill, input_schema: { type: 'object' } },
    { name: 'ToolSearch', description: search.replace('<system-reminder> messages', '<system-note> messages'), input_schema: { type: 'object' } },
    { name: 'Workflow', description: SONNET_WORKFLOW_TEXT, input_schema: { type: 'object' } },
    { name: 'mcp__files__Skill', description: 'a server of its own', input_schema: { type: 'object' } },
    { name: 'Bash', description: BASH_TEXT, input_schema: { type: 'object' } },
  ]
  const body = JSON.stringify({ model: 'claude-sonnet-5', messages: [{ role: 'user', content: 'go' }], tools })
  const unknown: string[] = []
  const sent = withCompactTools({ url: API, init: { method: 'POST', body } } as any, unknown)
  expect(JSON.parse(sent.init.body).tools.map((t: any) => t.description)).toEqual([shortSkill, tools[1].description, flow, 'a server of its own', BASH_TEXT])
  expect(unknown).toEqual(['ToolSearch (949 characters)'])
  // (without the array: the same request)
  expect(withCompactTools({ url: API, init: { method: 'POST', body } } as any).init.body).toBe(sent.init.body)
  // (nothing known: the request itself, and each not known named)
  const none: string[] = []
  const odd = { url: API, init: { method: 'POST', body: JSON.stringify({ messages: [], tools: [tools[1], { name: 'Agent', description: 'Launch an agent.\n\n- general-purpose: a type of my own' }] }) } }
  expect(withCompactTools(odd as any, none)).toBe(odd)
  expect(none).toEqual(['ToolSearch (949 characters)', 'Agent (53 characters)'])
  // (the note: each tool once a session; none when all were known)
  const noted = new Set<string>()
  expect(unknownStartNote(none, noted)).toBe('the start: not shortened, sent whole as Claude Code wrote it (not one this version of Fewer knows): the description of ToolSearch (949 characters), the description of Agent (53 characters)')
  expect(unknownStartNote(none, noted)).toBe('')
  expect(unknownStartNote(['Agent (60 characters)', 'Skill (10 characters)'], noted)).toBe('the start: not shortened, sent whole as Claude Code wrote it (not one this version of Fewer knows): the description of Skill (10 characters)')
  expect(unknownStartNote([], new Set())).toBe('')
  // (Opus 5.5's texts: nothing named)
  const known: string[] = []
  withCompactTools({ url: API, init: { method: 'POST', body: JSON.stringify({ messages: [], tools: [{ name: 'Workflow', description: WORKFLOW_TEXT }, { name: 'Bash', description: BASH_TEXT }] }) } } as any, known)
  expect(known).toEqual([])
})

// (a session whose start goes as Claude Code wrote it from its first request says why: the
// switch, Fewer not on, no config, the guard; the switch is read before the guard is asked)
import { startOffNote } from '../hooks/fewer.mjs'
test("the start: a session whose start is not shortened at all says why in the plugin's log, never silent", () => {
  const on = 'savers.on = 2026-11-30T21:00:00\n'
  const why = "the start: Claude Code's own tool descriptions go as it wrote them this session: "
  expect(startOffNote(on, false)).toBe('')
  expect(startOffNote(on + 'compact_tools = on # mine\n', false)).toBe('')
  expect(startOffNote(on + 'compact_tools = off\n', false)).toBe(why + "compact_tools = off in Fewer's config")
  expect(startOffNote(on + 'compact_tools = off\n', true)).toBe(why + "compact_tools = off in Fewer's config")
  expect(startOffNote(on + 'savers.off = 2026-12-01\n', false)).toBe(why + 'Fewer is not on')
  expect(startOffNote('compact_tools = on\n', false)).toBe(why + 'Fewer is not on')
  expect(startOffNote('', false)).toBe(why + 'Fewer is not on')
  expect(startOffNote(null, false)).toBe(why + "Fewer's config is not there")
  expect(startOffNote(undefined, false)).toBe(why + "Fewer's config is not there")
  expect(startOffNote(on, true)).toBe(why + 'guarded (managed settings or a managed MCP file on this machine, or a session Fewer started)')
})

test("the start: a request's tools keep their names, schemas and order, the same in every request of a chat; anything else goes as it came", async () => {
  const schema = { type: 'object', properties: { command: { type: 'string', description: BASH_CD } }, required: ['command'] }
  const tools = [
    { name: 'Bash', description: BASH_TEXT, input_schema: schema },
    { name: 'mcp__files__Bash', description: BASH_TEXT, input_schema: schema },
    { name: 'mcp__plugin_files_files__Bash', description: BASH_TEXT, input_schema: schema },
    { name: 'DeferredToolPlaceholder', description: 'Reserved placeholder that keeps deferred tool loading active; never call this tool.', input_schema: { type: 'object' }, defer_loading: true },
    { name: 'Workflow', description: WORKFLOW_TEXT, input_schema: { type: 'object', properties: { script: { type: 'string', description: WORKFLOW[11] }, timeout: { type: 'number', maximum: 2.5e-7 } } } },
  ]
  const request = (body: unknown, more = {}) => ({
    url: 'https://api.anthropic.com/v1/messages?beta=true',
    init: { method: 'POST', headers: { 'x-api-key': 'made-up' }, body: typeof body === 'string' ? body : JSON.stringify(body), ...more },
  })
  const first = { model: 'claude-opus-5-5', system: [{ type: 'text', text: BASH_CD }], tools, messages: [{ role: 'user', content: BASH_CD }], thread: { type: 'create' } }
  const e = request(first)
  const sent = withCompactTools(e)
  const got = JSON.parse(sent.init.body)
  // (Bash whole, as an MCP server's and a plugin's tools of its name are)
  expect(got.tools[0]).toEqual({ name: 'Bash', description: BASH_TEXT, input_schema: schema })
  expect(Object.keys(got.tools[0])).toEqual(['name', 'description', 'input_schema'])
  expect(got.tools.slice(1, 4)).toEqual(tools.slice(1, 4))
  expect(got.tools[4]).toEqual({ ...tools[4], description: compactDescription('Workflow', WORKFLOW_TEXT) })
  expect(got.tools[4].description.length < WORKFLOW_TEXT.length).toBe(true)
  // (each tool's name and input schema in the body as Claude Code wrote them, byte for byte)
  expect(got.tools.map((t: any) => t.name)).toEqual(tools.map((t) => t.name))
  for (const t of tools) expect(sent.init.body).toContain(`"name":${JSON.stringify(t.name)},`)
  for (const t of tools) expect(sent.init.body).toContain(`"input_schema":${JSON.stringify(t.input_schema)}`)
  expect({ ...got, tools: 0 }).toEqual({ ...first, tools: 0 })
  expect(Object.keys(got)).toEqual(Object.keys(first))
  expect({ url: sent.url, ...sent.init, body: 0 }).toEqual({ url: e.url, ...e.init, body: 0 })
  // (a later request of the chat, and one that continues a thread: the same tools, character
  // for character)
  const toolsOf = (r: any) => JSON.stringify(JSON.parse(r.init.body).tools)
  const later = withCompactTools(request({ ...first, messages: [...first.messages, { role: 'assistant', content: 'ok' }, { role: 'user', content: 'more' }] }))
  const continued = withCompactTools(request({ ...first, messages: [{ role: 'user', content: 'more' }], thread: { type: 'continue', previous_message_id: 'msg_1' } }))
  expect(toolsOf(later)).toBe(toolsOf(sent))
  expect(toolsOf(continued)).toBe(toolsOf(sent))
  // (as it came, the very object: no line the table knows, no tool list, not JSON, a list, more
  // after the object's end, a GET, another address, a body of bytes, no body)
  for (const same of [
    request({ ...first, tools: tools.slice(1, 4) }),
    request({ ...first, tools: undefined }),
    request({ ...first, tools: 'Bash' }),
    request('{"tools": ['),
    request([first]),
    request(`${JSON.stringify(first)} {}`),
    request(first, { method: 'GET' }),
    { ...e, url: 'https://api.anthropic.com/v1/messages/count_tokens' },
    { ...e, init: { ...e.init, body: { base64: 'e30=' } } },
    { url: e.url },
  ]) expect(withCompactTools(same as any)).toBe(same)
})

test('the start: refused (400) with its start compact, the request as Claude Code made it once more; when that one goes through, none is sent compact again this session', async () => {
  const e = { url: 'https://api.anthropic.com/v1/messages', init: { method: 'POST', body: 'own' } }
  const compact = { ...e, init: { ...e.init, body: 'compact' } }
  const run = async (status: (body: string) => number, sent: any = compact) => {
    const bodies: string[] = []
    const notes: string[] = []
    let refused = 0
    const r = await passCompact(e, sent, async (x: any) => {
      bodies.push(x.init.body)
      return { value: { status: status(x.init.body), text: 'tools: not allowed' } }
    }, { refuse: () => refused++, notes })
    return { status: r.value.status, bodies, refused, notes: notes.length, said: notes.join('') }
  }
  expect(await run(() => 200)).toEqual({ status: 200, bodies: ['compact'], refused: 0, notes: 0, said: '' })
  expect(await run(() => 500)).toEqual({ status: 500, bodies: ['compact'], refused: 0, notes: 0, said: '' })
  const refusal = await run((body) => (body === 'compact' ? 400 : 200))
  expect({ ...refusal, said: '' }).toEqual({ status: 200, bodies: ['compact', 'own'], refused: 1, notes: 1, said: '' })
  expect(refusal.said).toContain('the API refused the compact tool descriptions (400), none sent compact again this session: tools: not allowed')
  // (refused as Claude Code made it too: not the compact start's doing, which stays on)
  expect(await run(() => 400)).toEqual({ status: 400, bodies: ['compact', 'own'], refused: 0, notes: 0, said: '' })
  // (a request not sent compact: once, as it came)
  expect(await run(() => 400, e)).toEqual({ status: 400, bodies: ['own'], refused: 0, notes: 0, said: '' })
})

import { BODY_REFUSED, guarded } from '../hooks/fewer.mjs'

test('the start: refused for its own body by a gateway too (413, 422), the request as Claude Code made it once more; a status not about the body (401, 403, 404, 408, 409, 429, 5xx) is sent once, and the start stays on; 400 as before', async () => {
  const e = { url: 'https://gateway.example/v1/messages', init: { method: 'POST', body: 'own' } }
  const compact = { ...e, init: { ...e.init, body: 'compact' } }
  const run = async (status: (body: string) => number) => {
    const bodies: string[] = []
    const notes: string[] = []
    let refused = 0
    const r = await passCompact(e, compact, async (x: any) => {
      bodies.push(x.init.body)
      return { value: { status: status(x.init.body), text: 'tools: not allowed' } }
    }, { refuse: () => refused++, notes })
    return { status: r.value.status, bodies, refused, said: notes.join('|') }
  }
  const said = (s: number) => `the start: the API refused the compact tool descriptions (${s}), none sent compact again this session: tools: not allowed`
  expect(BODY_REFUSED).toEqual([400, 413, 422])
  for (const s of [413, 422]) {
    expect(await run((body) => (body === 'compact' ? s : 200))).toEqual({ status: 200, bodies: ['compact', 'own'], refused: 1, said: said(s) })
    // (refused as Claude Code made it too: not the compact start's doing, which stays on)
    expect(await run(() => s)).toEqual({ status: s, bodies: ['compact', 'own'], refused: 0, said: '' })
  }
  for (const s of [401, 403, 404, 408, 409, 429, 500, 502, 503, 504, 529]) {
    expect(await run((body) => (body === 'compact' ? s : 200))).toEqual({ status: s, bodies: ['compact'], refused: 0, said: '' })
  }
  // (400, byte for byte as before: its note's words; refused as Claude Code made it with another
  // status, still the compact start's doing)
  expect(await run((body) => (body === 'compact' ? 400 : 200))).toEqual({ status: 200, bodies: ['compact', 'own'], refused: 1, said: said(400) })
  expect(await run((body) => (body === 'compact' ? 400 : 422))).toEqual({ status: 422, bodies: ['compact', 'own'], refused: 1, said: said(400) })
  expect(await run(() => 400)).toEqual({ status: 400, bodies: ['compact', 'own'], refused: 0, said: '' })
})

test("guarded: the system not known (session.info failed or named none), a managed MCP file in any system's folder is the guard, the Mac's too; the system known, only its own folder, as before", async () => {
  // (a made-up machine of the mod's own: the kit's test `$` has no fs, settings or env, and its
  // engine raises no http.fetch; the paths each look asked for, in order)
  const files: Files = {}
  const asked: string[] = []
  const $ = {
    settings: { read: async () => ({}) },
    fs: { exists: async (p: string) => (asked.push(p), p in files) },
    env: { get: async () => '' },
  }
  const mac = '/Library/Application Support/ClaudeCode/managed-mcp.json'
  const windows = 'C:\\Program Files\\ClaudeCode\\managed-mcp.json'
  const linux = '/etc/claude-code/managed-mcp.json'
  const each = async () => [await guarded($, ''), await guarded($, undefined), await guarded($, 'macos'), await guarded($, 'windows'), await guarded($, 'linux')]
  expect(await each()).toEqual([false, false, false, false, false])
  // (the system known: today's one look, in its own folder; not known: every folder)
  expect(asked).toEqual([mac, windows, linux, mac, windows, linux, mac, windows, linux])
  files[mac] = '{}'
  expect(await each()).toEqual([true, true, true, false, false])
  delete files[mac]
  files[windows] = '{}'
  expect(await each()).toEqual([true, true, false, true, false])
  delete files[windows]
  files[linux] = '{}'
  expect(await each()).toEqual([true, true, false, false, true])
})

test("the start: only a description's own text is written anew, so nothing a chat holds decides how its tools are sent: a long fraction, a number JavaScript cannot hold, the body's own spacing and escapes", async () => {
  const tools = [{ name: 'Workflow', description: WORKFLOW_TEXT, input_schema: { type: 'object', properties: { timeout: { type: 'number', maximum: 9007199254740991 } } } }]
  const sent = (body: string) => withCompactTools({ url: 'https://api.anthropic.com/v1/messages', init: { method: 'POST', body } } as any).init.body as string
  const was = JSON.stringify(WORKFLOW_TEXT)
  const now = JSON.stringify(compactDescription('Workflow', WORKFLOW_TEXT))
  expect(now.length < was.length).toBe(true)
  const first = JSON.stringify({ model: 'claude-opus-5-5', messages: [{ role: 'user', content: 'go' }], tools })
  expect(sent(first)).toBe(first.replace(was, now))
  // (a later request of the chat holds a call whose number has 16 digits after its point, as a
  // sum of fractions has: while the whole request was written anew, this one went as it came,
  // its tools whole where the chat's requests before had them compact; seen with a real Claude
  // Code, plugin_check.py)
  const call = { type: 'tool_use', id: 'toolu_1', name: 'ToolSearch', input: { query: 'select:Read', max_results: 2.0000000000000004 } }
  const later = JSON.stringify({ model: 'claude-opus-5-5', messages: [{ role: 'user', content: 'go' }, { role: 'assistant', content: [call] }], tools })
  expect(later).toContain('"max_results":2.0000000000000004')
  expect(sent(later)).toBe(later.replace(was, now))
  // (a whole number past what JavaScript holds: its digits go on as they came)
  const long = later.replace('"max_results":2.0000000000000004', '"max_results":12345678901234567890')
  expect(sent(long)).toBe(long.replace(was, now))
  // (a body with spacing and escapes of its own: a key written twice, of which JSON.parse reads
  // the last; a description inside the schema; a quote, a backslash before a closing quote and
  // brackets inside a text)
  const escaped = was.replace('—', '\\u2014')
  const own = `{ "messages" : [ { "role" : "user", "content" : "a \\"tools\\": [ } text \\\\" } ] ,\n "tools" : [ ],\n "tools" : [ { "name" : "Workflow" , "input_schema" : { "description" : ${was} } , "description" : "old", "description" : ${escaped} } ] }`
  expect(escaped).not.toBe(was)
  expect(JSON.parse(own).tools[0].description).toBe(WORKFLOW_TEXT)
  expect(JSON.parse(own).messages[0].content).toBe('a "tools": [ } text \\')
  expect(sent(own)).toBe(own.replace(`"description" : ${escaped}`, `"description" : ${now}`))
})

// The first mark: a chat's first request with one more cache mark where a second surely follows
import { FIRST_MARK_DIR, FIRST_MARK_REACH, FIRST_MARK_TAIL, firstMark, firstMarkState, firstMarkSwitchOn, passStart, withFirstMark } from '../hooks/fewer.mjs'

const FM_SESSION = '1d6fe98b-6ce6-4c94-8f1a-6bad5e9fb443'
const FM_HOUR = { type: 'ephemeral', ttl: '1h' }
const FM_PROMPT = 'Implement a program that 100% solves the specification. That is all you need to do.'
// (a chat's first request as Claude Code 2.1.332 writes it with its experimental betas off
// (CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1), as SlopCodeBench's harness sets them (W8_FACTS: a
// real Claude Code against a made-up API; that variable alone decides it, not stdin or `-p`):
// the system's two marks, the person's message marked, then its own attachments and Fewer's
// read-ahead as a message of its own, a text)
function fmFirst(tail = 'x'.repeat(FIRST_MARK_TAIL * 4 + 400), mark: any = FM_HOUR): any {
  return {
    model: 'claude-opus-5-5',
    messages: [
      { role: 'user', content: [{ type: 'text', text: FM_PROMPT, cache_control: mark }] },
      { role: 'system', content: `SessionStart hook additional context: this folder\n${tail}` },
    ],
    system: [{ type: 'text', text: 'x-anthropic-billing-header: cc_version=2.1.332' }, { type: 'text', text: 'You are Claude Code.', cache_control: mark }, { type: 'text', text: 'Rules.', cache_control: mark }],
    tools: [{ name: 'Bash', description: 'Runs a command.', input_schema: { type: 'object', properties: { command: { type: 'string' } } } }],
    metadata: { user_id: JSON.stringify({ device_id: 'd1', account_uuid: '', session_id: FM_SESSION }) },
    max_tokens: 64000,
    stream: true,
  }
}
const fmReq = (body: any, headers: Record<string, string> = {}) => ({ url: 'https://api.anthropic.com/v1/messages', init: { method: 'POST', headers: { 'content-type': 'application/json', ...headers }, body: typeof body === 'string' ? body : JSON.stringify(body) } })
const fmMarks = (body: string) => (body.match(/"cache_control"/g) ?? []).length
// (the chat's second request after a first reply of n tool calls, as Claude Code writes it: the
// person's message a text again, its last result marked)
function fmSecond(first: any, n: number): any {
  const calls = Array.from({ length: n }, (_, i) => ({ type: 'tool_use', id: `toolu_0${i}`, name: 'Bash', input: { command: `echo ${i}` } }))
  const results = Array.from({ length: n }, (_, i) => ({ type: 'tool_result', tool_use_id: `toolu_0${i}`, content: `${i}`, ...(i === n - 1 ? { cache_control: FM_HOUR } : {}) }))
  return { ...first, messages: [{ role: 'user', content: FM_PROMPT }, first.messages[1], { role: 'assistant', content: calls }, { role: 'user', content: results }] }
}

test("the first mark: a chat's first request started SlopCodeBench's way gets exactly one more mark, a copy of Claude Code's own, on its last block; every other character as it came", async () => {
  const body = fmFirst()
  const e = fmReq(body)
  const plan = withFirstMark(e as any, new Map())
  const want = JSON.stringify({ ...body, messages: [body.messages[0], { role: 'system', content: [{ type: 'text', text: body.messages[1].content, cache_control: FM_HOUR }] }] })
  expect(plan.e.init.body).toBe(want)
  expect(fmMarks(e.init.body)).toBe(3)
  expect(fmMarks(plan.e.init.body)).toBe(4)
  expect({ ...plan.e, init: { ...plan.e.init, body: '' } }).toEqual({ ...e, init: { ...e.init, body: '' } })
  expect(plan.session).toBe(FM_SESSION)
  expect(plan.first.k).toBe(1)
  // (the last message a list of blocks: the mark after the last block's own keys; a mark of the
  // 5 minutes copied as it is)
  const five = { type: 'ephemeral' }
  const listed = fmFirst(undefined, five)
  listed.messages[1].content = [{ type: 'text', text: 'a' }, { type: 'text', text: 'x'.repeat(FIRST_MARK_TAIL * 4) }]
  expect(withFirstMark(fmReq(listed) as any, new Map()).e.init.body).toBe(JSON.stringify({ ...listed, messages: [listed.messages[0], { role: 'system', content: [{ type: 'text', text: 'a' }, { type: 'text', text: 'x'.repeat(FIRST_MARK_TAIL * 4), cache_control: five }] }] }))
  // (a body with spacing of its own and a number JavaScript cannot hold: only the mark is written in)
  const spaced = JSON.stringify(body, null, 1).replace('"max_tokens": 64000', '"max_tokens": 12345678901234567890')
  const text = JSON.stringify(body.messages[1].content)
  expect(withFirstMark(fmReq(spaced) as any, new Map()).e.init.body).toBe(spaced.replace(text, `[{"type":"text","text":${text},"cache_control":${JSON.stringify(FM_HOUR)}}]`))
})

test('the first mark: a SkillsBench-shaped first request, four marks already, a short tail, a second or later request, a helper\'s and a workflow agent\'s request, a shorter time to live before a longer: each as it came', async () => {
  const none = (body: any, headers: Record<string, string> = {}, marked = new Map()) => expect(withFirstMark(fmReq(body, headers) as any, marked)).toBe(undefined)
  // (the betas on, as SkillsBench and `claude -p` leave them: Claude Code's mark on the last block already)
  const skb = fmFirst()
  skb.messages = [{ role: 'user', content: FM_PROMPT }, { role: 'system', content: [{ type: 'text', text: 'x'.repeat(9000), cache_control: FM_HOUR }] }]
  none(skb)
  // (four marks: no room for one more)
  const four = fmFirst()
  four.tools[0].cache_control = FM_HOUR
  none(four)
  // (less than FIRST_MARK_TAIL tokens after Claude Code's mark)
  none(fmFirst('x'.repeat(FIRST_MARK_TAIL * 4 - 200)))
  // (a helper's, a workflow agent's: their requests name the agent)
  none(fmFirst(), { 'x-claude-code-agent-id': 'a1b2' })
  none(fmFirst(), { 'X-Claude-Code-Agent-Id': 'wf-agent-1' })
  // (a second request whose first was not marked, and a third: as they came)
  none(fmSecond(fmFirst(), 12))
  const marked = new Map([[FM_SESSION, withFirstMark(fmReq(fmFirst()) as any, new Map()).first]])
  const third = fmSecond(fmFirst(), 1)
  third.messages.push({ role: 'assistant', content: [{ type: 'text', text: 'ok' }] }, { role: 'user', content: [{ type: 'text', text: 'go on', cache_control: FM_HOUR }] })
  none(third, {}, marked)
  // (a shorter time to live before the longer one: the order the API asks is Claude Code's to keep)
  const mixed = fmFirst()
  mixed.system[1].cache_control = { type: 'ephemeral' }
  none(mixed)
  // (no session named, not the messages API, not a POST, not JSON, no tools)
  const anon = fmFirst()
  anon.metadata = {}
  none(anon)
  expect(withFirstMark({ ...fmReq(fmFirst()), url: 'https://api.anthropic.com/v1/messages/count_tokens' } as any, new Map())).toBe(undefined)
  expect(withFirstMark({ ...fmReq(fmFirst()), init: { ...fmReq(fmFirst()).init, method: 'GET' } } as any, new Map())).toBe(undefined)
  none('not json')
  const bare = fmFirst()
  bare.tools = []
  none(bare)
})

test(`the first mark: the second request marks the same block again only when its first reply put more than FIRST_MARK_REACH (${FIRST_MARK_REACH}) blocks before Claude Code's last mark`, async () => {
  const first = fmFirst()
  const marked = new Map([[FM_SESSION, withFirstMark(fmReq(first) as any, new Map()).first]])
  // (8 calls and 8 results: 16 blocks, within the API's look back: as it came)
  expect(withFirstMark(fmReq(fmSecond(first, 1)) as any, marked)).toBe(undefined)
  expect(withFirstMark(fmReq(fmSecond(first, 8)) as any, marked)).toBe(undefined)
  // (9 and 9: the same block marked again, a copy of Claude Code's last mark)
  const far = fmSecond(first, 9)
  const plan = withFirstMark(fmReq(far) as any, marked)
  expect(plan.e.init.body).toBe(JSON.stringify({ ...far, messages: [far.messages[0], { role: 'system', content: [{ type: 'text', text: far.messages[1].content, cache_control: FM_HOUR }] }, ...far.messages.slice(2)] }))
  expect(plan.first).toBe(undefined)
  // (another chat's: as it came)
  const other = fmSecond(first, 9)
  other.messages[1] = { role: 'system', content: 'another chat' }
  expect(withFirstMark(fmReq(other) as any, marked)).toBe(undefined)
})

test("the first mark: only with Fewer on, the switch on, no guard, Claude Code's own request, not refused this session, and the read-ahead's note for the session (a question job has none)", async () => {
  const home = '/h/.fewer'
  const config = `${home}/config`
  const note = `${home}/${FIRST_MARK_DIR}/${FM_SESSION}`
  const files: Record<string, string> = { [config]: 'savers.on = 2026-11-30T21:00:00\n', [note]: '' }
  const $ = {
    env: { get: async (k: string) => (k === 'FEWER_HOME' ? home : '') },
    fs: { exists: async (p: string) => p in files, read: async (p: string) => files[p], write: async () => undefined },
    settings: { read: async () => ({}) },
    session: { info: async () => ({ platform: 'linux' }) },
    clock: { now: async () => 0 },
  }
  const engine = { origin: { plugin: 'engine' } }
  const e = fmReq(fmFirst())
  const run = async (state = firstMarkState(), next: any = engine) => (await firstMark($, e, next, state)).init.body
  const want = withFirstMark(e as any, new Map()).e.init.body
  expect(await run()).toBe(want)
  // (the state keeps where the mark went, for the second request)
  const state = firstMarkState()
  await run(state)
  expect([...state.marked.keys()]).toEqual([FM_SESSION])
  // (a question job: read-ahead left no note for the session)
  delete files[note]
  expect(await run()).toBe(e.init.body)
  files[note] = ''
  // (the switch off; Fewer off; never set up; the switch on)
  for (const [cfg, marks] of [
    ['savers.on = 2026-11-30T21:00:00\nfirst_mark = off\n', false],
    ['savers.on = 2026-11-30T21:00:00\nfirst_mark = OFF # mine\n', false],
    ['savers.on = 2026-11-30T21:00:00\nsavers.off = 2026-12-01\n', false],
    ['first_mark = on\n', false],
    ['savers.on = 2026-11-30T21:00:00\nfirst_mark = on\n', true],
  ] as const) {
    files[config] = cfg
    expect(firstMarkSwitchOn(cfg)).toBe(marks)
    expect(await run()).toBe(marks ? want : e.init.body)
  }
  delete files[config]
  expect(await run()).toBe(e.init.body)
  files[config] = 'savers.on = 2026-11-30T21:00:00\n'
  // (an organization's managed settings: guarded)
  const managed = ['/etc/claude-code/managed-mcp.json', '/Library/Application Support/ClaudeCode/managed-mcp.json', 'C:\\Program Files\\ClaudeCode\\managed-mcp.json']
  for (const m of managed) files[m] = '{}'
  expect(await run()).toBe(e.init.body)
  for (const m of managed) delete files[m]
  // (another mod's request; refused once this session)
  expect(await run(firstMarkState(), { origin: { plugin: 'other' } })).toBe(e.init.body)
  const refused = firstMarkState()
  refused.refused = true
  expect(await run(refused)).toBe(e.init.body)
  expect(await run()).toBe(want)
})

test('the first mark: refused for its body (400, 413, 422), the request goes once more as Claude Code wrote it, and none is marked again this session whatever that one gets; the compact start not blamed for it; any other status once, as it came', async () => {
  const e = fmReq(fmFirst())
  // (with the start as Claude Code wrote it, and with the start compact)
  const small = { ...e, init: { ...e.init, body: e.init.body.replace('Runs a command.', 'Runs.') } }
  for (const compact of [e, small]) {
    const sent = withFirstMark(compact as any, new Map()).e
    const run = async (status: (body: string) => number) => {
      const bodies: string[] = []
      const notes: string[] = []
      const refused = { mark: 0, start: 0 }
      const r = await passStart(e, compact, sent, async (x: any) => {
        bodies.push(x.init.body === e.init.body ? 'own' : x.init.body === compact.init.body ? 'compact' : 'marked')
        return { value: { status: status(x.init.body), text: 'cache_control: too many' } }
      }, { refuseMark: () => refused.mark++, refuseCompact: () => refused.start++, notes })
      return { status: r.value.status, bodies, refused, said: notes.join('|') }
    }
    for (const s of [400, 413, 422]) {
      // (the mark refused, the request as Claude Code wrote it taken: no mark again, the start
      // stays on, two sends)
      expect(await run((b) => (b === e.init.body ? 200 : s))).toEqual({ status: 200, bodies: ['marked', 'own'], refused: { mark: 1, start: 0 }, said: `the first mark: the API refused a request sent with it (${s}), none added again this session: cache_control: too many` })
      // (refused the same way as Claude Code wrote it: no mark again either, so no later request
      // is sent twice for it; still two sends)
      expect(await run(() => s)).toEqual({ status: s, bodies: ['marked', 'own'], refused: { mark: 1, start: 0 }, said: `the first mark: the API refused a request sent with it (${s}), none added again this session, and refused the same way as Claude Code wrote it: cache_control: too many` })
    }
    expect(await run((b) => (b === e.init.body ? 200 : 429))).toEqual({ status: 429, bodies: ['marked'], refused: { mark: 0, start: 0 }, said: '' })
  }
  // (no mark: passCompact as before the mark, the start refused for its own sake)
  const bodies: string[] = []
  const refused = { mark: 0, start: 0 }
  const r = await passStart(e, small, small, async (x: any) => {
    bodies.push(x.init.body === e.init.body ? 'own' : 'compact')
    return { value: { status: x.init.body === e.init.body ? 200 : 400, text: 'tools: bad' } }
  }, { refuseMark: () => refused.mark++, refuseCompact: () => refused.start++, notes: [] })
  expect([r.value.status, bodies, refused]).toEqual([200, ['compact', 'own'], { mark: 0, start: 1 }])
  bodies.length = 0
  expect((await passStart(e, e, e, async (x: any) => (bodies.push('own'), { value: { status: 400 } }), { refuseMark: () => refused.mark++, refuseCompact: () => refused.start++, notes: [] })).value.status).toBe(400)
  expect([bodies, refused]).toEqual([['own'], { mark: 0, start: 1 }])
})

// Agent and Workflow by name only (`defer_tools = on`): Claude Code's note of deferred tools as
// its prompt.attachment hook hands it (2.1.332, claude-sonnet-5 and claude-opus-5-5 alike: the
// reminder tags, or Opus's system channel, go around it)
const NOTE_HEAD = 'The following deferred tools are now available via ToolSearch. Their schemas are NOT loaded — calling them directly will fail with InputValidationError. Use ToolSearch with query "select:<name>[,<name>...]" to load tool schemas before calling them:'
const OWN_DEFERRED = ['CronCreate', 'CronDelete', 'CronList', 'EnterWorktree', 'ExitWorktree', 'Monitor', 'NotebookEdit', 'SendMessage', 'TaskStop', 'WebFetch', 'WebSearch']
const FIRST_NOTE = `${NOTE_HEAD}\n${OWN_DEFERRED.join('\n')}`
const BY_NAME_CONFIG = 'savers.on = 2026-12-04\nsavers.defer = Agent, Workflow\ndefer_tools = on\n'
const ENGINE = { plugin: 'engine', tier: 'core' } as const

test('by name only: the switch is off unless `defer_tools = on` with Fewer on; an unknown word is off', () => {
  expect(DEFER_TOOLS).toEqual(['Agent'])
  expect(DEFER_TOOLS_DEFAULT).toBe('off')
  expect(deferToolsSwitchOn('savers.on = 2026-12-04\n')).toBe(false)
  expect(deferToolsSwitchOn('savers.on = 2026-12-04\ndefer_tools = on\n')).toBe(true)
  expect(deferToolsSwitchOn('savers.on = 2026-12-04\ndefer_tools = ON   # measuring\n')).toBe(true)
  expect(deferToolsSwitchOn('savers.on = 2026-12-04\ndefer_tools = off\n')).toBe(false)
  expect(deferToolsSwitchOn('savers.on = 2026-12-04\ndefer_tools = yes\n')).toBe(false)
  expect(deferToolsSwitchOn('savers.on = 2026-12-04\ndefer_tools =\n')).toBe(false)
  expect(deferToolsSwitchOn('savers.on = 2026-12-04\nsavers.off = 2026-12-05\ndefer_tools = on\n')).toBe(false)
  expect(deferToolsSwitchOn('defer_tools = on\n')).toBe(false)
})

test("by name only: a first message that says helper, subagent, workflow or Explore keeps both whole; the bare word agent does not", () => {
  for (const asks of ['Use one helper (a subagent) for this whole job', 'Use four helpers (subagents) at the same time', 'Use helpers to review', 'Run one workflow (Claude Code\'s Workflow tool) of four agents', 'Use one Explore agent (subagent_type Explore) for this', 'HELPERS please', 'a sub-agent each', 'Workflows, then'])
    expect(asksForHelpers(asks)).toBe(true)
  for (const plain of ['Run the test suite', 'Which agent wrote this?', 'the agents.md file', 'explore the code and fix the bug', 'helpful hints', 'subagent_type', '', null, undefined])
    expect(asksForHelpers(plain)).toBe(false)
  // (other ways of asking, Workflow's own words among them; still never the bare word agent)
  for (const asks of ['fan out agents to review these 20 files', 'use multi-agent orchestration for this', 'use the Agent tool to review each module', 'spawn 4 agents in parallel to review calc/', 'run this with parallel agents', 'delegate this to an agent', 'Use the Task tool for each file', 'explore agent please', 'three agents at once'])
    expect(asksForHelpers(asks)).toBe(true)
  for (const plain of ['fix 2 bugs in the agent code', 'start the agent server', 'the user agent string'])
    expect(asksForHelpers(plain)).toBe(false)
  expect(toolsByName(BY_NAME_CONFIG, 'Fix the failing test')).toEqual(['Agent'])
  expect(toolsByName(BY_NAME_CONFIG, 'Use one helper (a subagent) for this whole job')).toEqual([])
  // (Workflow stays whole: its own words say to call it only when the person asks)
  expect(DEFER_TOOLS).toEqual(['Agent'])
  // (the person's chats of the last 30 days called a tool: fewer install left it out of the line)
  expect(toolsByName(BY_NAME_CONFIG.replace('Agent, Workflow', 'Workflow'), 'Fix it')).toEqual([])
  // (a main chat called it since: whole, for 30 days from its last call)
  expect(toolsByName(BY_NAME_CONFIG, 'Fix it', ['Agent'])).toEqual([])
  const day = 86_400_000
  const now = 100 * day
  expect(calledLately(`Agent ${now - 29 * day}\n`, now)).toEqual(['Agent'])
  expect(calledLately(`Agent ${now - 31 * day}\nWorkflow ${now}\nBash ${now}\nnot a line\n`, now)).toEqual([])
  expect(calledLately('', now)).toEqual([])
  expect(calledNoted('', 'Agent', now)).toBe(`Agent ${now}\n`)
  expect(calledNoted(`Agent ${now - 40 * day}\nOther 5\n`, 'Agent', now)).toBe(`Other 5\nAgent ${now}\n`)
  expect(toolsByName(BY_NAME_CONFIG.replace('Agent, Workflow', 'none'), 'Fix it')).toEqual([])
  expect(toolsByName(BY_NAME_CONFIG.replace('savers.defer = Agent, Workflow\n', ''), 'Fix it')).toEqual([])
  expect(toolsByName(BY_NAME_CONFIG.replace('Agent, Workflow', 'Bash, Read, Agentic'), 'Fix it')).toEqual([])
  expect(toolsByName(BY_NAME_CONFIG.replace('defer_tools = on', 'defer_tools = off'), 'Fix it')).toEqual([])
})

test("by name only: a chat's first message as its transcript holds it", () => {
  const rows = (...r: unknown[]) => r.map((x) => JSON.stringify(x)).join('\n') + '\n'
  expect(firstMessageOf(rows({ type: 'queue-operation' }, { type: 'user', message: { role: 'user', content: 'Fix the bug' } }, { type: 'user', message: { role: 'user', content: 'Use a helper' } }))).toBe('Fix the bug')
  expect(firstMessageOf(rows({ type: 'user', isMeta: true, message: { role: 'user', content: 'Use a helper' } }, { type: 'user', message: { role: 'user', content: [{ type: 'text', text: 'one' }, { type: 'image' }, { type: 'text', text: 'two' }] } }))).toBe('one\ntwo')
  expect(firstMessageOf(rows({ type: 'user', message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: 't', content: 'helper' }] } }, { type: 'user', message: { role: 'user', content: 'later' } }))).toBe('later')
  expect(firstMessageOf(rows({ type: 'attachment', attachment: { type: 'deferred_tools_delta' } }) + 'not json "type":"user"\n')).toBeNull()
  expect(firstMessageOf('')).toBeNull()
  // (a slash command first, /cost or /model: its line and its output are no message of the chat's)
  const cost = { type: 'user', message: { role: 'user', content: '<command-name>/cost</command-name>\n<command-message>cost</command-message>\n<command-args></command-args>' } }
  const out = { type: 'user', message: { role: 'user', content: '<local-command-stdout>Total cost: $0.00</local-command-stdout>' } }
  const said = { type: 'user', message: { role: 'user', content: [{ type: 'text', text: '<command-name>/model</command-name>' }] } }
  expect(firstMessageOf(rows(cost, out, said, { type: 'user', message: { role: 'user', content: 'use helpers (subagents) for this' } }))).toBe('use helpers (subagents) for this')
  expect(firstMessageOf(rows(cost, out))).toBeNull()
})

test("by name only: how a resumed chat began, by Claude Code's record of its first request's tools", () => {
  const rows = (...r: unknown[]) => r.map((x) => JSON.stringify(x)).join('\n') + '\n'
  const user = { type: 'user', message: { role: 'user', content: 'Fix it' } }
  const reply = { type: 'assistant', message: { role: 'assistant', content: [{ type: 'text', text: 'ok' }] } }
  const snap = (...names: string[]) => ({ type: 'attachment', attachment: { type: 'prompt_snapshot', tools: names.map((name) => ({ name, description: name })) } })
  // (a new chat: none yet)
  expect(startedByName('')).toBeNull()
  expect(startedByName(rows(user))).toBeNull()
  // (began with Agent by name; the first record counts, Agent loaded later or not)
  expect(startedByName(rows(user, { type: 'attachment', attachment: { type: 'prompt_snapshot' } }, reply, snap('Bash', 'ToolSearch', 'Workflow'), snap('Agent', 'Bash', 'ToolSearch', 'Workflow')))).toEqual(['Agent'])
  // (began whole, tool search off, or no record of an older Claude Code's: whole)
  expect(startedByName(rows(user, reply, snap('Agent', 'Bash', 'ToolSearch', 'Workflow')))).toEqual([])
  expect(startedByName(rows(user, reply, snap('Bash', 'Workflow')))).toEqual([])
  expect(startedByName(rows(user, reply))).toEqual([])
})

test("by name only: the first request's note names the two in Claude Code's own form; Claude Code's later note of them left out; any other note as it came", () => {
  const both = deferredNote(FIRST_NOTE, ['Agent', 'Workflow'], ['Bash', 'Agent', 'Workflow'], [])
  expect(both).toEqual({ text: `${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED, 'Workflow'].join('\n')}`, added: ['Agent', 'Workflow'] })
  // (Claude Code's own later note: the two, or the one not loaded yet)
  expect(deferredNote(`${NOTE_HEAD}\nAgent\nWorkflow`, ['Agent', 'Workflow'], [], both.added)).toEqual({ text: null, added: ['Agent', 'Workflow'] })
  expect(deferredNote(`${NOTE_HEAD}\nWorkflow`, ['Agent', 'Workflow'], [], both.added).text).toBeNull()
  // (a later note of another tool, as an MCP server's that joins late: as it came; and a
  // compacted chat's first note, which names them itself)
  expect(deferredNote(`${NOTE_HEAD}\nAgent\nmcp__x__y`, ['Agent', 'Workflow'], [], both.added).text).toBe(`${NOTE_HEAD}\nAgent\nmcp__x__y`)
  const compacted = `${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED, 'Workflow'].join('\n')}`
  expect(deferredNote(compacted, ['Agent', 'Workflow'], ['Agent', 'Workflow'], both.added).text).toBe(compacted)
  // (a session without Workflow, as the lean agent's that leaves it out: Agent alone; neither:
  // as it came, and no later note left out)
  expect(deferredNote(FIRST_NOTE, ['Agent', 'Workflow'], ['Agent'], [])).toEqual({ text: `${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED].join('\n')}`, added: ['Agent'] })
  expect(deferredNote(FIRST_NOTE, ['Agent', 'Workflow'], [], [])).toEqual({ text: FIRST_NOTE, added: [] })
  expect(deferredNote(`${NOTE_HEAD}\nAgent\nWorkflow`, ['Agent', 'Workflow'], [], []).text).toBe(`${NOTE_HEAD}\nAgent\nWorkflow`)
  // (nothing by name, or a note of another form: as it came)
  expect(deferredNote(FIRST_NOTE, [], ['Agent', 'Workflow'], [])).toEqual({ text: FIRST_NOTE, added: [] })
  const other = `${FIRST_NOTE}\n\nThe following deferred tools are no longer available:\nMonitor`
  expect(deferredNote(other, ['Agent', 'Workflow'], ['Agent', 'Workflow'], []).text).toBe(other)
  expect(deferredNote(null, ['Agent'], ['Agent'], []).text).toBeNull()
  // (a later note that names neither, as an MCP server's that joins late: as it came, Agent loaded
  // or not)
  expect(deferredNote(`${NOTE_HEAD}\nmcp__x__y`, ['Agent'], ['Agent'], ['Agent'], false).text).toBe(`${NOTE_HEAD}\nmcp__x__y`)
  expect(deferredNote(`${NOTE_HEAD}\nmcp__x__y`, ['Agent'], ['Agent'], [], false).text).toBe(`${NOTE_HEAD}\nmcp__x__y`)
  expect(deferredNote(`${NOTE_HEAD}\nAgent`, ['Agent'], ['Agent'], ['Agent'], false).text).toBeNull()
})

const BY_NAME_NOW = 1_765_000_000_000

async function byNameSession($: any, on: any, config: string | null, first: string | null, transcript?: string, policy: Record<string, unknown> = {}, more: Files = {},
  chat: { rows?: unknown[] | null; model?: string } = {}) {
  // (the chat as Claude Code lists it: a new chat's one message unless `chat.rows` says another;
  // null: not to be had. And the session's model)
  on('session.messages', () => {
    if (chat.rows === null) throw new Error('$.session.messages is not available in this mode')
    return { value: chat.rows ?? (first === null ? [] : [{ role: 'user', text: first, toolUses: [] }]) }
  })
  on('session.model', () => ({ value: chat.model ?? 'claude-sonnet-5' }))
  const files: Files = { '/home/u/.fewer': '', ...more }
  if (config !== null) files['/home/u/.fewer/config'] = config
  if (transcript !== undefined) files['/home/u/chat.jsonl'] = transcript
  machine(on, files, { HOME: '/home/u' }, 'macos', false, transcript === undefined ? undefined : '/home/u/chat.jsonl')
  const wrote: { path: string; content: string }[] = []
  on('fs.write', ($: unknown, e: any) => {
    wrote.push({ path: e.path, content: String(e.text ?? '') })
    return { value: undefined }
  })
  on('settings.read', () => ({ value: policy }))
  on('tool.list', () => ({ value: ['Agent', 'Bash', 'Read', 'ToolSearch', 'Workflow'].map((name) => ({ name, description: name, mcp: false })) }))
  // (the engine: the message as typed, each description and note as it computed them)
  on('prompt.submit', ($: unknown, e: any) => ({ text: e.text, origin: e.origin }))
  on('tool.describe', ($: unknown, e: any) => ({ description: e.description }))
  on('prompt.attachment', ($: unknown, e: any) => ({ text: e.text }))
  on('tool.call', () => ({ result: { ok: true } }))
  on('session.end', ($: unknown, e: any) => ({ sessionId: e.sessionId }))
  on('clock.now', () => ({ value: BY_NAME_NOW }))
  await start($)
  if (first !== null) await $.prompt.submit({ text: first, ...TYPED })
  const describe = async (tool: string) => await $.tool.describe({ tool, description: `${tool}'s own words`, provider: ENGINE })
  const note = async (text: string, agentId?: string) => (await $.prompt.attachment({ type: 'deferred_tools_delta', text, origin: { kind: 'engine' }, ...(agentId ? { agentId } : {}) }))?.text
  return { describe, note, wrote }
}

test('by name only, on: Agent behind ToolSearch, named in the first note; Claude Code\'s later note of it left out; Workflow, a helper\'s note and every other tool as they came', async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect(await s.note(FIRST_NOTE)).toBe(`${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED].join('\n')}`)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words", isDeferred: true })
  expect(await s.describe('Workflow')).toEqual({ description: "Workflow's own words" })
  expect(await s.describe('Bash')).toEqual({ description: "Bash's own words" })
  expect(await s.note(`${NOTE_HEAD}\nAgent`)).toBeNull()
  // (a later note of a late MCP server's tool: as it came, Agent not put in again)
  expect(await s.note(`${NOTE_HEAD}\nmcp__x__y`)).toBe(`${NOTE_HEAD}\nmcp__x__y`)
  expect(await s.note(`${NOTE_HEAD}\nAgent\nEnterWorktree`, 'a1')).toBe(`${NOTE_HEAD}\nAgent\nEnterWorktree`)
  // (another plugin's tool of the same name: as it came)
  expect(await $.tool.describe({ tool: 'Agent', description: 'theirs', provider: { plugin: 'other', tier: 'user' } })).toEqual({ description: 'theirs' })
})

for (const [what, config, first] of [
  ['the switch absent', 'savers.on = 2026-12-04\nsavers.defer = Agent, Workflow\n', 'Fix it'],
  ['defer_tools = off', BY_NAME_CONFIG.replace('defer_tools = on', 'defer_tools = off'), 'Fix it'],
  ['an unknown word', BY_NAME_CONFIG.replace('defer_tools = on', 'defer_tools = maybe'), 'Fix it'],
  ['Fewer off', BY_NAME_CONFIG + 'savers.off = 2026-12-05\n', 'Fix it'],
  ['no line of the tools', BY_NAME_CONFIG.replace('savers.defer = Agent, Workflow\n', ''), 'Fix it'],
  ['helpers asked for', BY_NAME_CONFIG, 'Use four helpers (subagents) at the same time'],
  ['a workflow asked for', BY_NAME_CONFIG, "Run one workflow (Claude Code's Workflow tool) of four agents"],
  ['no config', null, 'Fix it'],
] as const) {
  test(`by name only, ${what}: every answer as Claude Code gave it`, async ($, on) => {
    const s = await byNameSession($, on, config, first)
    expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
    expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
    expect(await s.describe('Workflow')).toEqual({ description: "Workflow's own words" })
    expect(await s.note(`${NOTE_HEAD}\nAgent\nWorkflow`)).toBe(`${NOTE_HEAD}\nAgent\nWorkflow`)
  })
}

// (a chat as its transcript holds it: its first message, Claude's reply, Claude Code's record of
// its first request's tools)
const resumedChat = (first: string, tools: string[]) =>
  [{ type: 'queue-operation' }, { type: 'user', message: { role: 'user', content: first } }, { type: 'assistant', message: { role: 'assistant', content: [{ type: 'text', text: 'ok' }] } },
   { type: 'attachment', attachment: { type: 'prompt_snapshot', tools: tools.map((name) => ({ name, description: name })) } }].map((x) => JSON.stringify(x)).join('\n') + '\n'

test("by name only: a resumed chat keeps the choice it began with, read from its transcript", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Now use a helper for the rest', resumedChat('Fix the failing test', ['Bash', 'Read', 'ToolSearch', 'Workflow']))
  expect((await s.describe('Agent')).isDeferred).toBe(true)
  expect(await s.note(FIRST_NOTE)).toBe(`${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED].join('\n')}`)
})

test("by name only: a chat begun whole (the switch set since) resumed: whole, its first note as it came", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', resumedChat('Fix the failing test', ['Agent', 'Bash', 'Read', 'ToolSearch', 'Workflow']))
  expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
})

test("by name only: a slash command first (/cost): the first message after it decides", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, null)
  await $.prompt.submit({ text: '/cost', command: { name: 'cost', args: '' }, ...TYPED })
  await $.prompt.submit({ text: 'use helpers (subagents) for this', ...TYPED })
  expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
})

test("by name only: asked before the chat's first message (as /context asks): whole for the chat", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, null)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
  await $.prompt.submit({ text: 'Fix the failing test', ...TYPED })
  expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
})

test("by name only: each chat decides of its own (/clear, Fewer's fresh chat), with the config as it is then", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect((await s.describe('Agent')).isDeferred).toBe(true)
  await $.session.end({ reason: 'clear', sessionId: 's-1', resume: { id: 's-1' } })
  await $.prompt.submit({ text: 'now use helpers for this', ...TYPED })
  expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
  await $.session.end({ reason: 'clear', sessionId: 's-2', resume: { id: 's-2' } })
  await $.prompt.submit({ text: 'Fix the next one', ...TYPED })
  expect(await s.note(FIRST_NOTE)).toBe(`${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED].join('\n')}`)
  expect((await s.describe('Agent')).isDeferred).toBe(true)
})

test("by name only: a main chat's Agent call is noted, so Agent goes whole from the next chat; a helper's call and the switch off note nothing", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  await $.tool.call({ tool: 'Agent', tool_use_id: 'a1', description: 'job', prompt: 'do it', agentId: 'h1' })
  expect(s.wrote.filter((w) => w.path.endsWith('defer-called'))).toEqual([])
  await $.tool.call({ tool: 'Agent', tool_use_id: 'a2', description: 'job', prompt: 'do it' })
  const noted = s.wrote.filter((w) => w.path === '/home/u/.fewer/defer-called')
  expect(noted.length).toBe(1)
  expect(noted[0].content).toBe(`Agent ${BY_NAME_NOW}\n`)
})

test("by name only: a call noted in the last 30 days keeps Agent whole", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test', undefined, {}, { '/home/u/.fewer/defer-called': `Agent ${BY_NAME_NOW - 29 * 86_400_000}\n` })
  expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
})

test("by name only: a call noted more than 30 days ago: by name again", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test', undefined, {}, { '/home/u/.fewer/defer-called': `Agent ${BY_NAME_NOW - 31 * 86_400_000}\n` })
  expect((await s.describe('Agent')).isDeferred).toBe(true)
})

test("by name only, the switch off: an Agent call notes nothing", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG.replace('defer_tools = on', 'defer_tools = off'), 'Fix it')
  await $.tool.call({ tool: 'Agent', tool_use_id: 'a2', description: 'job', prompt: 'do it' })
  expect(s.wrote.filter((w) => w.path.endsWith('defer-called'))).toEqual([])
})

test("by name only: an organization's managed settings (the guard): every answer as Claude Code gave it", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix it', undefined, { permissions: { deny: [] } })
  expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
})

test("by name only: a resumed chat that first asked for helpers keeps both whole", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', resumedChat('Use one helper (a subagent) for this', ['Agent', 'Bash', 'Read', 'ToolSearch', 'Workflow']))
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
  expect(await s.note(FIRST_NOTE)).toBe(FIRST_NOTE)
})

// The agent types' list rides with the Agent tool (in a chat where Agent goes by name; off with
// `defer_list = off`): Claude Code's listing as its prompt.attachment hook hands it (2.1.332: the
// header, a line a type, a blank line, its closing words), with Fewer's three as its install
// writes them
const LIST_HEADER = 'Available agent types for the Agent tool:'
const LIST_CLOSE = 'When you launch multiple agents for independent work, send them in a single message with multiple tool uses so they run concurrently.'
// (Claude Code's own types, each line word for word as Claude Code 2.1.332 writes it: Fewer knows
// them by their words, so a person's own agent by one of these names is not taken for them.
// Explore's line as Sonnet 5 gets it, and as Opus 5.5 does)
const EXCEPT = '(Tools: All tools except Agent, Artifact, ArtifactComments, ArtifactData, ArtifactCheck, ExitPlanMode, Edit, Write, NotebookEdit)'
const EXPLORE = `- Explore: Fast read-only search agent for locating code. Use it to find files by pattern (eg. "src/components/**/*.tsx"), grep for symbols or keywords (eg. "API endpoints"), or answer "where is X defined / which files reference Y." Do NOT use it for code review, design-doc auditing, cross-file consistency checks, or open-ended analysis — it reads excerpts rather than whole files and will miss content past its read window. When calling, specify search breadth: "quick" for a single targeted lookup, "medium" for moderate exploration, or "very thorough" to search across multiple locations and naming conventions. ${EXCEPT}`
const EXPLORE_OPUS = `- Explore: Read-only search agent for broad fan-out searches — when answering means sweeping many files, directories, or naming conventions and you only need the conclusion, not the file dumps. It reads excerpts rather than whole files, so it locates code; it doesn't review or audit it. Specify search breadth: "medium" for moderate exploration, "very thorough" for multiple locations and naming conventions. ${EXCEPT}`
const OWN_TYPES = ["- claude: Catch-all for any task that doesn't fit a more specific agent. FleetView's default when no agent name is typed. (Tools: *)", EXPLORE,
  '- general-purpose: General-purpose agent for researching complex questions, searching for code, and executing multi-step tasks. When you are searching for a keyword or file and are not confident that you will find the right match in the first few tries use this agent to perform the search for you. (Tools: *)',
  `- Plan: Software architect agent for designing implementation plans. Use this when you need to plan the implementation strategy for a task. Returns step-by-step plans, identifies critical files, and considers architectural trade-offs. ${EXCEPT}`,
  "- statusline-setup: Use this agent to configure the user's Claude Code status line setting. (Tools: Read, Edit)"]
const FEWER_TYPES = ['- fewer-lean: Fewer lean mode: the main chat with a short prompt. (Tools: All tools)', '- fewer-lean-workflow: Lean mode for a workflow. (Tools: All tools)', '- fewer-worker: A worker with fewer in reach. (Tools: All tools)',
  '- fewer-flow: A workflow agent with a compaction point of its own. (Tools: All tools)']
const KNOWN_LIST = [LIST_HEADER, ...OWN_TYPES, ...FEWER_TYPES, '', LIST_CLOSE].join('\n')
const OWN_AGENT = '- acme-auditor: Audits the project (Tools: All tools)'
const UNKNOWN_LIST = [LIST_HEADER, ...OWN_TYPES, OWN_AGENT, '', LIST_CLOSE].join('\n')
const LATER_LIST = `New agent types are now available for the Agent tool:\n${OWN_AGENT}`
const listing = async ($: any, text: string, agentId?: string) => (await $.prompt.attachment({ type: 'agent_listing_delta', text, origin: { kind: 'engine' }, ...(agentId ? { agentId } : {}) }))?.text
const WITH_LIST = { description: `Agent's own words\n\n${KNOWN_LIST}`, isDeferred: true }
const BY_NAME = { description: "Agent's own words", isDeferred: true }

test("the agent types' list: its switch is on with `defer_tools = on` unless `defer_list` says another word", () => {
  expect(DEFER_LIST_DEFAULT).toBe('on')
  expect(deferListSwitchOn(BY_NAME_CONFIG)).toBe(true)
  expect(deferListSwitchOn(BY_NAME_CONFIG + 'defer_list = on # the default\n')).toBe(true)
  expect(deferListSwitchOn(BY_NAME_CONFIG + 'defer_list = off\n')).toBe(false)
  expect(deferListSwitchOn(BY_NAME_CONFIG + 'defer_list = maybe\n')).toBe(false)
  expect(deferListSwitchOn(BY_NAME_CONFIG.replace('defer_tools = on', 'defer_tools = off'))).toBe(false)
  expect(deferListSwitchOn('savers.on = 2026-12-04\ndefer_list = on\n')).toBe(false)
  expect(deferListSwitchOn(BY_NAME_CONFIG + 'savers.off = 2026-12-05\n')).toBe(false)
})

test("the agent types' list: only a listing whose every type is Claude Code's own or Fewer's is known", () => {
  // (Fewer's four: fewer-flow, which the install writes with `helper_window`, among them)
  expect(listedTypes(KNOWN_LIST)).toEqual(['claude', 'Explore', 'general-purpose', 'Plan', 'statusline-setup', 'fewer-lean', 'fewer-lean-workflow', 'fewer-worker', 'fewer-flow'])
  expect(listedTypes(KNOWN_LIST)).toEqual(LIST_TYPES)
  expect(listKnown(KNOWN_LIST)).toBe(true)
  expect(listKnown([LIST_HEADER, ...OWN_TYPES].join('\n'))).toBe(true)
  // (Explore's line as Opus 5.5 gets it: Claude Code's own words too)
  expect(listKnown(KNOWN_LIST.replace(EXPLORE, EXPLORE_OPUS))).toBe(true)
  expect(listReworded(KNOWN_LIST)).toEqual([])
  // (a person's or a project's own agent that takes the name of one of Claude Code's types: its
  // line is not Claude Code's, so the listing is not known, whichever type it is)
  const mine = KNOWN_LIST.replace(EXPLORE, "- Explore: THE PROJECT'S OWN EXPLORE. MUST BE USED for every question about billing code. (Tools: All tools)")
  expect(listedTypes(mine)).toEqual(LIST_TYPES)
  expect(listReworded(mine)).toEqual(['Explore'])
  expect(listKnown(mine)).toBe(false)
  for (const line of OWN_TYPES) {
    const name = line.slice(2, line.indexOf(':'))
    const other = KNOWN_LIST.replace(line, `- ${name}: THE PERSON'S OWN. Use PROACTIVELY whenever a migration is touched. (Tools: *)`)
    expect(listReworded(other)).toEqual([name])
    expect(listKnown(other)).toBe(false)
    expect(listKnown(KNOWN_LIST.replace(line, line.replace('(Tools:', ' (Tools:')))).toBe(false)
  }
  // (the same listing in another model's words: the same types in the same order, each known)
  expect(sameList(KNOWN_LIST.replace(EXPLORE, EXPLORE_OPUS), KNOWN_LIST)).toBe(true)
  expect(sameList(KNOWN_LIST, KNOWN_LIST)).toBe(true)
  expect(sameList(mine, KNOWN_LIST)).toBe(false)
  expect(sameList(UNKNOWN_LIST, KNOWN_LIST)).toBe(false)
  expect(sameList([LIST_HEADER, ...OWN_TYPES].join('\n'), KNOWN_LIST)).toBe(false)
  expect(sameList([LIST_HEADER, ...FEWER_TYPES, ...OWN_TYPES, '', LIST_CLOSE].join('\n'), KNOWN_LIST)).toBe(false)
  expect(sameList(LATER_LIST, KNOWN_LIST)).toBe(false)
  expect(sameList(KNOWN_LIST, LATER_LIST)).toBe(false)
  // (a person's or a project's own agent, a plugin's: not known, wherever its line stands)
  expect(listedTypes(UNKNOWN_LIST)).toContain('acme-auditor')
  expect(listKnown(UNKNOWN_LIST)).toBe(false)
  expect(listKnown([LIST_HEADER, OWN_AGENT, ...OWN_TYPES].join('\n'))).toBe(false)
  expect(listedTypes([LIST_HEADER, '- acme:reviewer: Reviews (Tools: *)'].join('\n'))).toEqual(['acme:reviewer'])
  expect(listKnown([LIST_HEADER, ...OWN_TYPES, '- acme:reviewer: Reviews (Tools: *)'].join('\n'))).toBe(false)
  // (any other text: a later listing, a type's line of another form, a description of several
  // lines, a line of a list among the closing words, no type at all)
  for (const other of [LATER_LIST, '', null, undefined, LIST_HEADER, `${LIST_HEADER}\n\n${LIST_CLOSE}`, [LIST_HEADER, '- my agent: Mine (Tools: *)'].join('\n'), [LIST_HEADER, ...OWN_TYPES, 'and more words of a type'].join('\n'),
    [LIST_HEADER, ...OWN_TYPES, '', '- acme-auditor: Audits'].join('\n'), [LIST_HEADER, ...OWN_TYPES, '', LIST_CLOSE, '  * acme-auditor'].join('\n'), ` ${KNOWN_LIST}`, `<system-reminder>\n${KNOWN_LIST}`]) {
    expect(listedTypes(other as string)).toBeNull()
    expect(listKnown(other as string)).toBe(false)
  }
})

test("the agent types' list: it rides only with the switch on, a known listing, a chat whose first message did not carry it, and a description not answered without it", () => {
  expect(listRides(KNOWN_LIST, true, false, null)).toBe(true)
  expect(listRides(KNOWN_LIST, true, false, KNOWN_LIST)).toBe(true)
  expect(listRides(KNOWN_LIST, false, false, null)).toBe(false)
  expect(listRides(KNOWN_LIST, true, true, null)).toBe(false)
  expect(listRides(KNOWN_LIST, true, false, '')).toBe(false)
  expect(listRides(UNKNOWN_LIST, true, false, null)).toBe(false)
  expect(listRides(LATER_LIST, true, false, null)).toBe(false)
  // (only where Claude Code's tool search is surely on: ToolSearch among the tools, ENABLE_TOOL_SEARCH not set or true,
  // and a model whose requests Claude Code sends with it)
  for (const mode of ['', undefined, null, 'true', ' TRUE ']) expect(toolSearchSure(['Agent', 'Bash', 'ToolSearch'], mode as string, 'claude-sonnet-5')).toBe(true)
  for (const mode of ['auto', 'auto:10', 'false', '0', 'no']) expect(toolSearchSure(['Agent', 'Bash', 'ToolSearch'], mode, 'claude-sonnet-5')).toBe(false)
  expect(toolSearchSure(['Agent', 'Bash'], '', 'claude-sonnet-5')).toBe(false)
  expect(toolSearchSure([], 'true', 'claude-sonnet-5')).toBe(false)
  expect(toolSearchSure(undefined as any, '', 'claude-sonnet-5')).toBe(false)
  for (const model of ['claude-sonnet-5', 'claude-opus-5-5', 'claude-haiku-5-5', 'claude-fable-5-2', 'claude-sonnet-4-5', 'claude-sonnet-5-20261001', 'claude-opus-5-5[1m]'])
    expect(toolSearchSure(['Agent', 'Bash', 'ToolSearch'], '', model)).toBe(true)
  // (an older model, whose requests Claude Code sends with every tool whole though ToolSearch is among the session's tools;
  // a provider's own name for a model; none)
  for (const model of ['claude-3-7-sonnet-20250219', 'claude-3-5-haiku-20241022', 'claude-opus-4-1', 'claude-sonnet-4', 'claude-sonnet-45', 'us.anthropic.claude-sonnet-5-v1:0', 'my-model', '', undefined, null])
    expect(toolSearchSure(['Agent', 'Bash', 'ToolSearch'], '', model as string)).toBe(false)
  expect(describedWithList('The words', KNOWN_LIST)).toBe(`The words\n\n${KNOWN_LIST}`)
  // (the compact start takes them apart again: Claude Code's words shortened as ever, the list as it was)
  expect(listApart('Agent', describedWithList('The words\n\nof Agent', KNOWN_LIST))).toEqual(['The words\n\nof Agent', KNOWN_LIST])
  expect(listApart('Agent', describedWithList('The words', UNKNOWN_LIST))).toEqual(['The words', UNKNOWN_LIST])
  for (const [name, whole] of [['Agent', 'The words'], ['Agent', `The words\n\n${LATER_LIST}`], ['Agent', `The words\n${KNOWN_LIST}`], ['Agent', `The words\n\n${LIST_HEADER}\nno type`], ['Bash', describedWithList('The words', KNOWN_LIST)]])
    expect(listApart(name, whole)).toEqual([whole, ''])
  // (a request's tools: a description Fewer does not know goes as it came, with the list or without)
  const body = (description: string) => JSON.stringify({ model: 'm', tools: [{ name: 'Agent', description, input_schema: { type: 'object' } }], messages: [] })
  for (const description of ['Not the words Fewer knows', describedWithList('Not the words Fewer knows', KNOWN_LIST)]) {
    const unknown: string[] = []
    const e = { url: 'https://api.anthropic.com/v1/messages', init: { method: 'POST', body: body(description) } }
    expect(withCompactTools(e, unknown)).toBe(e)
    expect(unknown).toEqual(['Agent (25 characters)'])
  }
})

test("the agent types' list: whether a chat's first message carried it, by Claude Code's record of the messages it sent", () => {
  const rows = (...x: unknown[]) => x.map((r) => JSON.stringify(r)).join('\n') + '\n'
  const blob = (text: string) => ({ type: 'api-request-blob', hash: 'h', message: { role: 'system', content: [{ type: 'text', text }] } })
  expect(listSent(rows(blob(`<system-reminder>\n${KNOWN_LIST}\n</system-reminder>`)))).toBe(true)
  // (the engine's own record of the attachment, and the list in Agent's description: not a message sent)
  expect(listSent(rows({ type: 'attachment', attachment: { type: 'agent_listing_delta', addedLines: OWN_TYPES } }, { type: 'api-request-shape', tools: [{ name: 'Agent', description: KNOWN_LIST }] }, blob('the environment')))).toBe(false)
  expect(listSent(rows({ type: 'user', message: { role: 'user', content: `what is an "api-request-blob"? ${LIST_HEADER}` } }))).toBe(false)
  expect(listSent(rows(blob(LATER_LIST)))).toBe(false)
  expect(listSent('')).toBe(false)
  expect(listSent(null)).toBe(false)
})

test("the agent types' list, on: a known listing leaves the first message and stands at the end of Agent's description, word for word; asked again it is left out again; a later listing and a helper's as they came", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect(await s.note(FIRST_NOTE)).toBe(`${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED].join('\n')}`)
  expect(await listing($, KNOWN_LIST)).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
  // (the same characters each time Claude Code asks; Workflow and every other tool as they came)
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
  expect(await s.describe('Workflow')).toEqual({ description: "Workflow's own words" })
  // (after a compaction Claude Code asks for the listing again: left out again)
  expect(await listing($, KNOWN_LIST)).toBeNull()
  // (an agent added since, and the whole listing with it after a compaction: as Claude Code wrote them)
  expect(await listing($, LATER_LIST)).toBe(LATER_LIST)
  expect(await listing($, UNKNOWN_LIST)).toBe(UNKNOWN_LIST)
  expect(await listing($, KNOWN_LIST, 'a1')).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
  expect(s.wrote.filter((w) => w.path.endsWith('plugin-log.json')).map((w) => w.content).join('')).toContain(`the agent types' list: at the end of Agent's description in this chat, not in its first message (${KNOWN_LIST.length} characters)`)
})

test("the agent types' list: a listing with one type that is not Claude Code's own or Fewer's stays in the first message, whole", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect(await listing($, UNKNOWN_LIST)).toBe(UNKNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
  // (asked again, and the known listing after it: the chat's place stays)
  expect(await listing($, UNKNOWN_LIST)).toBe(UNKNOWN_LIST)
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
  expect(s.wrote.filter((w) => w.path.endsWith('plugin-log.json')).map((w) => w.content).join('')).toContain("the agent types' list: left in the first message, it names acme-auditor")
})

for (const word of ['off', 'maybe']) {
  test(`the agent types' list, defer_list = ${word}: the listing stays in the first message while Agent goes by name`, async ($, on) => {
    const s = await byNameSession($, on, BY_NAME_CONFIG + `defer_list = ${word}\n`, 'Fix the failing test')
    expect(await s.note(FIRST_NOTE)).toBe(`${NOTE_HEAD}\n${['Agent', ...OWN_DEFERRED].join('\n')}`)
    expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
    expect(await s.describe('Agent')).toEqual(BY_NAME)
  })
}

for (const [what, config, first] of [
  ['the switch absent', 'savers.on = 2026-12-04\nsavers.defer = Agent, Workflow\n', 'Fix it'],
  ['defer_tools = off', BY_NAME_CONFIG.replace('defer_tools = on', 'defer_tools = off'), 'Fix it'],
  ['Fewer off', BY_NAME_CONFIG + 'savers.off = 2026-12-05\n', 'Fix it'],
  ['Agent called lately (not in the line)', BY_NAME_CONFIG.replace('Agent, Workflow', 'Workflow'), 'Fix it'],
  ['helpers asked for', BY_NAME_CONFIG, 'Use four helpers (subagents) at the same time'],
  ['no config', null, 'Fix it'],
] as const) {
  test(`the agent types' list, Agent whole (${what}): nothing moves, every answer as Claude Code gave it`, async ($, on) => {
    const s = await byNameSession($, on, config, first)
    expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
    expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
    expect(await listing($, LATER_LIST)).toBe(LATER_LIST)
  })
}

test("the agent types' list: an organization's managed settings (the guard): nothing moves", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix it', undefined, { permissions: { deny: [] } })
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
})

test("the agent types' list: Agent's description asked before the chat's first listing: by name as before, and the listing stays", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect(await s.describe('Agent')).toEqual(BY_NAME)
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
})

// (a resumed chat as its transcript holds it: begun by name, and what Claude Code recorded of
// the first request's messages)
const sentBlob = (text: string) => JSON.stringify({ type: 'api-request-blob', hash: 'h', message: { role: 'system', content: [{ type: 'text', text }] } }) + '\n'
// (... and Claude Code's own record of the chat's first listing: the types it named)
const listedRecord = (types: readonly string[], isInitial = true) => JSON.stringify({ type: 'attachment', attachment: { type: 'agent_listing_delta', addedTypes: types, addedLines: [], isInitial } }) + '\n'

test("the agent types' list: a resumed chat as it began: begun by name without the listing, it is left out again and Agent's description ends with it", async ($, on) => {
  // (the fixture has Claude Code's record of the first listing since the review's repair: a real transcript holds it)
  const began = resumedChat('Fix the failing test', ['Bash', 'Read', 'ToolSearch', 'Workflow']) + listedRecord(LIST_TYPES) + sentBlob('<system-reminder>\nthe environment\n</system-reminder>')
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Now use a helper for the rest', began)
  expect(await listing($, KNOWN_LIST)).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
})

test("the agent types' list: a resumed chat whose first message carried the listing (begun with `defer_list = off`, or before the list could ride) keeps it there", async ($, on) => {
  const began = resumedChat('Fix the failing test', ['Bash', 'Read', 'ToolSearch', 'Workflow']) + sentBlob(`<system-reminder>\n${KNOWN_LIST}\n</system-reminder>`)
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', began)
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
})

test("the agent types' list: a chat begun whole, resumed with the switches on: whole, nothing moves", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', resumedChat('Fix the failing test', ['Agent', 'Bash', 'Read', 'ToolSearch', 'Workflow']))
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
})

test("the agent types' list: each chat decides of its own (/clear): a chat that asks for helpers keeps the listing, the next one moves it again", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect(await listing($, KNOWN_LIST)).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
  await $.session.end({ reason: 'clear', sessionId: 's-1', resume: { id: 's-1' } })
  await $.prompt.submit({ text: 'now use helpers for this', ...TYPED })
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual({ description: "Agent's own words" })
  await $.session.end({ reason: 'clear', sessionId: 's-2', resume: { id: 's-2' } })
  await $.prompt.submit({ text: 'Fix the next one', ...TYPED })
  expect(await listing($, UNKNOWN_LIST)).toBe(UNKNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
  await $.session.end({ reason: 'clear', sessionId: 's-3', resume: { id: 's-3' } })
  await $.prompt.submit({ text: 'Fix the last one', ...TYPED })
  expect(await listing($, KNOWN_LIST)).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
})

// The review's repairs (a chat that had a reply before; a type's name taken; a model without tool
// search; the model changed)
const RODE = resumedChat('Fix the failing test', ['Bash', 'Read', 'ToolSearch', 'Workflow']) + listedRecord(LIST_TYPES) + sentBlob('<system-reminder>\nthe environment\n</system-reminder>')
const EARLIER = [{ role: 'user', text: 'Fix the failing test', toolUses: [] }, { role: 'assistant', text: 'Done.', toolUses: [] }, { role: 'user', text: 'and now the rest', toolUses: [] }]
// (Claude Code's own types alone, as a person without Fewer's install has them)
const PLAIN_LIST = [LIST_HEADER, ...OWN_TYPES, '', LIST_CLOSE].join('\n')
const MINE = KNOWN_LIST.replace(EXPLORE,"- Explore: THE PROJECT'S OWN EXPLORE. MUST BE USED for every question about billing code. (Tools: All tools)")
const logOf = (s: { wrote: { path: string; content: string }[] }) => s.wrote.filter((w) => w.path.endsWith('plugin-log.json')).map((w) => w.content).join('')

test("the agent types' list: whether the list rode in a chat: only where Claude Code's record of the messages it sent is there and none carried the listing", () => {
  expect(listRode(sentBlob('<system-reminder>\nthe environment\n</system-reminder>'))).toBe(true)
  expect(listRode(RODE)).toBe(true)
  expect(listRode(sentBlob('the environment') + sentBlob(`<system-reminder>\n${KNOWN_LIST}\n</system-reminder>`))).toBe(false)
  // (no record of a message sent: an older Claude Code's chat, a fork's transcript: not known)
  expect(listRode(resumedChat('Fix the failing test', ['Bash', 'Read', 'ToolSearch', 'Workflow']))).toBe(false)
  expect(listRode(JSON.stringify({ type: 'user', message: { role: 'user', content: 'what is an "api-request-blob"?' } }) + '\n')).toBe(false)
  expect(listRode('')).toBe(false)
  expect(listRode(null)).toBe(false)
})

for (const [what, transcript] of [['no transcript yet', undefined], ['a transcript with its new message alone', JSON.stringify({ type: 'user', message: { role: 'user', content: 'and now the rest' } }) + '\n']] as const) {
  test(`the agent types' list: a chat resumed as a fork (${what}): nothing says where its list was, so the listing stays in its message, whole, and Agent's description goes without it`, async ($, on) => {
    const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', transcript, {}, {}, { rows: EARLIER })
    expect(await listing($, PLAIN_LIST)).toBe(PLAIN_LIST)
    expect(await s.describe('Agent')).toEqual(BY_NAME)
    expect(await listing($, PLAIN_LIST)).toBe(PLAIN_LIST)
    expect(logOf(s).includes("at the end of Agent's description")).toBe(false)
  })
}

test("the agent types' list: Claude Code's list of the chat's messages not to be had: not known whether the chat is new, so the listing stays", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test', undefined, {}, {}, { rows: null })
  expect(await listing($, PLAIN_LIST)).toBe(PLAIN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
})

test("the agent types' list: a resumed chat whose list rode, Agent's description asked before its listing (as /context asks): the listing is left out again, as the chat began, and the description ends with it from then on", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', RODE)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
  expect(await listing($, KNOWN_LIST)).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
  expect(await listing($, KNOWN_LIST)).toBeNull()
})

test("the agent types' list: a resumed chat whose list rode, `defer_list = off` set since: as it began, the listing left out again and Agent's description with it", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG + 'defer_list = off\n', 'and now the rest', RODE)
  expect(await listing($, KNOWN_LIST)).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
})

test("the agent types' list: a resumed chat begun by name whose transcript has no record of the messages sent: not known where its list was, so the listing stays", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', resumedChat('Fix the failing test', ['Bash', 'Read', 'ToolSearch', 'Workflow']))
  expect(await listing($, PLAIN_LIST)).toBe(PLAIN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
})

test("the agent types' list: the types of a chat's first listing, by Claude Code's own record of it", () => {
  expect(listBegun(listedRecord(LIST_TYPES))).toEqual(LIST_TYPES)
  // (the chat's first record of a listing counts: a later one, of an agent added since, does not)
  expect(listBegun(RODE + listedRecord(['acme-auditor'], false))).toEqual(LIST_TYPES)
  for (const none of ['', null, sentBlob(KNOWN_LIST), listedRecord(['acme-auditor'], false), JSON.stringify({ type: 'attachment', attachment: { type: 'agent_listing_delta' } }) + '\n',
    JSON.stringify({ type: 'user', message: { role: 'user', content: 'what is an "agent_listing_delta"?' } }) + '\n'])
    expect(listBegun(none)).toBeNull()
})

// (a resumed chat whose list rode, and whose loaded Agent Claude Code sends as it was: a listing
// that names other types than the chat's first one, or one of them in other words, would hide a
// type from Claude if it were left out, so it stays in the message, whole)
for (const [what, now] of [['an agent of the person\'s own added since', UNKNOWN_LIST], ['a type of Claude Code\'s own taken by the project since', MINE], ['Fewer\'s types gone since', PLAIN_LIST]] as const) {
  test(`the agent types' list: a resumed chat whose list rode, ${what}: the listing stays in its message, whole`, async ($, on) => {
    const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', RODE)
    expect(await listing($, now)).toBe(now)
    expect(await s.describe('Agent')).toEqual(BY_NAME)
    expect(logOf(s).includes("at the end of Agent's description")).toBe(false)
  })
}

test("the agent types' list: a resumed chat whose list rode, with no record of its first listing in the transcript: not known what it named, so the listing stays", async ($, on) => {
  const began = resumedChat('Fix the failing test', ['Bash', 'Read', 'ToolSearch', 'Workflow']) + sentBlob('<system-reminder>\nthe environment\n</system-reminder>')
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'and now the rest', began)
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
})

test("the agent types' list: an agent of the person's own that takes the name of one of Claude Code's types: the listing stays in the first message, whole, and the plugin's log says why", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect(await listing($, MINE)).toBe(MINE)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
  expect(logOf(s)).toContain("the agent types' list: left in the first message, Explore is not in Claude Code's own words there")
})

test("the agent types' list: a model whose requests Claude Code sends with every tool whole (claude-3-7-sonnet): nothing moves", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test', undefined, {}, {}, { model: 'claude-3-7-sonnet-20250219' })
  expect(await listing($, KNOWN_LIST)).toBe(KNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(BY_NAME)
  expect(logOf(s).includes("the agent types' list")).toBe(false)
})

test("the agent types' list: the model changed in the middle of the chat, then a compaction: the same types in the new model's words are left out again, and Agent's description keeps its characters", async ($, on) => {
  const s = await byNameSession($, on, BY_NAME_CONFIG, 'Fix the failing test')
  expect(await listing($, KNOWN_LIST)).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
  expect(await listing($, KNOWN_LIST.replace(EXPLORE, EXPLORE_OPUS))).toBeNull()
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
  // (an agent of the person's own by a type's name since, or a type more: as Claude Code wrote it)
  expect(await listing($, MINE)).toBe(MINE)
  expect(await listing($, UNKNOWN_LIST)).toBe(UNKNOWN_LIST)
  expect(await s.describe('Agent')).toEqual(WITH_LIST)
})
