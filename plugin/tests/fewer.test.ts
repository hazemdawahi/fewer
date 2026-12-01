import { expect, mock, test } from 'claude-code/testing'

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
function machine(on: any, files: Files, env: Record<string, string>, platform = 'macos', isHosted = false) {
  mock.env(on, env)
  on('session.info', () => ({ value: { platform, isHosted } }))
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

// ------------------------------------------------------------------ /fewer-install

// What the install does on the made-up machine: puts Fewer in and turns it on ('ok'); downloads
// nothing and ends with 0, as `curl | sh` does with no network or no curl ('nothing'); stops with
// 1 before putting anything in ('stopped'); puts the program in but stops at the setup, Claude
// Code's `claude` not on PATH ('noclaude')
type Outcome = 'ok' | 'nothing' | 'stopped' | 'noclaude'
const PRINTED: Record<Outcome, { exitCode: number; stdout: string; stderr: string }> = {
  ok: { exitCode: 0, stdout: 'Installed fewer 1.2.8 and fewer-pack in ~/.local/bin.\n✓ Fewer is on.\n', stderr: '' },
  nothing: { exitCode: 0, stdout: '', stderr: 'curl: (6) Could not resolve host: github.com\n' },
  stopped: { exitCode: 1, stdout: '', stderr: 'install: could not download\n' },
  noclaude: {
    exitCode: 1,
    stdout: "Installed fewer 1.2.8 and fewer-pack in ~/.local/bin.\nClaude Code's `claude` was not found on PATH: install Claude Code first, or set FEWER_CLAUDE_BIN to the claude program. When Claude Code is installed, run fewer install again.\n",
    stderr: '',
  },
}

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
  expect(answer.text).toContain("Fewer's program is installed (fewer 1.2.8), but Fewer is not set up in Claude Code yet. Its setup needs Claude Code's `claude` command on your PATH")
  expect(answer.text).toContain('To set it up, open a new terminal and run:\n  fewer install')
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
