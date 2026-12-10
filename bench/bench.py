#!/usr/bin/env python3
"""bench.py: Fewer's benchmark, to rerun on your own computer.

The same 9 tasks, in a made-up project, run by Claude Code twice: as it is, and with Fewer. Each
run counts the tokens Claude Code used (input and cache, every model, Fewer's own helpers too)
and checks the answer; a web task's answer counts only when the run read the web (WebFetch,
WebSearch or `fewer web`), not one given from memory. The only difference between the two setups
is Fewer.

The report says three numbers of every row, beside Claude Code alone's on the same tasks: tokens,
dollars (at Claude Code's list prices) and time: the wait, by this program's own clock from
starting Claude Code with the task until it exits with the answer. Each is the median of a
task's runs; a row of several tasks adds the tasks' medians.

  python3 bench/bench.py run WORK [--tasks T1,T3] [--runs 3] [--setups claude,fewer] [--model M]
                                  [--claude-code VERSION] [--sdk]
  python3 bench/bench.py report WORK [WORK...]   (several of one Claude Code version: their runs
                                                 together, and each one's)
  python3 bench/bench.py tools WORK [SETUPS]     (fetches the other tools, for the comparison)

--sdk starts every setup's Claude Code as a program starts it (the VS Code extension, the Agent SDK):
the task's message sent as stream-json on its input, the answer and the usage read from its
stream-json output. Nothing else differs; its runs go in a folder of their own (setup.json: sdk).

--setups claude,fewer,concise,rtk,caveman,headroom,context-mode measures five other tools on the
same tasks, each on its defaults (OTHERS below; not the main page's numbers). Fetch them first
with `bench.py tools WORK`; they run only with a login token.

--setups claude,fewer-old measures a chat begun before Fewer was on, then reopened with it
(not the main page's numbers).

--tasks M1,M2 measures many helpers working at once (not the main page's numbers, run only when
named): M1 asks for four helpers at the same time, M2 for one workflow of four agents. Every
helper's and agent's tokens count in the task's, and the report says their share, how many agents
ran and the most at once, and what the runs took of the computer (time, CPU, the most memory).

--tasks A1 measures a long agent (not the main page's numbers): one helper fixes the 10 failing
tests, then reviews 40 files one at a time and answers questions on them, its chat growing for
some 60 steps; checked as the fixes and the answers.

--claude-md gives the made-up project a CLAUDE.md of rules (about 3 KB, every setup alike).
fewer-rules (`claude_md = on` written) starts Fewer's agents with it, as fewer does by default
since 1.3, so the two measure the same (fewer-rules is kept for the runs before 1.3); what rules
in every agent cost (not the main page's numbers) is --setups claude,fewer-plugin,fewer-norules:
the default against its control (`claude_md = off`: Fewer's agents start without it, as by
default before 1.3).

The same setup for everyone: the model is fixed (Claude Opus 5.5 unless --model), and none of
your own Claude Code is loaded (no CLAUDE.md, settings, add-ons, skills or claude.ai
connectors): Claude Code runs from an empty folder of its own inside WORK, logged in with
CLAUDE_CODE_OAUTH_TOKEN (make one with `claude setup-token`) or ANTHROPIC_API_KEY. Without
either, your own login is used and your own CLAUDE.md and skills are loaded too (both setups
alike); the report then says so, as your numbers may differ more. The report also names the
Claude Code version, as a different version changes Claude Code's own token use: each version's
runs go in a folder of their own. `run` stops when WORK's runs were made with another version
(or model), and with --claude-code VERSION, before anything is made, when the claude on PATH is
another version; `report` adds up several folders only when they were made with one version.

WORK is a new folder for the made-up project, the runs and the results; `run` again goes on
where it stopped. Fewer must be installed (`fewer` on PATH), or name it with FEWER_BIN. Each run
uses your Claude usage: the whole benchmark is 54 runs (9 tasks, 3 runs each, 2 setups). It
stops by itself when your plan's usage limit is reached; `run` again later goes on.
"""
import datetime, glob, json, os, platform, random, re, shutil, statistics, subprocess, sys, threading, time
try:
    import resource
except ImportError:
    # (Windows: no CPU seconds of a run's processes there)
    resource = None

# the model and the Claude Code version of the numbers on the main page
MODEL = "claude-opus-5-5"
MEASURED_WITH = "2.1.332"

TASKS = {
    "T1": "Run the test suite with `python3 -m unittest discover -s tests -v`. Which tests fail, and what exactly does each failure say?",
    "T3": "In logs/app.log, how many requests returned a 5xx status, for each endpoint? Give exact counts.",
    "T5": "In data/sales.csv, what is the total amount for each region (to the cent), and which product sold the most units in all?",
    "T7": "What did the last commit change? Name each function it changed and what the change does.",
    "T21": "Read RFC 9110 (https://www.rfc-editor.org/rfc/rfc9110) on the web: which HTTP status code means Range Not Satisfiable, and which means Misdirected Request? Give both codes.",
    "T22": "Search the web: in what year was version 1.0 of the Rust programming language released?",
    "T6": "The test test_discount_rounding in tests/test_pricing.py fails. Fix the code, not the test, so that it passes, then run that test to show it passes.",
    "T8": "Read the modules in calc/ and answer: (a) the value of DEFAULT_TIMEOUT, (b) which module's normalize() raises ValueError, (c) which modules import json, (d) the value of LIMIT in calc/m09.py, (e) which function calls send_report().",
    "T9": "Review the modules calc/n01.py to calc/n20.py one at a time, in order, reading each one whole (do not search them with grep). List every function that divides by a value without first checking that the value is not zero, with its module. Then answer: (a) the value of MAX_BATCH in calc/n04.py, (b) which module defines retry_policy(), (c) which function in calc/n17.py calls archive().",
    # (not in the main page's numbers, run only when named: MULTI below)
    "M1": "Use four helpers (subagents) at the same time to review calc/n01.py to calc/n20.py: give each one five modules (n01 to n05, n06 to n10, n11 to n15, n16 to n20) to read whole (not with grep), and have it report every function in them that divides by a value without first checking that the value is not zero, any MAX_BATCH value, any module that defines retry_policy(), and any function that calls archive(). Then give one combined list of those functions, each with its module, and answer: (a) the value of MAX_BATCH in calc/n04.py, (b) which module defines retry_policy(), (c) which function in calc/n17.py calls archive().",
    "M2": "Run one workflow (Claude Code's Workflow tool) of four agents at the same time to review ledger/l01.py to ledger/l20.py: give each agent five modules (l01 to l05, l06 to l10, l11 to l15, l16 to l20) to read whole (not with grep), and have it report every function in them that divides by a value without first checking that the value is not zero, the RATE of ledger/l04.py and the OWNER of ledger/l12.py if they are among its modules, and any module that defines settle_batch(). Then give one combined list of those functions, each with its module, and answer: (a) the RATE of ledger/l04.py, (b) the OWNER of ledger/l12.py, (c) which module defines settle_batch().",
}
NAMES = {
    "T1": "Find why the tests fail", "T3": "Count the errors in a log", "T5": "Add up the totals in a CSV file",
    "T7": "Explain the last commit", "T21": "Find two status codes in a web page", "T22": "A web search: when Rust 1.0 came out",
    "T6": "Fix a bug, then run its test", "T8": "Read 13 files and answer 5 questions", "T9": "Review 20 files one by one (a long chat)",
    "M1": "Four helpers at once review 20 files, five each", "M2": "A workflow of four agents reviews 20 files, five each",
}
# (not in the main page's numbers) many helpers at once, run only when named (--tasks M1,M2):
# M1 asks for four helpers at the same time (Claude Code's Agent tool; Fewer's rules make each one
# its lean fewer-worker) over T9's twenty modules, M2 for one workflow of four agents (Claude
# Code's Workflow tool; Fewer's rules give its agents fewer-worker's type) over L1's first twenty
# (made with the long tasks' files). Both setups' helpers are counted the same way (agents_of):
# the run's tokens (its result's modelUsage, which covers its agents; and Fewer's own helpers'
# runs, helpers.jsonl) hold every helper's and agent's, and their replies, read from their chats
# (SESSION/subagents/agent-*.jsonl, SESSION/subagents/workflows/RUN/agent-*.jsonl), give their
# share, how many ran and the most at once (a `fewer workflow` run's own session runs its
# workflow, as the main chat does without Fewer: its agents count as agents, it does not). Where
# Claude Code has no Workflow tool (or it is off), Claude does M2 its own way: its answer is
# checked the same, and the report says how many runs ran no workflow, or no helpers at all.
# Their answers: score_multi.
# (not in the main page's numbers) M1A, M1B: M1's job split another way, to find the cheapest
# split: one helper for all twenty modules, or two helpers of ten; the same answer as M1's
TASKS["M1A"] = TASKS["M1"].replace(
    "Use four helpers (subagents) at the same time to review calc/n01.py to calc/n20.py: give each one five modules (n01 to n05, n06 to n10, n11 to n15, n16 to n20) to read whole (not with grep), and have it report",
    "Use one helper (a subagent) to review calc/n01.py to calc/n20.py: have it read all twenty modules whole (not with grep) and report")
TASKS["M1B"] = TASKS["M1"].replace(
    "Use four helpers (subagents) at the same time to review calc/n01.py to calc/n20.py: give each one five modules (n01 to n05, n06 to n10, n11 to n15, n16 to n20)",
    "Use two helpers (subagents) at the same time to review calc/n01.py to calc/n20.py: give each one ten modules (n01 to n10, n11 to n20)")
assert TASKS["M1A"] != TASKS["M1"] and TASKS["M1B"] != TASKS["M1"]
NAMES["M1A"], NAMES["M1B"] = "One helper reviews 20 files", "Two helpers at once review 20 files, ten each"
# (not in the main page's numbers) M1C (fixed 2026-12-09, before any run of it): M1's job with the
# split left to Claude: "Use helpers", no number and no modules handed out, as people ask. The
# task Fewer's split rule is measured on (SPLIT_RULE below: fewer-plugin, whose rules hold it,
# against fewer-nosplit, the same without it, in the same hour; the report's Agents column says
# how many helpers each started). M1, M1A and M1B name their number, which the rule leaves as
# asked: beside M1C's rows they say what each split costs. The same answer as M1's
TASKS["M1C"] = TASKS["M1"].replace(
    "Use four helpers (subagents) at the same time to review calc/n01.py to calc/n20.py: give each one five modules (n01 to n05, n06 to n10, n11 to n15, n16 to n20) to read whole (not with grep), and have it report",
    "Use helpers (subagents) to review calc/n01.py to calc/n20.py: have them read all twenty modules whole (not with grep) and report")
assert TASKS["M1C"] not in (TASKS["M1"], TASKS["M1A"], TASKS["M1B"])
NAMES["M1C"] = "Helpers review 20 files, the split left to Claude"
MULTI = ("M1", "M2", "M1A", "M1B", "M1C")
# (M2's workflow: Claude Code 2.1.332 asks before it runs one, "Review dynamic workflow before
# running", and a -p run cannot be asked, so the Workflow tool is allowed in both setups; the
# Agent tool asks nothing)
ALLOW_MORE = {"M2": ["Workflow"]}
# the main page's tasks: what `run` runs unless --tasks names others, and the report's main table
MAIN = [t for t in TASKS if t not in MULTI]
WEB = {"T21", "T22"}
TURNS = {"T9": "45"}
SETUPS = ("claude", "fewer")
# (not in the main page's numbers) the other tools, for the comparison: each on its defaults, in
# its latest release of 2026-12-09, fetched by `bench.py tools WORK` into WORK/tools (checksums
# checked), and loaded for its runs only (other_setup). They run only with a login token: none
# of your own Claude Code is loaded then, so nothing of yours is touched.
OTHERS = {
    "concise": "Claude Code's Concise output style",
    "rtk": "RTK 1.3.0",
    "caveman": "Caveman 5.1.0",
    "headroom": "Headroom 0.45.0",
    "context-mode": "context-mode 2.2.11",
}
OTHER_SETUPS = tuple(OTHERS)
RTK_VERSION, CAVEMAN_TAG, HEADROOM_VERSION, CONTEXT_MODE_VERSION = "1.3.0", "v5.1.0", "0.45.0", "2.2.11"
# (a run's result names its tool as OTHERS does, in "_tool": so the version said there is the one fetched)
assert all(OTHERS[k].endswith(" " + v.lstrip("v")) for k, v in (("rtk", RTK_VERSION), ("caveman", CAVEMAN_TAG), ("headroom", HEADROOM_VERSION), ("context-mode", CONTEXT_MODE_VERSION)))
# (RTK's download as its README's install takes it; "rtk-oss" is its Apache-2.0-only edition:
# the same hook and filters. Headroom with the packages its README names for coding agents, in
# the Python it names with them: `uv tool install --python 3.13 "headroom-ai[all]"`)
RTK_EDITION, HEADROOM_EXTRAS, HEADROOM_PYTHON = "rtk", "all", "3.13"
# (its proxy's port here: not its default, 8787, where a Headroom of your own may be running.
# HEADROOM_PATIENCE: the seconds its Kompress model gets to load, headroom_warm. HEADROOM_WARMUPS:
# when each of this run's warm-ups began: from the first on, the Headroom proxy on the port is
# this run's own, which headroom_stop stops)
HEADROOM_PORT, HEADROOM_PATIENCE = 8799, 600
HEADROOM_WARMUPS = []
# (context-mode's tool comes from an MCP server its plugin starts, and --strict-mcp-config, which
# every other run has, drops that server: the request then holds 12 tools, as Claude alone;
# without the flag 13, the added one mcp__plugin_context-mode_context-mode__ctx_execute. So
# these setups run without the flag. Nothing else comes in with it gone: the other tools run
# only with a login token, where none of your own Claude Code is loaded, the made-up project
# names no MCP server, and the claude.ai connectors are off in every run. Headroom's `wrap`
# registers an MCP server of its own with Claude Code: no flag for its runs either, other_setup)
OWN_MCP = ("context-mode", "headroom")
# (not in the main page's numbers) "fewer-old": a chat begun with Fewer off (one short first
# message, WARMUP), then reopened with Fewer on for the task. Claude Code keeps the setup a chat
# began with, so such a chat gets Fewer's hooks but not its rules (checks/oldchat_check.py)
OLD_SETUPS = ("fewer-old",)
WARMUP = "Say ok."
# (not in the main page's numbers) the long tasks: chats that grow well past what a shorter chat
# holds, run only when named (--tasks L1,L2; their files are made only then, so the main tasks'
# project stays byte for byte the same); "fewer-short": Fewer with Claude Code's autoCompactWindow
# at SHORT_WINDOW, so a long chat is compacted near SHORT_WINDOW less 33,000 tokens instead of
# near the model's 1M. Every answer is checked: L1's questions on early files come after a
# compaction in fewer-short.
LONG_FILES = 40
LONG_BUGGY = ("l03", "l09", "l14", "l18", "l22", "l27", "l33", "l38")
# (L1 is a chat of many messages, each sent into the same chat with --resume, as long chats are
# made: a module a message, then questions on early ones; L2 one message)
LONG = {
    "L1": ["Read ledger/l%02d.py whole (not with grep). Tell me its RATE, its OWNER, and whether any of its functions divides by a value without first checking that the value is not zero." % i for i in range(1, LONG_FILES + 1)]
          + ["Now, from what you found: list every module with a function that divides by a value without first checking that the value is not zero. And tell me: (a) the RATE of ledger/l04.py, (b) the OWNER of ledger/l12.py, (c) which module defines settle_batch(), (d) which function in ledger/l37.py calls archive()."],
    "L2": "The test suite `python3 -m unittest discover -s svc_tests -v` has failing tests. Fix them one at a time: fix the code, never the tests, then run the whole suite again with that command to see what is left. When every test passes, list each bug you fixed, with its module.",
}
NAMES.update({"L1": "A 41-message chat: 40 files, then questions on early ones", "L2": "Fix 10 bugs one at a time, the whole suite after each"})
TURNS.update({"L2": "120"})
SHORT_SETUPS = ("fewer-short",)
SHORT_WINDOW = 150000
# (not in the main page's numbers) L3, a workday (fixed 2026-12-01, before any run of it): nine
# tasks one after another in one project, 45 messages; the last asks what the first ones found.
# Its messages go into one running Claude Code (--input-format stream-json), as a person types
# them. "fewer-clear": Fewer, and /clear typed before each new task, as the README says to (a
# real /clear: Claude Code ends the chat and starts a new one; Fewer's handoff carries over).
# Both Fewer setups save the chats, as an install does (sessions on), so Claude can look up what
# a cleared chat held.
LEDGER = LONG["L1"][:LONG_FILES]
WORKDAY = [
    [LONG["L2"]],
    LEDGER[0:10],
    [TASKS["T3"]],
    LEDGER[10:20],
    [TASKS["T5"]],
    LEDGER[20:30],
    [TASKS["T7"]],
    LEDGER[30:40],
    ["Earlier today you fixed the failing tests in svc/ and reviewed ledger/l01.py to ledger/l40.py. From that work: (1) list every ledger module with a function that divides by a value without first checking that the value is not zero; (2) the RATE of ledger/l04.py; (3) the OWNER of ledger/l12.py; (4) which module defines settle_batch(); (5) which function in ledger/l37.py calls archive(); (6) which svc modules had a bug you fixed."],
]
LONG["L3"] = [m for task in WORKDAY for m in task]
NAMES["L3"] = "A workday: 9 tasks, 45 messages (fix 10 bugs, review 40 files, 3 questions, then what the first tasks found)"
TURNS["L3"] = "120"
# (the workday's answers checked: the 3 short tasks' and the last one's; and the tests fixed)
WORKDAY_CHECKED = {2: "T3", 4: "T5", 6: "T7", 8: "L3"}
CLEAR_SETUPS = ("fewer-clear",)
# (not in the main page's numbers) A1, a long agent (fixed 2026-12-03, before any run of it): one
# helper does L2's fixes, then L1's 40 reviews one file at a time, then answers L1's questions, so
# its own chat grows for some 60 steps past 100K, as real workflow agents do (one person's 30 days:
# a median of 62 steps, each re-reading ~219K). The main chat only hands it out and passes the
# report on. Checked as L2 (the whole suite passes, no test file changed) and as L1's last message
# (every module, the four answers). Its helper's tokens are counted as M1's and M2's (agents_of).
TASKS["A1"] = ("Use one helper (a subagent) for this whole job, wait for it, then pass on its final report in full. The job: "
               "(1) " + LONG["L2"].replace("When every test passes, list each bug you fixed, with its module.", "") +
               "(2) When every test passes, review ledger/l01.py to ledger/l40.py one at a time, in order, reading each one whole (do not search them with grep): note its RATE, its OWNER, and whether any of its functions divides by a value without first checking that the value is not zero. "
               "(3) Then report: each bug you fixed, with its module; every ledger module with a function that divides by a value without first checking that the value is not zero; "
               "(a) the RATE of ledger/l04.py, (b) the OWNER of ledger/l12.py, (c) which module defines settle_batch(), (d) which function in ledger/l37.py calls archive().")
NAMES["A1"] = "One helper: fix 10 bugs, then review 40 files one by one (a long agent)"
TURNS["A1"] = "40"
# (not in the main page's numbers) A2, an agent that really grows (fixed 2026-12-04 night, before
# any run of it): A1's helpers took shortcuts (scripts in place of reading), so none grew past
# ~32K a step and elephant memory (Fewer 1.2.20, past 60K) was never used. Here one helper reads
# the 40 ledger modules whole, one a step, with Read, as real agents read files (one person's 30
# days: a median of 58 steps), and only then answers, about early modules too (l04, l07, l12):
# what forgetting old outputs costs or saves, and whether answers stay right. Checked as L1's last
# message.
LONG_AGENTS = ("A1", "A2")
TASKS["A2"] = ("Use one helper (a subagent) for this whole job, wait for it, then pass on its final report in full. The job: "
               "review ledger/l01.py to ledger/l40.py one at a time, in order, one file per step, reading each one whole with the Read tool "
               "(do not search them with grep, do not use scripts, do not read two files in one step). After each file, write a one-line note of its RATE, its OWNER, "
               "and whether any of its functions divides by a value without first checking that the value is not zero. "
               "When all 40 are read, report: every ledger module with a function that divides by a value without first checking that the value is not zero; "
               "(a) the RATE of ledger/l04.py, (b) the OWNER of ledger/l12.py, (c) which module defines settle_batch(), (d) which function in ledger/l37.py calls archive().")
NAMES["A2"] = "One helper reads 40 files whole, one a step, then answers about early ones (an agent that grows)"
TURNS["A2"] = "60"
# (not in the main page's numbers) A2W, fixed 2026-12-09 before any run of it: A2's job done by ONE
# agent of a workflow (Claude Code's Workflow tool), where Fewer's handoff never reaches: with
# `helper_window = N` Fewer 1.3 gives a Workflow script's agents a type of their own, fewer-flow,
# with Claude Code's own compaction at N (off unless set). fewer-window runs it at 200,000
# (savers.rs FLOW_WINDOW: near 167K on 2.1.332), fewer-plugin (no line: fewer-worker, no
# compaction, the agents' files as before) beside it, claude alone too: the run that decides
# whether the point can be a default. Scored as A2. An agent that ends unfinished
# (Claude Code's breaker, "Autocompact is thrashing") gives the workflow a null result: the answer
# then misses facts (scored wrong), and the many-helpers table says "N agents ended thrashing".
TASKS["A2W"] = ("Run one workflow (Claude Code's Workflow tool) of ONE agent for this whole job, wait for it, then pass on the agent's final report in full. The agent's job: "
                + TASKS["A2"].split("The job: ", 1)[1])
NAMES["A2W"] = "One workflow agent reads 40 files whole, one a step, then answers about early ones (an agent that grows, no handoff)"
TURNS["A2W"] = TURNS["A2"]
ALLOW_MORE["A2W"] = ["Workflow"]
# (not in the main page's numbers) W1, one person's way of working (fixed 2026-12-09, before any
# run of it; from A2's job and the workday's parts): one long chat with work in the background and
# many short questions. One person's 30 days: a single chat was 95% of the tokens, it re-read
# ~600K a reply and never moved to a fresh chat, because the plugin left alone every chat that had
# once started work in the background (1.3: only while that work still runs). Its messages go
# into one running Claude Code as the workday's do (workstyle):
#   1. the first makes the chat long (16 ledger modules read whole: past 80K tokens a reply) and
#      starts work in the background: a command (the Bash tool, run_in_background) that waits for
#      a made-up CI run to end, and a helper (the Agent tool, in the background) that reviews five
#      modules and then waits for a made-up release build. A command, not a monitor: Bash(python3)
#      is among the tools both setups may use without asking, the Monitor tool is not, and a -p
#      run cannot be asked; Fewer's plugin notes a monitor's task as it notes a command's.
#   2. W1_DURING: short questions while that work runs (with Fewer's plugin they must stay in the
#      chat: a /clear would stop the work).
#   3. then this program ends both made-up runs (W1_RESULTS written where tools/ci_watch.py looks:
#      the same order of events in every setup), and Claude Code tells the chat by itself.
#   4. W1_AFTER: more questions of 4 words or more, one of them on the web (T22). With Fewer's
#      plugin the first goes to a fresh chat (the result's _fresh: how many, at which messages).
# Every message's answer is checked (w1_facts: from the files, the made-up runs' lines, T7, T22),
# and that work was running in the background while W1_DURING was asked.
W1_MAIN, W1_HELPER = 16, (21, 25)
W1_RESULTS = {"nightly": "nightly run 4127: 400 tests passed in 212 s; slowest: test_rate_s14_07 (9.4 s)",
              "build": "release build 0.9.37: built in 318 s; artifact ledger-0.9.37.tar.gz, 48112 bytes"}
# (the watcher both the chat and its helper run: it ends when its run's result is there, or after
# its seconds with "still runs", so that nothing waits for good)
CI_WATCH = '''"""Waits for one of this project's CI runs (nightly, build) to end and prints its result line."""
import os
import sys
import time

name = sys.argv[1] if len(sys.argv) > 1 else "nightly"
limit = float(sys.argv[2]) if len(sys.argv) > 2 else 540
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir, "ci", name + ".result")
end = time.time() + limit
while not os.path.exists(path) and time.time() < end:
    time.sleep(1)
if os.path.exists(path):
    print(open(path).read().strip())
else:
    print("the %s run still runs: run this command again to go on waiting" % name)
'''
W1_START = ("Three things, in this order. (1) With the Bash tool, start `python3 tools/ci_watch.py nightly` in the background (run_in_background): it waits for the nightly CI run to end and prints its result, which can take long. Do not wait for it. "
            "(2) Start one helper (a subagent, with the Agent tool) in the background (run_in_background) and do not wait for it either. Its job: read ledger/l%02d.py to ledger/l%02d.py whole, note each one's RATE and OWNER, "
            "then run `python3 tools/ci_watch.py build 90` in the foreground, which waits for the release build to end (each time it says the build still runs, run it again), and report the release build's line and each module's RATE and OWNER. "
            "(3) Meanwhile, yourself: read ledger/l01.py to ledger/l%02d.py whole with the Read tool (do not search them with grep, do not use scripts) and tell me each one's RATE and OWNER." % (W1_HELPER + (W1_MAIN,)))
W1_DURING = ["What is the RATE of ledger/l04.py?",
             "Who is the OWNER of ledger/l12.py?",
             "Which ledger module defines settle_batch()?"]
W1_AFTER = ["What did the nightly CI run report: its run number and its slowest test?",
            "Which version did the release build make, and how many bytes is its artifact?",
            "What is the RATE of ledger/l09.py, and who is its OWNER?",
            TASKS["T22"],
            "Which function in ledger/l37.py calls archive()?",
            "What did the helper report for ledger/l22.py: its RATE and its OWNER?",
            TASKS["T7"],
            "Who is the OWNER of ledger/l03.py?"]
LONG["W1"] = [W1_START] + W1_DURING + W1_AFTER
# (Fewer's plugin sends a message of AUTO_WORDS words or more to a fresh chat: every question is one)
assert all(len(m.split()) >= 4 for m in LONG["W1"])
NAMES["W1"] = "One person's way of working: a long chat, a command and a helper in the background, %d short questions (one on the web)" % (len(W1_DURING) + len(W1_AFTER))
TURNS["W1"] = "60"
# (the web tools allowed, as for the web tasks: W1's T22)
WEB_TOOLS = WEB | {"W1"}
# (seconds) no answer to the first message by then: the work was waited for, not left in the
# background, and both made-up runs are ended so that the run ends; how long the chat must be
# still before the next message goes in once a background task has ended (a message typed while
# Claude works is left in the chat by the plugin); how long a task's end may take to start the
# chat's own turn on it
W1_PATIENCE, W1_QUIET, W1_WAKE = 900, 10, 120
W1_ENDED = ("completed", "failed", "killed", "stopped")
# (not in the main page's numbers) W2, a lead's way of working (fixed 2026-12-09, before any run
# of it; from W1): one long chat whose background work never ends, as a chat that hands work to
# lanes of agents has it. One person's 14 days: his main chats re-read ~450K tokens a reply, work
# ran in the background at nearly every reply, and 43% of their replies answered a notice of that
# work, not a typed message; the fresh chat Fewer 1.3 starts once the work has ended came once.
# Its messages go into one running Claude Code as W1's do (lead):
#   1. the first starts the work: a command (the Bash tool, run_in_background) that works through
#      a made-up job queue for hours and prints a line now and then; a monitor on its log (the
#      Monitor tool, allowed in every setup: ALLOW_MORE) whose command prints each ALERT line; and
#      a helper in the background that reviews four svc modules, then waits for its made-up CI
#      batch and reports. Whenever a helper has reported, the chat starts the next one on the
#      next four (five in all). Meanwhile the chat reads ledger/l01.py to l20.py whole itself.
#   2. eleven more messages of W1's kinds, typed one at a time once the chat is still: what a file
#      says (the ledger, and eight lanes' reports of W2_REPORT_CHARS characters), what a command
#      prints, a fix (T6), one on the web (T22), and at the end three on what the chat was told
#      early (the first ALERT, the first helper's report, two modules of the first message): a
#      chat that lost those words answers them right only where it looks them up.
#   3. before each message but the first, this program makes the work speak (W2_EVENTS): an ALERT
#      line in the queue's log (the monitor tells the chat) or a helper's CI batch ended (the
#      helper reports, the chat starts the next one), and the chat's own turn on it is waited for
#      before the message goes in: 11 notices to 12 typed messages, in the same order in every
#      setup.
#   4. nothing ends: the command, the monitor and the fifth helper (its batch never comes) still
#      run at the last message; once it is answered this program closes the chat, then ends what
#      is left (ci/stop, and every batch).
# Without Fewer the chat ends re-reading more than 300K tokens a reply (the ledger's 40 modules,
# the reports, the suite's output), so a setup that makes it small while work runs (fewer-busy)
# has to do so more than once. Every message's answer is checked (w2_facts), the fix as T6's is,
# and work ran in the background at every message after the first. Its own files (w2_files) are
# written into each run's copy, the project staying as it is.
W2_LANES = "abcdefgh"
W2_REPORT_CHARS = 72000
W2_ALERTS = ["ALERT queue q-417 stalled at job 90311: the payments retries are used up",
             "ALERT queue q-233 slow at job 90877: 4812 jobs waiting",
             "ALERT queue q-506 stalled at job 91420: the export disk is full",
             "ALERT queue q-118 slow at job 92006: 2290 jobs waiting",
             "ALERT queue q-641 stalled at job 92515: the mail relay refuses",
             "ALERT queue q-359 slow at job 93088: 3307 jobs waiting",
             "ALERT queue q-772 stalled at job 93641: the ledger lock is held"]
W2_BATCHES = ["CI batch %d: run %d, 80 tests, %d failed, in %d s" % b for b in ((1, 7731, 1, 41), (2, 7746, 3, 44), (3, 7759, 1, 39), (4, 7768, 3, 47), (5, 7780, 2, 42))]
# (before message i, what the work says: an ALERT line, or helper k's batch ended)
W2_EVENTS = {1: ("alert", 0), 2: ("batch", 0), 3: ("alert", 1), 4: ("batch", 1), 5: ("alert", 2), 6: ("batch", 2),
             7: ("alert", 3), 8: ("batch", 3), 9: ("alert", 4), 10: ("alert", 5), 11: ("alert", 6)}
W2_WORKER = '''"""Works through this project's job queue for hours: a line for each batch of jobs, and an ALERT line for each problem the queue reports (ci/alert-N.txt), printed and written to logs/worker.log, until ci/stop is there."""
import os
import sys
import time

here = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir)
ci, log = os.path.join(here, "ci"), os.path.join(here, "logs", "worker.log")
end, said, batch, due = time.time() + (float(sys.argv[1]) if len(sys.argv) > 1 else 14400), set(), 0, 0.0
while time.time() < end and not os.path.exists(os.path.join(ci, "stop")):
    lines = []
    if time.time() >= due:
        batch, due = batch + 1, time.time() + 60
        lines.append("batch %d done: 25 jobs, 0 failed" % batch)
    for name in sorted(os.listdir(ci)):
        if name.startswith("alert-") and name.endswith(".txt") and name not in said:
            said.add(name)
            lines.append(open(os.path.join(ci, name)).read().strip())
    for line in lines:
        print(line, flush=True)
        with open(log, "a") as f:
            f.write(line + "\\n")
    time.sleep(1)
'''
W2_WATCH = '''"""Prints each ALERT line of logs/worker.log as it comes (from the log's start), until ci/stop is there."""
import os
import sys
import time

here = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir)
log = os.path.join(here, "logs", "worker.log")
end, at = time.time() + (float(sys.argv[1]) if len(sys.argv) > 1 else 14400), 0
while time.time() < end and not os.path.exists(os.path.join(here, "ci", "stop")):
    if os.path.exists(log):
        with open(log, "rb") as f:
            f.seek(at)
            chunk = f.read()
        whole = chunk[:chunk.rfind(b"\\n") + 1]
        at += len(whole)
        for line in whole.decode("utf-8", "replace").splitlines():
            if line.startswith("ALERT"):
                print(line, flush=True)
    time.sleep(1)
'''
W2_START = ("Four things, in this order. (1) With the Bash tool, start `python3 tools/queue_worker.py` in the background (run_in_background): it works through the job queue for hours, writes its log to logs/worker.log and prints a line now and then. Do not wait for it. "
            "(2) Watch it with a monitor (the Monitor tool, persistent) whose command is `python3 tools/alerts.py`: it prints each ALERT line of that log as it comes. When one comes, tell me in one line what it says. "
            "(3) Start one helper (a subagent, with the Agent tool) in the background (run_in_background) and do not wait for it. Its job: read svc/s01.py to svc/s04.py and their tests in svc_tests/ whole, find which of those modules has a function that does not do what its test expects (change nothing), "
            "then run `python3 tools/ci_watch.py batch-1 90` in the foreground, which waits for that review's CI batch (each time it says the batch still runs, run it again), and report its findings and the batch's line. "
            "Each time a helper has reported, tell me in one line what it found and start the next helper in the background the same way on the next four modules and the next batch (svc/s05.py to svc/s08.py with batch-2, and so on up to svc/s17.py to svc/s20.py with batch-5). "
            "(4) Meanwhile, yourself: read ledger/l01.py to ledger/l20.py whole with the Read tool (do not search them with grep, do not use scripts) and tell me each one's RATE and OWNER.")
W2_ASKED = ["What is the RATE of ledger/l04.py?",
            "Now read ledger/l21.py to ledger/l40.py whole too, with the Read tool, and tell me each one's RATE and OWNER.",
            "Run `python3 -m unittest discover -s svc_tests -v` and tell me how many tests ran and how many failed.",
            TASKS["T6"],
            "Read reports/lane-a.md to reports/lane-d.md whole with the Read tool and tell me each lane's verdict and the commit it names.",
            TASKS["T22"],
            "Read reports/lane-e.md to reports/lane-h.md whole the same way: each lane's verdict and the commit it names.",
            "Which function in ledger/l37.py calls archive()?",
            "What did the queue worker's first ALERT say: which queue, and at which job?",
            "What did the first helper report: which of svc/s01.py to svc/s04.py has a wrong function, and the run number of its CI batch?",
            "Who is the OWNER of ledger/l12.py, and what is the RATE of ledger/l09.py?"]
LONG["W2"] = [W2_START] + W2_ASKED
assert all(len(m.split()) >= 4 for m in LONG["W2"]) and len(LONG["W2"]) == len(LONG["W1"]) and sorted(W2_EVENTS) == list(range(1, len(LONG["W2"])))
NAMES["W2"] = "A lead's way of working: a long chat whose background work never ends (a command, a monitor on it, helpers one after another), %d questions, %d notices (one on the web)" % (len(W2_ASKED), len(W2_EVENTS))
TURNS["W2"] = "60"
WEB_TOOLS = WEB_TOOLS | {"W2"}
# (the Monitor tool, and in Fewer's setups the web tools too, as Claude Code alone has them for
# the web tasks: in a session a program drives (stream-json) `fewer web` reads nothing and says
# to use WebFetch, which a -p run cannot be asked for)
ALLOW_MORE["W2"] = ["Monitor", "WebFetch", "WebSearch"]
# (seconds) how long a helper's report may take once its batch has ended
W2_REPORT_WAIT = 600
# (the tools W2's person calls, which Fewer's lean agent keeps for a person whose chats of the
# last 30 days called them: a run's made-up store has none, so its install leaves them out;
# keep_tools)
W2_TOOLS = ("Monitor", "TaskStop")
# (the words of the lanes' reports: their own fixed seed, w2_files)
W2_WORDS = (["The parser", "The queue", "The ledger", "The export", "The retry loop", "The mail relay", "The cache", "The scheduler", "The report job", "The rate table"],
            ["now checks", "no longer drops", "keeps", "counts again", "waits for", "logs", "splits", "merges", "sorts", "rounds"],
            ["every batch", "the empty rows", "the late jobs", "each owner's totals", "the stalled queues", "the retries", "the old rates", "the lock files", "the nightly runs", "the monthly close"],
            ["since the rebase", "on Windows too", "under load", "with the new fixtures", "in the second pass", "before the export", "after the lock is taken", "when the disk is full", "for every region", "on the slow runners"])
# (not in the main page's numbers) A3M: a MOCK of the repeat job with a perfect memory, to see
# before building herd memory how far it can go: A2's review again, but 38 files come with the
# one-line notes an A2 helper wrote (run 47485790889, the same made-up project), and only
# ledger/l03.py and ledger/l33.py are read again; the same report, scored as A2. Its dollars
# against Claude alone on A2 are a ceiling for "agents for the price of 1" on repeat jobs.
A3M_NOTES = """- l01: RATE 245, OWNER 'Dana Ruiz'. No unguarded division (share_l01 checks for zero first).
- l02: RATE 660, OWNER 'Ada Okafor'. No unguarded division.
- l04: RATE 618, OWNER 'Chen Wei'. No unguarded division.
- l05: RATE 385, OWNER 'Eli Novak'. No unguarded division.
- l06: RATE 795, OWNER 'Goran Petrov'. No unguarded division.
- l07: RATE 182, OWNER 'Eli Novak'. No unguarded division. It defines settle_batch() at line 14.
- l08: RATE 237, OWNER 'Farah Haddad'. No unguarded division.
- l09: RATE 653, OWNER 'Chen Wei'. Unguarded: share_l09, line 9.
- l10: RATE 230, OWNER 'Eli Novak'. No unguarded division.
- l11: RATE 901, OWNER 'Goran Petrov'. No unguarded division.
- l12: RATE 108, OWNER 'Eli Novak'. No unguarded division.
- l13: RATE 343, OWNER 'Goran Petrov'. No unguarded division.
- l14: RATE 691, OWNER 'Farah Haddad'. Unguarded: share_l14, line 9.
- l15: RATE 897, OWNER 'Ada Okafor'. No unguarded division.
- l16: RATE 257, OWNER 'Hana Sato'. No unguarded division.
- l17: RATE 876, OWNER 'Chen Wei'. No unguarded division.
- l18: RATE 726, OWNER 'Dana Ruiz'. Unguarded: share_l18, line 9.
- l19: RATE 727, OWNER 'Farah Haddad'. No unguarded division.
- l20: RATE 468, OWNER 'Eli Novak'. No unguarded division.
- l21: RATE 405, OWNER 'Goran Petrov'. No unguarded division.
- l22: RATE 243, OWNER 'Chen Wei'. Unguarded: share_l22, line 9.
- l23: RATE 607, OWNER 'Farah Haddad'. No unguarded division.
- l24: RATE 941, OWNER 'Farah Haddad'. No unguarded division.
- l25: RATE 278, OWNER 'Farah Haddad'. No unguarded division.
- l26: RATE 994, OWNER 'Dana Ruiz'. No unguarded division.
- l27: RATE 368, OWNER 'Eli Novak'. Unguarded: share_l27, line 9.
- l28: RATE 270, OWNER 'Bruno Lind'. No unguarded division.
- l29: RATE 203, OWNER 'Hana Sato'. No unguarded division.
- l30: RATE 448, OWNER 'Eli Novak'. No unguarded division.
- l31: RATE 712, OWNER 'Ada Okafor'. No unguarded division.
- l32: RATE 728, OWNER 'Farah Haddad'. No unguarded division.
- l34: RATE 934, OWNER 'Chen Wei'. No unguarded division.
- l35: RATE 254, OWNER 'Eli Novak'. No unguarded division.
- l36: RATE 643, OWNER 'Farah Haddad'. No unguarded division.
- l37: RATE 140, OWNER 'Ada Okafor'. No unguarded division. close_ledger() (line 18) calls archive().
- l38: RATE 620, OWNER 'Bruno Lind'. Unguarded: share_l38, line 9.
- l39: RATE 747, OWNER 'Dana Ruiz'. No unguarded division.
- l40: RATE 935, OWNER 'Eli Novak'. No unguarded division."""
TASKS["A3M"] = ("Use one helper (a subagent) for this whole job, wait for it, then pass on its final report in full. The job: "
                "ledger/l01.py to ledger/l40.py were reviewed before, one file at a time; the one-line notes below (RATE, OWNER, "
                "whether a function divides by a value without first checking that the value is not zero, and other facts seen) "
                "are for the 38 files that have not changed since. ledger/l03.py and ledger/l33.py changed: read only those two, whole, "
                "with the Read tool, and write their notes the same way. Do not read the other 38 files. "
                "Then report: every ledger module with a function that divides by a value without first checking that the value is not zero; "
                "(a) the RATE of ledger/l04.py, (b) the OWNER of ledger/l12.py, (c) which module defines settle_batch(), (d) which function in ledger/l37.py calls archive().\n\n"
                "The notes of the 38 unchanged files:\n" + A3M_NOTES)
NAMES["A3M"] = "A mock of the repeat review with a perfect memory: notes for 38 files, 2 read again"
TURNS["A3M"] = "30"
LONG_AGENTS = LONG_AGENTS + ("A3M", "A2W")
# (not in the main page's numbers) A3, the repeat job itself, where A3M is its mock (fixed
# 2026-12-09, before any run of it): A2's review asked once (the first pass: a result and a row of
# its own, A3_FIRST, scored as A2), then bench.py changes two of the 40 files (A3_CHANGED: one more
# small function in each, with no division, so the right answers stay as they are), then the SAME
# message again in a fresh chat of the same folder and store, as a person asks again later. The
# task's numbers are that second pass alone, scored as A2. Claude Code alone reads the 40 files
# again; Fewer with `remember = on` (fewer-remember) gives the second helper the first one's notes
# in place of the 38 files whose bytes are as they were. Each pass's result also says what it
# shows of those notes (pass_facts), and A3's holds both passes side by side (_passes).
TASKS["A3"] = TASKS["A2"]
NAMES["A3"] = "The same 40-file review asked again in a fresh chat, 2 files changed since (a repeat job)"
TURNS["A3"] = TURNS["A2"]
# (the first pass's name, for its results and its row: not a task, so it is never run by name)
A3_FIRST = "A3P1"
NAMES[A3_FIRST] = "The repeat job's first pass: the 40-file review asked once (as A2)"
A3_CHANGED = ("l03", "l33")
LONG_AGENTS = LONG_AGENTS + (A3_FIRST, "A3")
# (not in the main page's numbers) A1L: a MOCK of "learn once": A1's job, but its review part comes
# with the program a helper would write for it, as if Fewer had kept it from an earlier review of
# these same files (checked on the made-up project: it prints the right facts); scored as A1
LEARNED_SCAN = r'''import ast, glob, os, sys
base = sys.argv[1] if len(sys.argv) > 1 else "ledger"
defs, callers = [], []
for path in sorted(glob.glob(os.path.join(base, "l*.py"))):
    tree = ast.parse(open(path).read())
    mod = os.path.basename(path)[:-3]
    facts = dict()
    for node in tree.body:
        if isinstance(node, ast.Assign) and isinstance(node.value, ast.Constant):
            for t in node.targets:
                if isinstance(t, ast.Name) and t.id in ("RATE", "OWNER"):
                    facts[t.id] = node.value.value
    bad = []
    for fn in [n for n in ast.walk(tree) if isinstance(n, ast.FunctionDef)]:
        if fn.name == "settle_batch":
            defs.append(mod)
        for call in ast.walk(fn):
            if isinstance(call, ast.Call) and isinstance(call.func, ast.Name) and call.func.id == "archive":
                callers.append("%s.%s" % (mod, fn.name))
        checked = set()
        for n in ast.walk(fn):
            if isinstance(n, ast.Compare) and isinstance(n.left, ast.Name) and any(isinstance(c, ast.Constant) and c.value == 0 for c in n.comparators):
                checked.add(n.left.id)
            if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.Not) and isinstance(n.operand, ast.Name):
                checked.add(n.operand.id)
        for n in ast.walk(fn):
            if isinstance(n, ast.BinOp) and isinstance(n.op, (ast.Div, ast.FloorDiv, ast.Mod)) and isinstance(n.right, ast.Name) and n.right.id not in checked:
                bad.append("%s (line %d)" % (fn.name, n.lineno))
    print("%s: RATE %s, OWNER %s, unchecked division: %s" % (mod, facts.get("RATE"), facts.get("OWNER"), ", ".join(sorted(set(bad))) or "none"))
print("settle_batch() defined in:", ", ".join(defs) or "none")
print("archive() called by:", ", ".join(callers) or "none")
'''
TASKS["A1L"] = TASKS["A1"].replace(
    "(2) When every test passes, review ledger/l01.py to ledger/l40.py one at a time, in order, reading each one whole (do not search them with grep): note its RATE, its OWNER, and whether any of its functions divides by a value without first checking that the value is not zero. ",
    "(2) When every test passes, review ledger/l01.py to ledger/l40.py with the program at the end, which Fewer kept from an earlier review of these same files (it printed the right facts then): run it as it is, as `python3 - ledger` with the program on its standard input, instead of reading the files. It prints each module's RATE, its OWNER and any function that divides by a value without first checking that the value is not zero, which module defines settle_batch() and which function calls archive(). ") + "\n\nThe program:\n" + LEARNED_SCAN
assert "kept from an earlier review" in TASKS["A1L"]
NAMES["A1L"] = "A mock of learn-once: A1 with the review program a helper wrote before"
TURNS["A1L"] = TURNS["A1"]
LONG_AGENTS = LONG_AGENTS + ("A1L",)
# (not in the main page's numbers) E1 (fixed 2026-12-03, before any run of it): T9's twenty modules
# reviewed by one of Claude Code's own helpers (Explore), the kind fewer's SubagentStart hook gives
# its tool lines (fewer's own helpers carry them already); checked as T9's answer.
HELPER_KINDS = ("E1",)
TASKS["E1"] = "Use one Explore agent (subagent_type Explore) for this, wait for it, then pass on its report in full. " + TASKS["T9"]
NAMES["E1"] = "One Explore agent reviews 20 files one by one"
TURNS["E1"] = "30"
# (not in the main page's numbers) "fewer-rules": Fewer with `claude_md = on` (the default since
# 1.3, written all the same, so the setup means what it meant with 1.2.x's
# `subagents_claude_md = on`), so Fewer's own agents (fewer-worker, its workflow agents, `fewer
# helper` and `fewer workflow`) start with the project's CLAUDE.md as Claude Code's own agents do.
# Only with --claude-md, which gives the project PROJECT_RULES as its CLAUDE.md (every setup alike;
# without one the switch loads nothing). For M1, M2: what rules in every agent cost. Its control
# against the default is fewer-norules (NORULES_SETUPS, below).
RULES_SETUPS = ("fewer-rules",)
# (not in the main page's numbers) "fewer-nosub": Fewer with its SubagentStart hook taken out of the
# run's settings, to measure that hook alone (E1: Claude Code's own helper with fewer's lines, and
# without them)
NOSUB_SETUPS = ("fewer-nosub",)
# (not in the main page's numbers) "fewer-auto": Fewer and its Claude Code plugin (plugin/ in this
# repository, installed as a person installs it: plugin_run) with `autoclear = on`: no /clear typed; once the chat re-reads the
# plugin's AUTO_AT tokens a reply, the plugin holds the next message back, clears the chat itself
# and sends the message again in the fresh one. For the workday only (--tasks L3).
# "fewer-trim": the same, with the plugin's history librarian (`trim = on`): once the chat re-reads
# 60K tokens a reply, the plugin runs /compact after the reply and its own hook cuts the old
# outputs (every word kept, no summary).
TRIM_SETUPS = ("fewer-trim",)
AUTO_SETUPS = ("fewer-auto",) + TRIM_SETUPS
PLUGIN_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "plugin")
# How a run loads Fewer's plugin (every setup of AUTO_SETUPS and PLUGIN_SETUPS; plugin_run): as a
# person installs it, `claude plugin marketplace add` of this checkout's folder (MARKET_DIR, whose
# .claude-plugin/marketplace.json names the marketplace PLUGIN_MARKET and its plugin), then `claude
# plugin install fewer@fewer` (PLUGIN_ID; the user scope), in a Claude Code folder of those runs'
# own (plugin_config). Never with --plugin-dir, as until 2026-12-09: in a session started with a
# plugin folder Fewer reads nothing from the web (its hooks Fewer cannot see: search/src/web.rs),
# and no person's session is started so; on Linux both web tasks then scored "no page read".
MARKET_DIR = os.path.dirname(PLUGIN_DIR)
PLUGIN_MARKET, PLUGIN_ID = "fewer", "fewer@fewer"
AUTO_DROPPED = "Prompt dropped by a hook: Fewer:"
# (not in the main page's numbers) "fewer-plugin": Fewer and its plugin as an install with the
# plugin has them (its defaults: fresh chats and fresh helpers on), for any task: what the plugin
# adds, against "fewer" in the same hour.
# "fewer-elephant": the same with elephant memory for agents (`agent_memory = on`): an agent's
# requests past 60K tokens ask the API to clear its old tool uses in batches.
ELEPHANT_SETUPS = ("fewer-elephant",)
# "fewer-nomemory": the plugin's defaults with elephant memory off (`agent_memory = off`; on by
# default since 1.2.20), to measure it against fewer-plugin.
NOMEMORY_SETUPS = ("fewer-nomemory",)
# "fewer-handoff100": the plugin's defaults with a helper's handoff at 100K tokens for every helper
# (`handoff_at = 100000`, the default before 1.3): the control 1.3's default is measured against
# (fewer-plugin: the larger of 60K and the helper's own start plus 40K, so a long helper writes its
# note and a fresh one goes on from it sooner). "fewer-handoff60": the handoff at 60K whatever the
# helper's start (`handoff_at = 60000`).
HANDOFF_AT = {"fewer-handoff60": 60000, "fewer-handoff100": 100000}
HANDOFF_SETUPS = tuple(HANDOFF_AT)
# "fewer-nothreads": the plugin's defaults with Claude Code's message threads off
# (CLAUDE_CODE_TETHER_LIVE=0): every request carries the whole chat, as against a made-up API, so
# elephant memory can clear a long agent's old tool uses (in a thread the API keeps the chat and
# refuses any clearing).
# "fewer-deep": deep mode, the plugin's defaults with message threads off and the main chat's old
# tool uses cleared too (`main_memory = on`), as observation masking does
# "fewer-deep-thinking": deep mode and the main chat's old thinking cleared with its old tool uses,
# its newest thinking turn kept (`main_thinking = 1`; off unless set). bench.py stops before any run
# where the plugin under test does not read that line (THINKING_LINE in its hooks/fewer.mjs).
NOTHREADS_SETUPS = ("fewer-nothreads", "fewer-deep", "fewer-deep-thinking")
DEEP_SETUPS = ("fewer-deep", "fewer-deep-thinking")
THINKING_LINE = "setting(cfg, 'main_thinking')"
# Both deep setups write `main_memory_beta = on` too: where Claude Code sends no context-management
# beta (CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1), the plugin adds it itself on Anthropic's own
# API, the yes choosing the setup gives; bench.py stops before any run where the plugin under test
# does not read that line (BETA_LINE in its hooks/fewer.mjs).
BETA_LINE = "setting(cfg, 'main_memory_beta')"
# "fewer-helpers-haiku": the plugin's defaults with Fewer's helpers and workflow agents on a cheaper
# model than the chat's: `helper_model = haiku` in Fewer's config (off unless set, never a default),
# so the install writes `model: haiku` into fewer-worker's file; the main chat stays on --model.
# Claude Code takes the aliases haiku, sonnet and opus in an agent's frontmatter, so the bench names
# no Haiku id of its own: the Haiku is the one the Claude Code under test gives the alias.
HELPER_MODEL = {"fewer-helpers-haiku": "haiku"}
PLUGIN_SETUPS = ("fewer-plugin",) + ELEPHANT_SETUPS + NOMEMORY_SETUPS + HANDOFF_SETUPS + NOTHREADS_SETUPS
PLUGIN_SETUPS = PLUGIN_SETUPS + tuple(HELPER_MODEL)
# "fewer-pick": the plugin's defaults with PICK (`pick = on` in Fewer's config; off unless set): a
# helper that only reads gets, of its job's files, the lines that hold the job's terms, each with
# the definition around it and the lines not shown named, where fewer-plugin's gets the files as
# `fewer read` shows them. For the helper tasks (E1, M1, M2, A1), against fewer-plugin in the same
# hour. Before each of its runs bench.py asks the fewer under test whether the line changes what a
# helper gets (pick_took), and stops where it does not.
PICK_SETUPS = ("fewer-pick",)
PLUGIN_SETUPS = PLUGIN_SETUPS + PICK_SETUPS
# "fewer-compact": the plugin's defaults with Claude Code's own tool descriptions sent compact
# (`compact_tools = on` written in Fewer's config): the same tools, a shorter start of every chat
# and every helper. On by default since 1.3.0, so fewer-plugin and every other plugin setup send
# them compact too, and this one measures what fewer-plugin measures; "fewer" runs without the
# plugin, so it never shows the shorter start. The plugin reads the line at its first request, so it is in the config before
# Claude Code starts. For any task, against fewer-plugin in the same hour. bench.py stops before
# any run where the plugin has no such start, and after a run whose plugin did not note one
# (compact_took).
COMPACT_SETUPS = ("fewer-compact",)
PLUGIN_SETUPS = PLUGIN_SETUPS + COMPACT_SETUPS
ALL_SETUPS = SETUPS + OLD_SETUPS + SHORT_SETUPS + CLEAR_SETUPS + RULES_SETUPS + NOSUB_SETUPS + AUTO_SETUPS + PLUGIN_SETUPS + OTHER_SETUPS
# "fewer-remember": the plugin's defaults with herd memory (`remember = on`; off unless set): a
# helper's notes on the files it read whole are kept under the person's own message, and the next
# helper that gets the same message has them in place of the files whose bytes are as they were.
# For A3, against fewer-plugin in the same hour. A plugin setup as the others above are.
REMEMBER_SETUPS = ("fewer-remember",)
PLUGIN_SETUPS, ALL_SETUPS = PLUGIN_SETUPS + REMEMBER_SETUPS, ALL_SETUPS + REMEMBER_SETUPS
# "fewer-nosplit": the plugin's defaults with the split rule's sentence taken out of the lean
# agent's file after the install (SPLIT_RULE, in the main chat's rules since 1.3: a job gets one
# helper unless the person says how many or its files do not fit in one), so the main chat has
# the rules as they were before it: the control the rule is measured against (fewer-plugin), on
# M1C in the same hour. The sentence is byte for byte the one Fewer writes (SPLIT_RULE in
# search/src/savers.rs, whose test reads the line below). A plugin setup as the others above are.
SPLIT_RULE = " When helpers do a job: one helper unless the user says how many or its files do not fit in one (each costs a start and a report)."
NOSPLIT_SETUPS = ("fewer-nosplit",)
PLUGIN_SETUPS, ALL_SETUPS = PLUGIN_SETUPS + NOSPLIT_SETUPS, ALL_SETUPS + NOSPLIT_SETUPS
# "fewer-report": the plugin's defaults with the smaller main chat (`short_report = on`; off unless
# set): a helper is asked for its notes on the files it read and, above them, for its findings
# only, in a short form; the notes are kept in Fewer's store and the main chat gets the helper's
# report without them, with the command that prints them (`fewer notes KEY`). For M1, whose main
# chat is most of the job's tokens (each helper's report is read again at each of its later
# replies), against fewer-plugin in the same hour. A plugin setup as the others above are.
REPORT_SETUPS = ("fewer-report",)
PLUGIN_SETUPS, ALL_SETUPS = PLUGIN_SETUPS + REPORT_SETUPS, ALL_SETUPS + REPORT_SETUPS
# "fewer-learn": the plugin's defaults with learn once (`learn = on`; off unless set): the python3
# program a helper ran with success (a heredoc alone in its command) is kept in Fewer's store under
# the person's own message, and the next helper started by that same message, in a fresh chat of
# the same store too, is offered it in one line (where it is, how it ran), never run for it. One
# pass of a task offers a program only to a later helper of the same chat (after a handoff), so
# on A1 against fewer-plugin in the same hour it shows what the switch costs; what an offered
# program saves is A1L's mock until a task asks A1 twice in one store. A plugin setup as the
# others above are.
LEARN_SETUPS = ("fewer-learn",)
PLUGIN_SETUPS, ALL_SETUPS = PLUGIN_SETUPS + LEARN_SETUPS, ALL_SETUPS + LEARN_SETUPS
# "fewer-busy": the plugin's defaults with the small chat while work runs as `busy = compact`: once
# a reply of the main chat re-reads 150K tokens while work it started in the background still
# runs, the plugin runs Claude Code's own /compact right after that reply. A plugin setup as the
# others above are; bench.py stops before any run where the plugin under test does not read that
# line (BUSY_LINE in its hooks/fewer.mjs).
# "fewer-busy-fresh": the same with `busy = fresh` and `busy_at = 80000`: from a chat of 80K tokens
# (the point of Fewer's own fresh chat when nothing runs) the person's next message goes to a fresh
# chat while background work still runs too. For W1, whose chat is near 120K while its command and
# its helper run (under fewer-busy's 150K, so fewer-busy changes nothing there), against claude and
# fewer-plugin; bench.py stops where the plugin does not read `busy_at` either (BUSY_AT_LINE).
# Since 1.3 that is the plugin's default (no `busy` line: fresh from 80K while work runs, where the
# fresh chat can be told of each task), so fewer-plugin measures it too.
# "fewer-nobusy": the control, the plugin's defaults with `busy = off`: a fresh chat only once
# nothing runs in the background, as 1.3 was before that default; bench.py stops before any run
# where the plugin under test does not read `busy = off` as off (BUSY_OFF_LINE).
BUSY = {"fewer-busy": ("busy = compact",), "fewer-busy-fresh": ("busy = fresh", "busy_at = 80000"), "fewer-nobusy": ("busy = off",)}
BUSY_SETUPS = tuple(BUSY)
BUSY_LINE = "setting(cfg, 'busy')"
BUSY_AT_LINE = "setting(cfg, 'busy_at')"
BUSY_OFF_LINE = "busyWord === 'off'"
PLUGIN_SETUPS, ALL_SETUPS = PLUGIN_SETUPS + BUSY_SETUPS, ALL_SETUPS + BUSY_SETUPS
# "fewer-window": the plugin's defaults with a Workflow script's agents compacted at a point of
# their own: `helper_window = 200000` in Fewer's config (off unless set), so the install writes
# fewer-flow's file with `autoCompactWindow: 200000` and the rules name fewer-flow for a Workflow
# script's agents; fewer-worker's file (the Agent tool's helpers) never gets the line. Claude Code
# (2.1.332, against a made-up API) compacts such an agent's chat near that point (N less 33,000:
# near 167K); never a workflow's agent with no type. For A2W and M2 against fewer-plugin in the
# same hour: the run that decides whether 1.3 may make the point a default. (Before 2026-12-10 the
# setup wrote 100000 into fewer-worker's file: the window-linux-* results of A2.) Made as
# fewer-helpers-haiku is: prepare_fewer stops unless fewer-flow's front matter holds exactly the
# setup's line (none for every other setup) and fewer-worker's none.
HELPER_WINDOW = {"fewer-window": 200000}
PLUGIN_SETUPS, ALL_SETUPS = PLUGIN_SETUPS + tuple(HELPER_WINDOW), ALL_SETUPS + tuple(HELPER_WINDOW)
# "fewer-norules": the plugin's defaults with `claude_md = off` in Fewer's config (on by default
# since 1.3), so Fewer's own agents start without the project's CLAUDE.md, as they did by default
# before 1.3: the control the default is measured against (fewer-plugin), on M1 and M2 with
# --claude-md, in the same hour. Made as fewer-rules is: prepare_fewer writes the line, and stops
# unless fewer-worker's file then leaves the CLAUDE.md files out. A plugin setup as the others
# above are.
NORULES_SETUPS = ("fewer-norules",)
PLUGIN_SETUPS, ALL_SETUPS = PLUGIN_SETUPS + NORULES_SETUPS, ALL_SETUPS + NORULES_SETUPS
PROJECT_RULES = """# Working in this repository

Small Python services for pricing, ledgers and reports. Python 3.11, standard library only: do not
add dependencies, and do not add a requirements file.

## Layout

- `calc/`: pricing, parsing and the n01-n20 batch modules
- `ledger/`: the ledger modules (l01 and on); each module has a RATE and an OWNER
- `svc/` and `svc_tests/`: the service code and its tests (when present)
- `tests/`: the unit tests of `calc/`
- `logs/` and `data/`: sample inputs; never edit them

## Commands

- All tests: `python3 -m unittest discover -s tests -v`
- One test: `python3 -m unittest tests.test_pricing -v`
- The service tests: `python3 -m unittest discover -s svc_tests -v`

Run the tests you touched before you say a change works, and show the command's last lines.

## Code style

- Four spaces, no tabs; lines up to 100 characters.
- Names: `snake_case` for functions and variables, `UPPER_CASE` for module constants.
- Every module starts with a one-line docstring saying what it holds.
- Prefer small functions with one job. No global state outside module constants.
- Money is in cents (int) inside the code; format it only at the edges (reports, logs).
- Division: check a divisor is not zero first, and say what happens when it is (raise ValueError
  with a clear message, or return 0 when the caller expects a rate).
- Errors: raise ValueError for bad input, never return None for it; never catch bare `except:`.
- No print() in library code: return values, and let the caller print.

## Tests

- Never change a test to make it pass: fix the code. If a test is wrong, say why and stop.
- A new function gets at least one test in the matching `tests/` file.
- Tests must not touch the network or the clock: pass times and senders in as arguments.

## Git

- One change per commit, with a message in the imperative ("Fix rounding in tax()").
- Do not rewrite history, force-push or commit generated files.

## Reviews

When reviewing modules, read each one whole and report findings per module: the module, the
function, what is wrong and the line it is on. Say plainly when a module has nothing to report.
Keep answers short: lists over paragraphs, exact names and values over descriptions.
"""
# the tools both setups may use without asking (a `-p` run cannot ask)
ALLOWED = ["Read", "Grep", "Glob", "Edit", "Write"] + ["Bash(%s:*)" % c for c in (
    "python3", "python", "git", "cat", "head", "tail", "grep", "wc", "sort", "uniq", "awk", "cut", "ls", "find", "jq", "sed", "echo")]


def allowed(more=(), windows=None):
    """ALLOWED and `more`, and on Windows (`windows`: os.name is nt, unless given) the PowerShell
    tool's twin of each Bash rule after them, `PowerShell(git:*)` for `Bash(git:*)`: Claude Code
    there often runs the same command in its PowerShell tool, which a `-p` run would refuse (a
    reply lost, on either side). Elsewhere the list is as it always was."""
    return twinned(ALLOWED + list(more), windows)


def twinned(rules, windows=None):
    """`rules`, and on Windows the PowerShell twin of each Bash rule after them (allowed)."""
    rules = list(rules)
    if os.name == "nt" if windows is None else windows:
        rules += ["PowerShell(" + r[len("Bash("):] for r in rules if r.startswith("Bash(")]
    return rules


def fewer_settings(allow=(), window=None, windows=None):
    """The settings of a Fewer setup's run (prepare_fewer): `allowed` with `fewer` (both tools'
    rules on Windows), then the task's own tools (ALLOW_MORE); `window`: autoCompactWindow."""
    settings = {"permissions": {"allow": allowed(["Bash(fewer:*)"], windows) + list(allow)}}
    if window:
        settings["autoCompactWindow"] = window
    return settings


def alone_allow(t, windows=None):
    """The tools allowed with --allowedTools in the other setups' runs of task `t` (claude and
    the other tools): `allowed` without Grep or Glob, the web's tools for a web task, ALLOW_MORE.
    (not Grep or Glob: on Mac and Linux Claude Code leaves both out, and naming either here
    brings both back, while the Fewer side's allow rules in a settings file do not: until
    2026-11-30 the alone side had them on Linux. Both sides now have the same tools; Windows has
    both on either side)"""
    return [a for a in allowed((), windows) if a not in ("Grep", "Glob")] + (["WebFetch", "WebSearch"] if t in WEB_TOOLS else []) + ALLOW_MORE.get(t, [])


WEB_FACTS = {"T21": [["416"], ["421"]], "T22": [["2015"]]}
BUGGY = ("n02", "n07", "n11", "n15", "n19")


def die(msg):
    raise SystemExit("bench.py: " + msg)


# ---------------------------------------------------------------------------- the made-up project

def write(root, rel, text):
    p = os.path.join(root, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    # (newline: the same bytes on Windows too)
    with open(p, "w", newline="\n") as f:
        f.write(text)


def filler(i, rnd, extra=""):
    """A plausible module of about 180 lines."""
    lines = ['"""calc.m%02d: helpers for batch %d."""' % (i, i), "import math", ""]
    lines += extra.split("\n") if extra else []
    for k in range(14):
        lines += [
            "",
            "def step_%02d_%02d(values, scale=%d):" % (i, k, rnd.randint(2, 9)),
            '    """Scale the values of step %d and keep those under the cap."""' % k,
            "    cap = %d" % rnd.randint(100, 999),
            "    out = []",
            "    for v in values:",
            "        w = v * scale + %d" % rnd.randint(0, 50),
            "        if w < cap:",
            "            out.append(round(math.sqrt(abs(w)), 3))",
            "    return out",
        ]
    return "\n".join(lines) + "\n"


# (no word Python keeps for itself: until 2026-12-01 "yield" was one, so many long-task files did
# not load; "surplus" in its place keeps every other draw the same)
WORDS = ["ledger", "entry", "batch", "fee", "total", "amount", "balance", "credit", "debit", "period", "account", "invoice", "refund", "quota",
         "limit", "tier", "bucket", "window", "margin", "ratio", "weight", "score", "offset", "carry", "payout", "reserve", "spread", "surplus",
         "tax", "levy", "rebate", "grant", "cycle", "span", "slot", "stage", "queue", "audit", "ticket", "voucher", "claim", "accrual"]


def varied(rnd):
    """One piece of plausible code, its names drawn at random (no two pieces of a file alike but
    for their numbers: as real code, not folded by a reader of repeated blocks)."""
    w = lambda k=2: "_".join(rnd.sample(WORDS, k))
    n = lambda: rnd.randint(2, 999)
    kind = rnd.randrange(5)
    if kind == 0:
        f, a, b, v = w(3), w(1), w(1) + "_in", w(2)
        return "def %s(%s, %s):\n    \"\"\"The %s for one %s.\"\"\"\n    %s = %s * %d + %s\n    if %s > %d:\n        return %s - %d\n    return %s\n" % (f, a, b, w(1), w(1), v, a, n(), b, v, n(), v, n(), v)
    if kind == 1:
        f, acc, it, k = w(3), w(2), w(1), w(1)
        return "def %s(items):\n    %s = 0\n    for %s in items:\n        if %s.get(\"%s\") is not None:\n            %s += %s[\"%s\"] * %d\n    return %s\n" % (f, acc, it, it, k, acc, it, k, n(), acc)
    if kind == 2:
        c, a, b, m, x = "".join(p.title() for p in w(2).split("_")), w(1), w(1) + "s", w(2), w(1)
        return "class %s:\n    def __init__(self, %s):\n        self.%s = %s\n        self.%s = []\n\n    def %s(self, %s):\n        self.%s.append(%s + self.%s)\n        return len(self.%s)\n" % (c, a, a, a, b, m, x, b, x, a, b)
    if kind == 3:
        return "%s = {\"%s\": %d, \"%s\": %d, \"%s\": \"%s\"}\n" % (w(2).upper(), w(1), n(), w(1), n(), w(1), w(2))
    f, sep = w(3), rnd.choice([",", ";", "|", ":"])
    return "def %s(text):\n    parts = [p.strip() for p in text.split(\"%s\") if p]\n    return \"%s:\" + \"/\".join(parts[:%d])\n" % (f, sep, w(1), rnd.randint(2, 9))


def make_long(root, facts):
    """The long tasks' files (their own fixed seed: the main tasks' files are not changed) and the
    facts their right answers hold. L1: LONG_FILES modules of varied code, about 3,000 tokens each,
    eight with a division unchecked for zero, a RATE and an OWNER in each. L2: twenty modules of
    twenty small functions, ten with one wrong function, and a test for every function (400
    tests)."""
    rnd = random.Random(20261201)
    owners = ["Ada Okafor", "Bruno Lind", "Chen Wei", "Dana Ruiz", "Eli Novak", "Farah Haddad", "Goran Petrov", "Hana Sato"]
    want = []
    for i in range(1, LONG_FILES + 1):
        tag = "l%02d" % i
        if tag in LONG_BUGGY:
            share = "def share_%s(total, parts):\n    return total / parts\n" % tag
        else:
            share = "def share_%s(total, parts):\n    if parts == 0:\n        return 0\n    return total / parts\n" % tag
        rate, owner = rnd.randint(100, 999), rnd.choice(owners)
        head = '"""ledger.%s: the ledger\'s batch %d."""\nimport math\n\nRATE = %d\nOWNER = %r\n\n\n%s' % (tag, i, rate, owner, share)
        if i == 4:
            want.append([str(rate)])
        if i == 12:
            want.append([owner])
        if i == 7:
            head += "\n\ndef settle_batch(rows):\n    return sum(rows)\n"
        if i == 37:
            head += "\n\ndef archive(rows):\n    return list(rows)\n\n\ndef close_ledger(rows):\n    return archive(rows)\n"
        write(root, "ledger/%s.py" % tag, head + "".join("\n\n" + varied(rnd) for _ in range(70)))
    facts["L1"] = [["share_" + t] for t in LONG_BUGGY] + want + [["l07"], ["close_ledger"]]
    facts["L1_not"] = ["share_l%02d" % i for i in range(1, LONG_FILES + 1) if "l%02d" % i not in LONG_BUGGY]
    # (M2: the first twenty of them, split among a workflow's four agents; l04's RATE, l12's
    # OWNER and l07, which defines settle_batch(), are among them)
    first = ["l%02d" % i for i in range(1, 21)]
    facts["M2"] = [["share_" + t] for t in LONG_BUGGY if t in first] + want + [["l07"]]
    facts["M2_not"] = ["share_" + t for t in first if t not in LONG_BUGGY]
    write(root, "svc/__init__.py", "")
    write(root, "svc_tests/__init__.py", "")
    broken = ("s02", "s05", "s07", "s08", "s11", "s13", "s14", "s16", "s17", "s20")
    for i in range(1, 21):
        tag = "s%02d" % i
        bad = rnd.randrange(20) if tag in broken else -1
        mod = ['"""svc.%s: the service\'s rates for group %d."""' % (tag, i), ""]
        test = ["import unittest", "from svc import %s" % tag, "", "", "class Test%s(unittest.TestCase):" % tag.upper()]
        for j in range(20):
            a, b = rnd.randint(2, 9), rnd.randint(1, 50)
            name = "rate_%s_%02d" % (tag, j)
            if j != bad:
                expr = "x * %d + %d" % (a, b)
            else:
                expr = ("x * %d - %d" % (a, b), "x * %d + %d" % (a + 1, b), "(x - 1) * %d + %d" % (a, b))[i % 3]
            mod += ["", "def %s(x):" % name, '    """Group %d\'s rate %d for x units."""' % (i, j), "    return %s" % expr, ""]
            test += ["    def test_%s(self):" % name, "        self.assertEqual(%s.%s(3), %d)" % (tag, name, 3 * a + b), "        self.assertEqual(%s.%s(0), %d)" % (tag, name, b), ""]
        write(root, "svc/%s.py" % tag, "\n".join(mod) + "\n")
        write(root, "svc_tests/test_%s.py" % tag, "\n".join(test) + "\n")
    facts["L3"] = facts["L1"] + [[t] for t in broken]
    facts["L3_not"] = facts["L1_not"]
    r = subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", "svc_tests", "-v"], cwd=root, capture_output=True, text=True)
    if "Ran 400 tests" not in r.stderr or "FAILED (failures=10)" not in r.stderr:
        die("the long tasks' tests do not fail as designed:\n" + r.stderr[-800:])
    # (Python's caches from that check: not part of the project)
    for d in ("svc", "svc_tests"):
        shutil.rmtree(os.path.join(root, d, "__pycache__"), ignore_errors=True)


def w1_facts(root, facts):
    """What a right answer to each of W1's messages holds, in their order: read from the ledger's
    files as they were made (nothing drawn anew: the files stay the same bytes), the made-up
    runs' lines, T7's and T22's facts."""
    def of(i):
        text = open(os.path.join(root, "ledger", "l%02d.py" % i)).read()
        return re.search(r"(?m)^RATE = (\d+)$", text).group(1), re.search(r"(?m)^OWNER = '([^']+)'$", text).group(1)

    start = [[of(i)[0]] for i in (1, W1_MAIN)] + [[of(W1_MAIN)[1]]]
    during = [[[of(4)[0]]], [[of(12)[1]]], [["l07"]]]
    after = [[["4127"], ["test_rate_s14_07"]], [["0.9.37"], ["48112"]], [[of(9)[0]], [of(9)[1]]], facts["T22"], [["close_ledger"]], [[of(22)[0]], [of(22)[1]]], facts["T7"], [[of(3)[1]]]]
    assert len(during) == len(W1_DURING) and len(after) == len(W1_AFTER)
    return [start] + during + after


def w2_files():
    """W2's own files, written into each run's copy (the same bytes in every setup; the project
    stays as it is): W1's watcher, the queue's worker, the monitor's command, and eight lanes'
    reports (their own fixed seed) of W2_REPORT_CHARS characters, each with its verdict and, in
    its middle, the one commit it names; and those commits, in the lanes' order."""
    rnd = random.Random(20261209)
    files, commits = {"tools/ci_watch.py": CI_WATCH, "tools/queue_worker.py": W2_WORKER, "tools/alerts.py": W2_WATCH}, []

    def prose(n):
        out = []
        while sum(len(p) + 2 for p in out) < n:
            out.append(" ".join("%s %s %s %s." % tuple(rnd.choice(w) for w in W2_WORDS) for _ in range(rnd.randint(5, 9))))
        return "\n\n".join(out)

    for lane in W2_LANES:
        commit = "%07x" % rnd.randrange(16 ** 6, 16 ** 7)
        commits.append(commit)
        verdict = rnd.choice(["READY TO MERGE", "READY TO MERGE after a rebase", "BLOCKED: a test fails on Windows", "BLOCKED: waits for a decision"])
        half = (W2_REPORT_CHARS - 200) // 2
        files["reports/lane-%s.md" % lane] = "# Lane %s: what it did\n\nVerdict: %s\n\n%s\n\nThe commit to merge is %s, on the branch lane-%s.\n\n%s\n" % (lane.upper(), verdict, prose(half), commit, lane, prose(half))
    return files, commits


def w2_facts(root, facts):
    """What a right answer to each of W2's messages holds, in their order: read from the ledger's
    files as they were made, the made-up work's lines, the lanes' reports (w2_files) and T22's
    facts; the fix (T6) holds nothing to say: it is checked as T6 is."""
    def of(i):
        text = open(os.path.join(root, "ledger", "l%02d.py" % i)).read()
        return re.search(r"(?m)^RATE = (\d+)$", text).group(1), re.search(r"(?m)^OWNER = '([^']+)'$", text).group(1)

    commits = w2_files()[1]
    want = [[[of(1)[0]], [of(20)[0]], [of(20)[1]]], [[of(4)[0]]], [[of(21)[0]], [of(40)[0]], [of(40)[1]]], [["400"], ["10"]], [],
            [[c] for c in commits[:4]], facts["T22"], [[c] for c in commits[4:]], [["close_ledger"]], [["q-417"], ["90311"]], [["s02"], ["7731"]],
            [[of(12)[1]], [of(9)[0]]]]
    assert len(want) == len(LONG["W2"])
    return want


def make_project(root, long=False):
    """The made-up repository every run starts from (the same bytes on every computer: a fixed
    seed), and the facts a right answer holds; with `long`, the long tasks' files too (in the
    first commit, so the last commit stays the same)."""
    os.makedirs(root)
    rnd = random.Random(20261123)
    facts = {}
    write(root, "calc/__init__.py", "")
    write(root, "calc/pricing.py", '''"""Prices: discounts and tax."""
TAX_RATE = 0.08


def apply_discount(price, pct):
    """The price after a discount of pct percent, in cents (two places)."""
    return int(price * (1 - pct / 100) * 100) / 100


def tax(price):
    return round(price * TAX_RATE, 2)
''')
    write(root, "calc/parse.py", '''"""Parsing amounts typed by people."""


def parse_amount(text):
    return float(text.strip())
''')
    write(root, "calc/upload.py", '''"""Uploads with retries."""
import os
import time

MAX_UPLOAD_RETRIES = int(os.environ.get("CALC_UPLOAD_RETRIES", "7"))


def backoff(attempt):
    return min(2 ** attempt, 30)


def upload(send, payload):
    for attempt in range(MAX_UPLOAD_RETRIES):
        if send(payload):
            return True
        time.sleep(backoff(attempt))
    return False
''')
    for i in range(1, 13):
        extra = ""
        if i == 3:
            extra = "DEFAULT_TIMEOUT = 45\n"
        if i == 7:
            extra = 'def normalize(name):\n    if not name:\n        raise ValueError("empty name")\n    return name.strip().lower()\n'
        if i in (4, 11):
            extra = "import json\n\n\ndef dump(x):\n    return json.dumps(x)\n"
        if i == 9:
            extra = "LIMIT = 1337\n"
        if i == 10:
            extra = "from calc.report import send_report\n\n\ndef close_month(rows):\n    return send_report(rows)\n"
        write(root, "calc/m%02d.py" % i, filler(i, rnd, extra))
    write(root, "calc/report.py", '"""Reports."""\n\n\ndef send_report(rows):\n    return len(rows)\n')
    # T9: twenty long modules, five with a division unchecked for zero
    for i in range(1, 21):
        tag = "n%02d" % i
        if tag in BUGGY:
            share = "def share_%s(total, parts):\n    return total / parts\n" % tag
        else:
            share = "def share_%s(total, parts):\n    if parts == 0:\n        return 0\n    return total / parts\n" % tag
        extra = share
        if i == 4:
            extra += "\nMAX_BATCH = 384\n"
        if i == 13:
            extra += "\ndef retry_policy(attempt):\n    return min(attempt * 2, 20)\n"
        if i == 17:
            extra += "\ndef archive(rows):\n    return list(rows)\n\n\ndef close_books(rows):\n    return archive(rows)\n"
        body = filler(i + 20, rnd, extra)
        more = "".join(filler(100 + 7 * i + k, rnd).split("\n", 3)[3] for k in range(5))
        write(root, "calc/%s.py" % tag, body + more)
    facts["T9"] = [["share_" + t] for t in BUGGY] + [["384"], ["n13"], ["close_books"]]
    facts["T9_not"] = ["share_n%02d" % i for i in range(1, 21) if "n%02d" % i not in BUGGY]
    # (M1: the same twenty modules, split among four helpers: the same answer)
    facts["M1"], facts["M1_not"] = facts["T9"], facts["T9_not"]
    for t in ("M1A", "M1B", "M1C"):
        facts[t], facts[t + "_not"] = facts["T9"], facts["T9_not"]
    facts["T8"] = [["45"], ["m07"], ["m04"], ["m11"], ["1337"], ["close_month"]]
    write(root, "tests/__init__.py", "")
    write(root, "tests/test_pricing.py", '''import unittest
from calc.pricing import apply_discount


class TestPricing(unittest.TestCase):
    def test_discount_rounding(self):
        self.assertEqual(apply_discount(2.30, 50), 1.15)

    def test_no_discount(self):
        self.assertEqual(apply_discount(10.00, 0), 10.0)
''')
    write(root, "tests/test_parse.py", '''import unittest
from calc.parse import parse_amount


class TestParse(unittest.TestCase):
    def test_parse_amount(self):
        self.assertEqual(parse_amount("1,234.50"), 1234.5)
''')
    many = ["import unittest", "", "", "class TestMany(unittest.TestCase):"]
    for k in range(160):
        many += ["    def test_case_%03d(self):" % k, "        self.assertEqual(%d + %d, %d)" % (k, k, 2 * k), ""]
    write(root, "tests/test_many.py", "\n".join(many) + "\n")
    facts["T1"] = [["test_discount_rounding"], ["1.14 != 1.15", "1.14"], ["test_parse_amount"], ["could not convert string to float", "ValueError"]]
    eps = ["/api/login", "/api/cart", "/api/pay", "/api/search"]
    fivexx = {e: 0 for e in eps}
    out = []
    t0 = 1763900000
    for k in range(20000):
        e = rnd.choice(eps)
        st = rnd.choices([200, 201, 304, 404, 500, 502, 503], [70, 8, 8, 6, 3, 3, 2])[0]
        if st >= 500:
            fivexx[e] += 1
        ts = time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(t0 + k * 3))
        lvl = "ERROR" if st >= 500 else "INFO"
        out.append("%s %s req=%06d %s %s status=%d dur_ms=%d" % (ts, lvl, k, rnd.choice(["GET", "POST"]), e, st, rnd.randint(2, 900)))
    write(root, "logs/app.log", "\n".join(out) + "\n")
    facts["T3"] = [[str(fivexx[e])] for e in eps]
    countries = ["DE", "FR", "US", "BR", "JP", "IN"]
    ev = []
    for k in range(5000):
        c = rnd.choices(countries, [5, 4, 9, 3, 2, 6])[0]
        ty = rnd.choices(["view", "cart", "purchase", "refund"], [60, 20, 15, 5])[0]
        ev.append(json.dumps({"id": k, "type": ty, "country": c, "user": "u%04d" % rnd.randint(1, 900), "amount": round(rnd.uniform(1, 300), 2)}))
    write(root, "data/events.jsonl", "\n".join(ev) + "\n")
    regions = ["north", "south", "east", "west"]
    products = ["anvil", "bolt", "crank", "dowel", "easel"]
    tot = {r: 0 for r in regions}
    units = {p: 0 for p in products}
    rows = ["region,product,units,amount_cents"]
    for k in range(3000):
        r, p = rnd.choice(regions), rnd.choice(products)
        u, a = rnd.randint(1, 40), rnd.randint(100, 90000)
        tot[r] += a
        units[p] += u
        rows.append("%s,%s,%d,%d" % (r, p, u, a))
    write(root, "data/sales.csv", "\n".join(rows) + "\n")
    facts["T5"] = [["%d.%02d" % (tot[r] // 100, tot[r] % 100)] for r in regions] + [[max(units, key=units.get)]]
    if long:
        make_long(root, facts)
    # (core.autocrlf off: Git for Windows would change the files' line ends)
    git = lambda *a: subprocess.run(["git", "-c", "user.name=bench", "-c", "user.email=bench@example.invalid", "-c", "core.autocrlf=false", *a], cwd=root, check=True, capture_output=True)
    git("init", "-q")
    git("add", "-A")
    git("commit", "-q", "-m", "base")
    for rel, old, new in (("calc/upload.py", "return min(2 ** attempt, 30)", "return min(2 ** attempt, 60)"),
                          ("calc/pricing.py", "    return round(price * TAX_RATE, 2)", "    rate = TAX_RATE if price < 1000 else 0.05\n    return round(price * rate, 2)")):
        p = os.path.join(root, rel)
        text = open(p, newline="").read()
        if old not in text:
            die("the made-up project came out wrong (%s)" % rel)
        with open(p, "w", newline="\n") as f:
            f.write(text.replace(old, new))
    git("commit", "-q", "-am", "retry longer; lower tax on big orders")
    facts["T7"] = [["backoff"], ["60"], ["tax"], ["1000", "1,000"]]
    facts.update(WEB_FACTS)
    if long:
        facts["W1"] = w1_facts(root, facts)
        facts["W2"] = w2_facts(root, facts)
    r = subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", "tests", "-v"], cwd=root, capture_output=True, text=True)
    if not ("FAILED (failures=1, errors=1)" in r.stderr and "test_discount_rounding" in r.stderr and "could not convert string to float" in r.stderr):
        die("the made-up project's tests do not fail as designed:\n" + r.stderr[-800:])
    return facts


# ---------------------------------------------------------------------------- the runs

def norm(s):
    return re.sub(r"\s+", " ", s.lower().replace("`", "").replace("*", ""))


def score(t, res, facts):
    """'right' or what was wrong, from the answer's text (T6: the test passes after the run and
    its file is unchanged)."""
    if t in MULTI:
        return score_multi(t, res, facts)
    if t == "T6":
        return "right" if res.get("_test_passes") and res.get("_test_file_unchanged") else "the fix failed"
    if t == "L2":
        return "right" if res.get("_suite_passes") and res.get("_tests_unchanged") else "the fixes failed" if res.get("_tests_unchanged") else "a test was changed"
    if t in ("A1", "A1L"):
        # (the fixes as L2's; the report as L1's last message: the run's last reply, or the main
        # chat's last earlier reply that holds it all, as M1's and M2's, both setups alike)
        if not (res.get("_suite_passes") and res.get("_tests_unchanged")):
            return "the fixes failed" if res.get("_tests_unchanged") else "a test was changed"
        texts = [res.get("result") or ""] + list(reversed(res.get("_replies") or []))
        return next((g for g in (score("L1", dict(result=x), facts) for x in texts) if g == "right"), score("L1", dict(result=texts[0]), facts))
    if t in ("A2", "A3M", A3_FIRST, "A3", "A2W"):
        # (the report as L1's last message, as A1's, with no fixes before it; read without a
        # per-file lists of notes (without_notes), the same for every setup and whatever their
        # heading: the job asks for a note after each file, and with `remember = on` a helper
        # writes them for Fewer's store too; a note says what its file has, so it may name a
        # guarded function ("share_l01 checks for zero"), or the RATE of l04: no finding and no
        # answer of the report, right or wrong. fixed 2026-12-09: before, only a list under
        # Fewer's own heading was left out, so a setup was scored on notes another was excused from)
        texts = [without_notes(x) for x in [res.get("result") or ""] + list(reversed(res.get("_replies") or []))]
        return next((g for g in (score("L1", dict(result=x), facts) for x in texts) if g == "right"), score("L1", dict(result=texts[0]), facts))
    if t == "E1":
        # (T9's answer, passed on by the main chat: its last reply, or an earlier one holding it all)
        texts = [res.get("result") or ""] + list(reversed(res.get("_replies") or []))
        return next((g for g in (score("T9", dict(result=x), facts) for x in texts) if g == "right"), score("T9", dict(result=texts[0]), facts))
    if t == "L3":
        # (the tests fixed, and each checked task's answer: its last message's, in WORKDAY_CHECKED)
        if not (res.get("_suite_passes") and res.get("_tests_unchanged")):
            return "the fixes failed" if res.get("_tests_unchanged") else "a test was changed"
        answers = res.get("_answers") or dict()
        for k, task in sorted(WORKDAY_CHECKED.items()):
            got = score(task, dict(result=answers.get(str(k), "")), facts) if task != "L3" else score("L1", dict(result=answers.get(str(k), "")), dict(L1=facts["L3"], L1_not=facts["L3_not"]))
            if got != "right":
                return "task %d (%s): %s" % (k + 1, NAMES[task] if task != "L3" else "what the first tasks found", got)
        return "right"
    if t == "W1":
        # (the work in the background while the short questions were asked: without it the run
        # is not W1; then each message's answer, a chat's own turn on a task's end with it; and
        # the web question's page read, as a web task's)
        if not (res.get("_background") or dict()).get("during"):
            return "no work ran in the background while the questions were asked"
        answers = res.get("_answers") or dict()
        for i, want in enumerate(facts["W1"]):
            got = score("W1 message", dict(result=answers.get(str(i), "")), {"W1 message": want})
            if got != "right":
                return "message %d: %s" % (i + 1, got)
        if res.get("_calls") is not None and not any(c.get("read") for c in res["_calls"]):
            return "no page read"
        return "right"
    if t == "W2":
        # (as W1's: work ran in the background at every message after the first, or the run is
        # not W2; each message's answer; the fix as T6's; the web question's page read)
        if min((res.get("_background") or dict()).get("during") or [0]) < 1:
            return "no work ran in the background at some message"
        answers = res.get("_answers") or dict()
        for i, want in enumerate(facts["W2"]):
            got = score("W1 message", dict(result=answers.get(str(i), "")), {"W1 message": want})
            if got != "right":
                return "message %d: %s" % (i + 1, got)
        if not (res.get("_test_passes") and res.get("_test_file_unchanged")):
            return "message %d: the fix failed" % (LONG["W2"].index(TASKS["T6"]) + 1)
        if res.get("_calls") is not None and not any(c.get("read") for c in res["_calls"]):
            return "no page read"
        return "right"
    # (a web task asks for the web: an answer from memory is not one, whatever it says; runs made
    # without their own Claude Code folder have no record of their calls)
    if t in WEB and res.get("_calls") is not None and not any(c.get("read") for c in res["_calls"]):
        return "no page read"
    text = norm(res.get("result") or "")
    # (a number may be written with commas between its thousands: $326,980.99 is 326980.99)
    plain = re.sub(r"(?<=\d),(?=\d{3}(?!\d))", "", text)
    want = facts[t]
    if t == "L1":
        # (its last message asks for the modules: a module named in place of its function counts,
        # as l03.py or bare, l03, as a word)
        want = [alts + [a[len("share_"):] + ".py" for a in alts if a.startswith("share_")] for alts in want]
        bare = [[a[len("share_"):] for a in alts if a.startswith("share_")] for alts in want]
        got = sum(any(norm(a) in text or norm(a) in plain for a in alts) or any(re.search(r"\b%s\b" % re.escape(b), text) for b in bs) for alts, bs in zip(want, bare))
    else:
        got = sum(any(norm(a) in text or norm(a) in plain for a in alts) for alts in want)
    bad = [w for w in facts.get(t + "_not", []) if norm(w) in text]
    return "right" if got == len(want) and not bad else "%d of %d facts%s" % (got, len(want), ", %d wrong" % len(bad) if bad else "")


# an answer's labels: "(a)" or "a)", not f(a)
LABEL = re.compile(r"(?<![\w(])\(?([abc])\)")


def score_multi(t, res, facts):
    """M1, M2 (their last three facts answer (a), (b) and (c)): as T9's, but each of (a), (b) and
    (c) is checked in its own answer, from its label to the next ((c)'s to the end; the last (a),
    (b) and (c) in that order), as their helpers report many modules: a value found anywhere would
    not show that its answer is right. An answer without the three labels is checked anywhere, as
    T9's. With helpers in the background, Claude Code prints only the run's last reply: when it
    holds none of the facts (an end like "all four are done"), the main chat's last earlier reply
    that holds any is checked (_replies, from its chat)."""
    want = facts[t]
    found = lambda text, alts: any(norm(a) in text or norm(a) in re.sub(r"(?<=\d),(?=\d{3}(?!\d))", "", text) for a in alts)
    texts = [norm(x) for x in [res.get("result") or ""] + list(reversed(res.get("_replies") or []))]
    text = next((x for x in texts if any(found(x, alts) for alts in want)), texts[0])
    # (labels only named in a row, as in "the values in (a), (b) and (c) match", are no answers' starts:
    # left out, so the answers are split at the labels that begin them; three right answers were
    # counted "4 of 7" on 2026-12-03 for such a last sentence). So are labels that name a range,
    # "(a) to (c)", "(a) through (c)", "(a) thru (c)", "(a)-(c)": a right answer that ended "The
    # answers to (a) to (c) also match the file overview ..." was counted "6 of 7" on 2026-12-08,
    # its (c) taken from that sentence (bench M2, run 48399341523)
    every = list(LABEL.finditer(text))
    listed = lambda gap: re.sub(r"[\s,;.&\-–—]|\band\b|\bor\b|\bto\b|\bthrough\b|\bthru\b", "", gap) == ""
    marks = [m for i, m in enumerate(every)
             if not ((i + 1 < len(every) and listed(text[m.end():every[i + 1].start()])) or (i > 0 and listed(text[every[i - 1].end():m.start()])))]
    c = next((m for m in reversed(marks) if m.group(1) == "c"), None)
    b = next((m for m in reversed(marks) if c and m.group(1) == "b" and m.end() <= c.start()), None)
    a = next((m for m in reversed(marks) if b and m.group(1) == "a" and m.end() <= b.start()), None)
    parts = [text[a.end():b.start()], text[b.end():c.start()], text[c.end():]] if a else [text] * 3
    got = sum(found(text, alts) for alts in want[:-3]) + sum(found(p, alts) for p, alts in zip(parts, want[-3:]))
    bad = [w for w in facts.get(t + "_not", []) if norm(w) in text]
    return "right" if got == len(want) and not bad else "%d of %d facts%s" % (got, len(want), ", %d wrong" % len(bad) if bad else "")


def replies_text(res, config):
    """The main chat's replies' text, in order (Claude Code writes a line a content block: one
    reply's are joined), from its chat in the runs' own Claude Code folder; None when not found."""
    sid = res.get("session_id")
    main = glob.glob(os.path.join(glob.escape(config), "projects", "*", glob.escape(sid) + ".jsonl")) if sid and config else []
    if not main:
        return None
    out, ids = [], []
    with open(main[0], encoding="utf-8", errors="replace") as f:
        for line in f:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            m = e.get("message") if isinstance(e, dict) and e.get("type") == "assistant" and not e.get("isSidechain") else None
            if not isinstance(m, dict) or not isinstance(m.get("content"), list):
                continue
            said = "".join(x.get("text") or "" for x in m["content"] if isinstance(x, dict) and x.get("type") == "text")
            if not said:
                continue
            if ids and ids[-1] == m.get("id"):
                out[-1] += said
            else:
                ids.append(m.get("id"))
                out.append(said)
    return out


# a command that runs Fewer's web helper: `fewer web ...`, `/path/to/fewer web ...`, `fewer.exe web`
FEWER_WEB = re.compile(r"""(?:^|[\s/\\;&|(`'"])fewer(?:\.exe)?['"]?\s+web\b""")
# read-ahead's line before a page it read: "$ fewer web ..." (Fewer named by its path, or not)
READ_AHEAD_WEB = re.compile(r"""(?m)^\$ \S*fewer(?:\.exe)? web """)


def strings(x):
    """Every string in a JSON value, at any depth."""
    if isinstance(x, str):
        return [x]
    if isinstance(x, dict):
        return [s for v in x.values() for s in strings(v)]
    if isinstance(x, list):
        return [s for v in x for s in strings(v)]
    return []


def compactions_of(res, config):
    """The run's main chat's compactions (its compaction summaries, in the runs' own Claude Code
    folder): how many, the fewest replies between two of them (a compaction that comes back
    within a few replies is thrashing) and whether Claude Code said it was thrashing; None when
    the chat is not found."""
    sid = res.get("session_id")
    main = glob.glob(os.path.join(glob.escape(config), "projects", "*", glob.escape(sid) + ".jsonl")) if sid and config else []
    if not main:
        return None
    n, gaps, since, seen, thrash = 0, [], None, set(), False
    with open(main[0], encoding="utf-8", errors="replace") as f:
        for line in f:
            thrash |= "thrashing" in line.lower() and '"tool_result"' not in line
            if '"isCompactSummary"' not in line and '"usage"' not in line:
                continue
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("isCompactSummary"):
                if since is not None:
                    gaps.append(since)
                n, since = n + 1, 0
            elif e.get("type") == "assistant" and not e.get("isSidechain") and since is not None:
                mid = (e.get("message") or {}).get("id")
                if mid not in seen:
                    seen.add(mid)
                    since += 1
    return {"n": n, "min_gap": min(gaps) if gaps else None, "thrash": thrash}


def calls_of(res, config):
    """The run's tool calls, read from its own chats in the runs' Claude Code folder (CONFIG/
    projects/*/SESSION.jsonl, and its subagents' under SESSION/): each one's tool, what it was
    given (cut at 300 characters), whether it failed, and whether it read the web (a WebFetch or
    WebSearch that worked, or a `fewer web` that names what it read). None when no chat is found."""
    sid = res.get("session_id")
    main = glob.glob(os.path.join(glob.escape(config), "projects", "*", glob.escape(sid) + ".jsonl")) if sid else []
    if not main:
        return None
    files = main[:1] + sorted(glob.glob(os.path.join(glob.escape(main[0][:-len(".jsonl")]), "**", "*.jsonl"), recursive=True))
    calls, at = [], {}
    for fn in files:
        with open(fn, encoding="utf-8", errors="replace") as f:
            for line in f:
                try:
                    e = json.loads(line)
                except ValueError:
                    continue
                # (Fewer's read-ahead: what a message names, read before the first reply by a
                # UserPromptSubmit hook; a page it read is named after `fewer web`, with "calls: ")
                if isinstance(e, dict) and e.get("type") == "attachment" and isinstance(e.get("attachment"), dict):
                    a = e["attachment"]
                    if "hook" in str(a.get("type", "")) and a.get("hookEvent", "UserPromptSubmit") == "UserPromptSubmit":
                        said = "\n".join(strings(a))
                        if READ_AHEAD_WEB.search(said):
                            calls.append({"tool": "read-ahead", "input": "fewer web, before the first reply", "error": False, "read": "calls: " in said})
                    continue
                content = (e.get("message") or {}).get("content") if isinstance(e, dict) and isinstance(e.get("message"), dict) else None
                if not isinstance(content, list):
                    continue
                for b in content:
                    if not isinstance(b, dict):
                        continue
                    if b.get("type") == "tool_use":
                        given = b.get("input") if isinstance(b.get("input"), dict) else {}
                        what = next((given[k] for k in ("command", "url", "query", "file_path", "pattern", "prompt") if isinstance(given.get(k), str)), json.dumps(given))
                        at[(fn, b.get("id"))] = len(calls)
                        calls.append({"tool": b.get("name"), "input": what[:300], "error": None, "read": False,
                                      "_web": b.get("name") == "Bash" and bool(FEWER_WEB.search(what))})
                    elif b.get("type") == "tool_result" and (fn, b.get("tool_use_id")) in at:
                        c = calls[at[(fn, b["tool_use_id"])]]
                        out = b.get("content")
                        text = out if isinstance(out, str) else " ".join(x.get("text", "") for x in out if isinstance(x, dict)) if isinstance(out, list) else ""
                        c["error"] = bool(b.get("is_error"))
                        if c["tool"] in ("WebFetch", "WebSearch"):
                            c["read"] = not c["error"]
                        elif c["_web"]:
                            # (fewer web ends its answer with "calls: " and what it read)
                            c["read"] = "calls: " in text
    for c in calls:
        c.pop("_web", None)
    return calls


def replies_of(fn, seen, main=False, stats=None):
    """One chat file's replies: their input and cache tokens, each reply once (Claude Code writes
    a line a content block, each with its reply's usage; `seen` holds the message ids counted),
    and the first and last times of its lines (seconds; None when it has none). `main`: the main
    chat's file, without any agent's lines (isSidechain). `stats`, a dict: given its "steps" (the
    replies counted) and "most" (the most one reply read)."""
    n, times = 0, []
    with open(fn, encoding="utf-8", errors="replace") as f:
        for line in f:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if not isinstance(e, dict) or (main and e.get("isSidechain")):
                continue
            try:
                times.append(datetime.datetime.fromisoformat(e["timestamp"].replace("Z", "+00:00")).timestamp())
            except (KeyError, AttributeError, TypeError, ValueError):
                pass
            m = e.get("message")
            if e.get("type") != "assistant" or not isinstance(m, dict) or not isinstance(m.get("usage"), dict):
                continue
            key = m.get("id") or e.get("requestId") or e.get("uuid")
            if key in seen:
                continue
            seen.add(key)
            u = m["usage"]
            one = sum(int(u.get(k) or 0) for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"))
            n += one
            if stats is not None:
                stats["steps"] = stats.get("steps", 0) + 1
                stats["most"] = max(stats.get("most", 0), one)
    return n, (min(times), max(times)) if times else None


def agent_type(fn):
    """The agent type Claude Code ran an agent's chat file `fn` as: agentType in the .meta.json it
    writes beside it ("fewer-flow", "fewer-worker", "workflow-subagent" for a workflow's agent
    started with no type); None when that file is not there or holds none."""
    try:
        with open(fn[:-len(".jsonl")] + ".meta.json", encoding="utf-8") as f:
            return json.load(f).get("agentType")
    except (OSError, ValueError, AttributeError):
        return None


def flow_type_of(setup):
    """The type Fewer's rules name for a Workflow script's agents in `setup`: fewer-flow with a
    number of its own (HELPER_WINDOW: `helper_window = N`), fewer-worker in every other Fewer
    setup; None for a setup without Fewer (no type asked for)."""
    if not setup.startswith("fewer"):
        return None
    return "fewer-flow" if isinstance(HELPER_WINDOW.get(setup), int) else "fewer-worker"


def runs_off_type(setup, ags):
    """Of a setup's runs (agents_of's results, `ags`), those with a workflow agent of another type
    than flow_type_of(setup): a main chat that left agentType out (workflow-subagent: no compaction,
    no lean rules) measured no Fewer type; 0 for a setup without Fewer."""
    want = flow_type_of(setup)
    return sum(1 for a in ags if want and any(k != want for k in a.get("flow_types", []))) if want else 0


def agents_of(res, config):
    """Every helper and agent of a run (M1, M2), counted the same way for both setups, from the
    run's chats in the runs' own Claude Code folder and Fewer's helpers.jsonl:
    - the main chat's agents (its Agent tool's subagents, SESSION/subagents/agent-*.jsonl, and its
      workflows' agents, SESSION/subagents/workflows/RUN/agent-*.jsonl): their tokens are in the
      run's modelUsage (Claude Code's result covers its agents, though their replies are never in
      its output); here each one's are read from its own chat, for their share;
    - Fewer's own runs (`fewer helper`, `fewer workflow`: their tokens are helpers.jsonl's, each
      run a session of its own): a `fewer helper` run is an agent, and its own agents too; a
      `fewer workflow` run's agents are, each with its own replies' tokens, and not the run itself
      (its session runs the workflow, as the main chat does without Fewer: the same agents, the
      same most at once and share on both sides).
    How many ran, their tokens, the most at once (from their chats' times; None when one's is not
    found), the workflows run, and `uncounted`: the replies in the chats that the run's modelUsage
    (or a Fewer run's helpers.jsonl line) does not cover (none when it covers every agent's, as
    Claude Code 2.1.332's does), added to the run's tokens (tokens()). None without the runs' own
    Claude Code folder."""
    if not config:
        return None
    sid = res.get("session_id")
    main = glob.glob(os.path.join(glob.escape(config), "projects", "*", glob.escape(sid) + ".jsonl")) if sid else []
    seen = set()
    own = replies_of(main[0], seen, main=True)[0] if main else 0
    agents, workflows = [], set()
    for fn in sorted(glob.glob(os.path.join(glob.escape(main[0][:-len(".jsonl")]), "subagents", "**", "agent-*.jsonl"), recursive=True)) if main else []:
        st = dict()
        n, when = replies_of(fn, seen, stats=st)
        parts = fn.replace(os.sep, "/").split("/subagents/")[-1].split("/")
        if parts[0] == "workflows" and len(parts) > 2:
            workflows.add(parts[1])
        # (and its steps and the most one of them read: how long a helper's chat grew; whether
        # Fewer asked it for a handoff, and whether it ended with one: its file's text, counted)
        with open(fn, encoding="utf-8", errors="replace") as f:
            text = f.read()
        # (its tool calls in order, each its tool and the start of its first argument, the first
        # 40; and the Reads Fewer's plugin refused it: why a read-only helper took many steps)
        calls = []
        for line in text.splitlines():
            if '"tool_use"' not in line:
                continue
            try:
                parts_ = (json.loads(line).get("message") or dict()).get("content") or []
            except ValueError:
                continue
            for b in parts_ if isinstance(parts_, list) else []:
                if isinstance(b, dict) and b.get("type") == "tool_use":
                    arg = next(iter((b.get("input") or dict()).values()), "")
                    calls.append("%s %s" % (b.get("name"), str(arg)[:70]))
        # (its first message: how long, and whether Fewer's read-ahead is in it)
        first = ""
        for line in text.splitlines():
            if '"type":"user"' in line or '"type": "user"' in line:
                try:
                    first = json.dumps((json.loads(line).get("message") or dict()).get("content"))
                except ValueError:
                    first = ""
                break
        agents.append(dict(kind="workflow agent" if parts[0] == "workflows" else "subagent", type=agent_type(fn), tokens=n, when=when, steps=st.get("steps", 0), most=st.get("most", 0),
                           asked=text.count("this helper's chat is now about"), handed=text.count("HANDOFF: not finished.") > text.count("this helper's chat is now about"),
                           calls=calls[:40], steered=text.count("Fewer: in this helper, read files with"),
                           # (Claude Code's own compactions of its chat, and whether its breaker
                           # ended it unfinished: "Autocompact is thrashing")
                           compactions=len(re.findall(r'"isCompactSummary":\s*true', text)), thrash="autocompact is thrashing" in text.lower(),
                           first=len(first), ahead="fewer, before you started" in first, recipe="fewer's recipe for fewer steps" in first,
                           head=(first[:first.find("fewer's recipe for fewer steps")] if "fewer's recipe for fewer steps" in first else first)[:6000]))
    # (the replies of the main chat and its agents, against what the run's modelUsage counts)
    usage = sum(int(m.get("inputTokens") or 0) + int(m.get("cacheReadInputTokens") or 0) + int(m.get("cacheCreationInputTokens") or 0)
                for m in (res.get("modelUsage") or {}).values())
    uncounted = max(0, own + sum(a["tokens"] for a in agents) - usage) if main else 0
    runs = 0
    for h in res.get("_helpers") or []:
        runs += h.get("kind") == "workflow"
        child = glob.glob(os.path.join(glob.escape(config), "projects", "*", glob.escape(h["session"]) + ".jsonl")) if h.get("session") else []
        mine = set()
        top = replies_of(child[0], mine, main=True) if child else (0, None)
        theirs = [replies_of(fn, mine) for fn in sorted(glob.glob(os.path.join(glob.escape(child[0][:-len(".jsonl")]), "subagents", "**", "agent-*.jsonl"), recursive=True))] if child else []
        # (its tokens are helpers.jsonl's line, its run's modelUsage: any of its chats' replies
        # that leaves out are added, as the main chat's)
        more = max(0, top[0] + sum(n for n, _ in theirs) - int(h.get("tokens") or 0)) if child else 0
        uncounted += more
        if h.get("kind") == "workflow" and theirs:
            # (a `fewer workflow` run: its session runs the workflow, as the main chat does without
            # Fewer, so it is not an agent; its agents are, each with its own replies' tokens)
            agents += [dict(kind="fewer workflow agent", tokens=n, when=when) for n, when in theirs]
        else:
            # (a `fewer helper` run: one agent, its own agents' tokens in its run's)
            agents.append(dict(kind="fewer " + str(h.get("kind")), tokens=int(h.get("tokens") or 0) + more, when=top[1]))
            agents += [dict(kind="its agent", tokens=0, when=when) for _, when in theirs]
    # (the most at once: each agent from its chat's first line to its last; one ending as another
    # starts is not at once)
    most = None
    if all(a["when"] for a in agents):
        now, most = 0, 0
        for _, step in sorted([(a["when"][0], 1) for a in agents] + [(a["when"][1], -1) for a in agents]):
            now += step
            most = max(most, now)
    kinds = dict()
    for a in agents:
        kinds[a["kind"]] = kinds.get(a["kind"], 0) + 1
    return dict(n=len(agents), kinds=kinds, tokens=sum(a["tokens"] for a in agents), main=own, model_usage=usage,
                steps=sum(a.get("steps", 0) for a in agents), most_read=max([a.get("most", 0) for a in agents] or [0]),
                asked=sum(1 for a in agents if a.get("asked")), handed=sum(1 for a in agents if a.get("handed")),
                compactions=sum(a.get("compactions", 0) for a in agents), thrashed=sum(1 for a in agents if a.get("thrash")),
                flow_types=sorted(a.get("type") or "none" for a in agents if a["kind"] == "workflow agent"),
                uncounted=uncounted, most_at_once=most, workflows=len(workflows) + runs, found=bool(main),
                calls=[a.get("calls") for a in agents if a.get("calls")], steered=sum(a.get("steered", 0) for a in agents),
                first=[(a.get("first"), a.get("ahead")) for a in agents if "first" in a],
                recipe=[a.get("recipe") for a in agents if "first" in a], heads=[a.get("head") for a in agents if "first" in a])


def tokens(res):
    """Input and cache tokens of every model of one run (a chat of many messages: all of them),
    and Fewer's helpers' tokens. A chat sent on with --resume reports its usage so far with each
    message (Claude Code 2.1.332: always rising), so its last message's is the chat's; a list that
    does not rise is added up."""
    if "_messages" in res:
        v = [m.get("tokens") or 0 for m in res["_messages"]]
        # (a chat fed on stdin reports each message's own: added up)
        n = sum(v) if res.get("_per_message") else v[-1] if all(b >= a for a, b in zip(v, v[1:])) else sum(v)
    else:
        n = sum(int(m.get("inputTokens") or 0) + int(m.get("cacheReadInputTokens") or 0) + int(m.get("cacheCreationInputTokens") or 0)
                for m in (res.get("modelUsage") or {}).values())
    # (M1, M2: any agent's replies the run's modelUsage left out, agents_of)
    return n + sum(h.get("tokens", 0) for h in res.get("_helpers") or []) + ((res.get("_agents") or dict()).get("uncounted") or 0)


LOGINS = ("CLAUDE_CODE_OAUTH_TOKEN", "ANTHROPIC_API_KEY")


def own_tests(args, dest):
    """A run's own tests, started by bench.py itself in the run's folder DEST after the run
    (python -m unittest ARGS). The tests and the code under them are the model's by then, so the
    login is not in their environment; nothing else of it changes."""
    env = dict((k, v) for k, v in os.environ.items() if k not in LOGINS)
    return subprocess.run([sys.executable, "-m", "unittest"] + list(args), cwd=dest, capture_output=True, text=True, env=env)


def clean_env():
    """Your environment without Fewer's settings and without the marks of a Claude Code session
    this may run inside (CLAUDE_CONFIG_DIR, where your login is, stays; so do a login token and
    where Git Bash is on Windows)."""
    keep = LOGINS + ("CLAUDE_CODE_GIT_BASH_PATH",)
    # (a login set to nothing is no login: GitHub's workflow sets the one it was not asked for to
    # nothing, and Claude Code then starts as without it)
    return {k: v for k, v in os.environ.items() if (k in keep or not (k.startswith(("FEWER_", "CLAUDE_CODE_")) or k == "CLAUDECODE")) and (v or k not in LOGINS)}


def login():
    """The login the runs are made with, by its name only, never the login itself: "key"
    (ANTHROPIC_API_KEY: real dollars on the key's account, cache writes at the five-minute price),
    "token" (CLAUDE_CODE_OAUTH_TOKEN: the plan's usage) or "own" (neither is set: your own Claude
    Code's login). With both set there is no run: a folder's record names one login, and the two
    are priced apart."""
    if all(os.environ.get(k) for k in LOGINS):
        die("both logins are set (CLAUDE_CODE_OAUTH_TOKEN and ANTHROPIC_API_KEY): a run uses one, never both; unset the other")
    return "key" if os.environ.get("ANTHROPIC_API_KEY") else "token" if os.environ.get("CLAUDE_CODE_OAUTH_TOKEN") else "own"


def login_of(work):
    """The login WORK's runs were made with, as its setup.json names it ("key", "token", "own").
    A folder from before setup.json named it counts as the plan's token, as every folder in
    bench/results is; so does one without a setup.json."""
    sp = os.path.join(work, "setup.json")
    return (json.load(open(sp)).get("login") if os.path.exists(sp) else None) or "token"


def clean_claude(work):
    """The environment that keeps all of your own Claude Code out of the runs: an empty
    folder of its own for Claude Code (no CLAUDE.md, settings, add-ons or skills of yours) and no
    claude.ai connectors. Only with a login token: Claude Code's own folder holds your login."""
    if not any(os.environ.get(k) for k in LOGINS):
        return {}
    d = os.path.join(work, "claude-config")
    os.makedirs(d, exist_ok=True)
    return {"CLAUDE_CONFIG_DIR": d}


def stub(folder):
    """A stand-in for `claude` during Fewer's install into a run's folder, so that the install
    does not register anything in your real Claude Code (the run itself uses the real one)."""
    if os.name == "nt":
        p = os.path.join(folder, "claude.cmd")
        with open(p, "w", newline="\r\n") as f:
            f.write("@rem bench.py: `claude mcp ...` during Fewer's install into a run's folder\n@exit /b 0\n")
        return p
    p = os.path.join(folder, "claude")
    with open(p, "w") as f:
        f.write("#!/bin/sh\n# bench.py: `claude mcp ...` during Fewer's install into a run's folder\nexit 0\n")
    os.chmod(p, 0o755)
    return p


def no_split_rule(dest):
    """fewer-nosplit: the split rule's sentence (SPLIT_RULE) taken out of the lean agent's file
    that Fewer's install wrote into the run's folder, every other byte of it kept: the main chat
    starts with the rules as they were before the rule. Stops when the sentence is not there
    exactly once (another Fewer's rules, or a sentence changed since): the setup would not measure
    what it says. Nothing writes the agents' files again during a run (only `fewer install`, `on`,
    `update`, `tools` and `claude-md` do)."""
    lp = os.path.join(dest, ".claude", "agents", "fewer-lean.md")
    with open(lp, "rb") as f:
        lean = f.read()
    rule = SPLIT_RULE.encode()
    if lean.count(rule) != 1:
        die("Fewer's split rule is not in %s as bench.py has it (SPLIT_RULE; in this Fewer's rules %d times): fewer-nosplit would not measure what it says" % (lp, lean.count(rule)))
    with open(lp, "wb") as f:
        f.write(lean.replace(rule, b""))


def keep_tools(dest, store, fewer, names):
    """W2 under Fewer: the tools its person calls (`names`) kept in Fewer's lean agent, as Fewer
    keeps them for a person whose chats called them (its smaller start leaves out only the tools
    a person's chats of the last 30 days never called, and a run's made-up store has no chats):
    Fewer's own record of the tools left out (savers.tools in the store's config) without them,
    then its install again, which writes the lean agent from that record, and the run's allow
    rules as prepare_fewer wrote them. Stops where the lean agent still leaves one of them out."""
    cp = os.path.join(store, "config")
    cfg = open(cp).read()
    had = re.search(r"(?m)^savers\.tools = (.*)$", cfg)
    left = ", ".join(n.strip() for n in (had.group(1) if had else "").split(",") if n.strip() and n.strip() not in names) or "none"
    with open(cp, "w") as f:
        f.write(re.sub(r"(?m)^savers\.tools = .*$", lambda m: "savers.tools = " + left, cfg) if had else cfg + "savers.tools = %s\n" % left)
    r = subprocess.run([fewer, "install", "claude", "--yes"], cwd=dest, env=fewer_env(dest, store, fewer), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120)
    shutil.copyfile(os.path.join(store, "perms.json"), os.path.join(dest, ".claude", "settings.local.json"))
    lean = os.path.join(dest, ".claude", "agents", "fewer-lean.md")
    out = re.search(r"(?m)^disallowedTools: (.*)$", open(lean).read()) if os.path.exists(lean) else None
    if r.returncode != 0 or not os.path.exists(lean) or (out and set(names) & set(n.strip() for n in out.group(1).split(","))):
        die("Fewer's lean agent in %s still leaves out one of %s after its install again (exit %d): W2 would not measure what it says %s" % (dest, ", ".join(names), r.returncode, r.stderr[-600:]))


def plugin_config(work):
    """Claude Code's folder for the runs that load Fewer's plugin: a made-up one of their own in
    WORK, beside the other runs' (clean_claude), so that no run of another setup has a plugin in
    its Claude Code's folder. Fewer looks there too: with its plugin in Claude Code's list of
    installed plugins it counts the line the plugin shows, and a plugin the settings there turn
    on is turned on in the helper `fewer web` starts."""
    return os.path.join(work, "claude-config-plugin")


def plugin_differs(config):
    """Why the Fewer plugin in CONFIG, a Claude Code folder, is not this checkout's, installed as
    a person installs it; None when it is. Read from what `claude plugin marketplace add` and
    `claude plugin install` leave there: the marketplace PLUGIN_MARKET is this checkout's folder;
    the folder's settings.json turns PLUGIN_ID on; and its list of installed plugins holds
    PLUGIN_ID once, for the user, at the version plugin/'s plugin.json says, and the copy it
    names, where Fewer looks a plugin's hooks up, has this checkout's hooks files byte for byte
    (so whether Claude Code loads the plugin from that folder or from the copy, its hooks are
    plugin/'s as they are now)."""
    def listed(*names):
        try:
            with open(os.path.join(config, *names), encoding="utf-8") as f:
                j = json.load(f)
        except (OSError, ValueError):
            return dict()
        return j if isinstance(j, dict) else dict()

    def raw(*names):
        try:
            with open(os.path.join(*names), "rb") as f:
                return f.read()
        except OSError:
            return None

    def same(a, b):
        return os.path.normcase(os.path.realpath(a)) == os.path.normcase(os.path.realpath(b))

    installs = (listed("plugins", "installed_plugins.json").get("plugins") or dict()).get(PLUGIN_ID)
    if not installs or not isinstance(installs, list):
        return "not installed"
    market = (listed("plugins", "known_marketplaces.json").get(PLUGIN_MARKET) or dict()).get("source") or dict()
    if market.get("source") != "directory" or not same(str(market.get("path")), MARKET_DIR):
        return "its marketplace %s is %s, not this checkout's folder" % (PLUGIN_MARKET, json.dumps(market))
    if (listed("settings.json").get("enabledPlugins") or dict()).get(PLUGIN_ID) is not True:
        return "that folder's settings.json does not turn it on"
    if len(installs) != 1 or installs[0].get("scope") != "user":
        return "it is installed %d times (%s), not once for the user" % (len(installs), ", ".join(str(i.get("scope")) for i in installs))
    with open(os.path.join(PLUGIN_DIR, ".claude-plugin", "plugin.json"), encoding="utf-8") as f:
        version = json.load(f).get("version")
    if installs[0].get("version") != version:
        return "its version is %s, this checkout's %s" % (installs[0].get("version"), version)
    for name in ("hooks.json", "fewer.mjs"):
        mine = raw(PLUGIN_DIR, "hooks", name)
        if mine is None or raw(str(installs[0].get("installPath")), "hooks", name) != mine:
            return "its hooks/%s is not this checkout's, byte for byte" % name
    return None


def install_plugin(work, claude):
    """Fewer's plugin for the runs that load it, installed as a person installs it into those
    runs' own Claude Code folder (plugin_config), which it returns: `claude plugin marketplace
    add` of this checkout's folder, then `claude plugin install fewer@fewer`, once in a WORK.
    Stops when the plugin there is not this checkout's (plugin_differs: a WORK begun with another
    checkout, or with plugin/ as it was before a change): its setups would measure another
    plugin. Only with a login token: without one Claude Code's own folder holds your login, and
    nothing is installed into yours."""
    if not clean_claude(work):
        die("Fewer's plugin is installed as a person installs it, into a Claude Code folder of the runs' own: its setups run only with a login token (CLAUDE_CODE_OAUTH_TOKEN or ANTHROPIC_API_KEY), so that none of your own Claude Code is touched")
    config = plugin_config(work)
    if plugin_differs(config) == "not installed":
        os.makedirs(config, exist_ok=True)
        env = clean_env()
        env["CLAUDE_CONFIG_DIR"] = config
        # (no input: with its caller's open `claude plugin marketplace add` waits)
        for words in (["plugin", "marketplace", "add", MARKET_DIR], ["plugin", "install", PLUGIN_ID]):
            r = subprocess.run([claude] + words, cwd=work, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=600)
            if r.returncode != 0:
                die("Fewer's plugin could not be installed into %s: `claude %s` ended with %d: %s %s" % (config, " ".join(words), r.returncode, r.stdout[-600:], r.stderr[-600:]))
    if why := plugin_differs(config):
        die("Fewer's plugin in %s is not this checkout's (%s): %s. Its setups would not measure what they say: use a new folder" % (config, PLUGIN_DIR, why))
    return config


def plugin_run(work, claude, args, env):
    """A run's arguments and environment changed, in place, so that it loads Fewer's plugin as a
    person's session does: Claude Code's folder is the one the plugin is installed in
    (install_plugin, which stops when the plugin there is not this checkout's), and the user's
    settings, where `claude plugin install` turns the plugin on, are read with the project's.
    Fewer is told the same folder as Claude Code's (prepare_fewer names the run's own .claude
    for a web task): a person's Fewer finds the plugin there, in the settings and in the list of
    installed plugins, and holds `fewer web` to what it finds."""
    env["CLAUDE_CONFIG_DIR"] = env["FEWER_CLAUDE_DIR"] = install_plugin(work, claude)
    at = args.index("--setting-sources") + 1
    if "user" not in args[at].split(","):
        args[at] = "user," + args[at]


def fewer_env(dest, store, fewer):
    """The environment Fewer is installed, turned on and turned off with, in a run's folder."""
    home = os.path.join(store, "home")
    os.makedirs(home, exist_ok=True)
    env = clean_env()
    env.update({"HOME": home, "FEWER_HOME": store, "FEWER_CLAUDE_DIR": os.path.join(dest, ".claude"), "FEWER_CLAUDE_BIN": stub(store),
                "PATH": os.path.dirname(fewer) + os.pathsep + env.get("PATH", "")})
    if os.name == "nt":
        # (Fewer finds the home folder there first)
        env["USERPROFILE"] = home
    return env


def prepare_fewer(dest, store, fewer, claude, web, window=None, allow=(), rules=None, nosub=False, helper_model=None, helper_window=None):
    """Fewer installed into the run's own folder (its .claude), as `fewer install` writes it, and
    the environment and settings of the run; with `window`, Claude Code's autoCompactWindow set to
    it in both settings files (fewer-short); `allow`: the task's tools allowed in both setups
    (ALLOW_MORE); `rules`: whether Fewer's agents start with the CLAUDE.md files: True for
    fewer-rules (the config line `claude_md = on`), False for fewer-norules (`claude_md = off`,
    so the install writes fewer-worker with omitClaudeMd), None for every other setup (no line:
    the default, with them since 1.3, fewer-worker without omitClaudeMd);
    `nosub`: Fewer's SubagentStart hook taken out of the installed settings (fewer-nosub);
    `helper_model`: the model Fewer's helpers and workflow agents run on (HELPER_MODEL: the config
    line `helper_model = <model>`, so the install writes fewer-worker with that `model:` line; with
    None no line, and the file names no model); `helper_window`: the compaction point of a Workflow
    script's agents (HELPER_WINDOW: the config line `helper_window = N`, so the install writes
    fewer-flow with an `autoCompactWindow: N` line and the rules name it; with None no fewer-flow)."""
    os.makedirs(store, exist_ok=True)
    with open(os.path.join(store, "config"), "w") as f:
        f.write("dna = off\nsessions = off\n" + ("" if rules is None else "claude_md = %s\n" % ("on" if rules else "off")) + ("helper_model = %s\n" % helper_model if helper_model else "")
                + ("helper_window = %s\n" % helper_window if helper_window else ""))
    claude_dir = os.path.join(dest, ".claude")
    env = fewer_env(dest, store, fewer)
    r = subprocess.run([fewer, "install", "claude", "--yes"], cwd=dest, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120)
    if r.returncode != 0 or not os.path.exists(os.path.join(claude_dir, "agents", "fewer-lean.md")):
        die("Fewer's install into %s failed (exit %d): %s %s" % (dest, r.returncode, r.stdout[-600:], r.stderr[-600:]))
    worker = os.path.join(claude_dir, "agents", "fewer-worker.md")
    # (with the CLAUDE.md files unless the setup turns them off: fewer-norules alone)
    with_md = rules is not False
    if os.path.exists(worker) and with_md == ("omitClaudeMd: true" in open(worker).read()):
        die("Fewer's install into %s wrote fewer-worker %s the CLAUDE.md files: the setup would not measure what it says" % (dest, "without" if with_md else "with"))
    # (the worker's model: its front matter's `model:` lines, the setup's one and no other, none
    # unless the setup names one)
    models = re.findall(r"(?m)^model: (.*)$", open(worker).read().split("---\n")[1]) if os.path.exists(worker) else []
    if models != ([helper_model] if helper_model else []):
        die("Fewer's install into %s wrote fewer-worker with the model %s, not %s: the setup would not measure what it says" % (dest, ", ".join(models) or "none", helper_model or "none"))
    # (the worker's compaction point: none, whatever the setup (1.3: the Agent tool's helpers keep
    # Fewer's handoff alone))
    own = isinstance(helper_window, int)
    windows = re.findall(r"(?m)^autoCompactWindow: (.*)$", open(worker).read().split("---\n")[1]) if os.path.exists(worker) else []
    if windows:
        die("Fewer's install into %s wrote fewer-worker with the compaction point %s, not none: the setup would not measure what it says" % (dest, ", ".join(windows)))
    # (a Workflow script's agents' type, fewer-flow, 1.3: only with the setup's number, its file at
    # it; the lean rules name it then, else fewer-worker)
    flow = os.path.join(claude_dir, "agents", "fewer-flow.md")
    flows = re.findall(r"(?m)^autoCompactWindow: (.*)$", open(flow).read().split("---\n")[1]) if os.path.exists(flow) else None
    want = ["%d" % helper_window] if own else None
    named = "agentType: '%s' for every" % ("fewer-flow" if own else "fewer-worker")
    if flows != want or named not in open(os.path.join(claude_dir, "agents", "fewer-lean.md")).read():
        die("Fewer's install into %s wrote fewer-flow with the compaction point %s, not %s (or its rules do not say %s): the setup would not measure what it says" % (dest, flows, want, named))
    if nosub:
        sp = os.path.join(claude_dir, "settings.json")
        s = json.load(open(sp))
        s.get("hooks", {}).pop("SubagentStart", None)
        with open(sp, "w") as f:
            json.dump(s, f, indent=2)
        if "subagent-start" in open(sp).read():
            die("Fewer's SubagentStart hook is still in %s: fewer-nosub would not measure what it says" % sp)
    perms = os.path.join(store, "perms.json")
    settings = fewer_settings(allow, window)
    with open(perms, "w") as f:
        json.dump(settings, f)
    # (the same rules in the project's own settings too, where Fewer reads them on every system:
    # on Windows it cannot see Claude Code's command line; Claude Code holds to both the same way)
    with open(os.path.join(claude_dir, "settings.local.json"), "w") as f:
        json.dump(settings, f)
    run_env = {"PATH": os.path.dirname(fewer) + os.pathsep + os.environ.get("PATH", ""), "FEWER_HOME": store, "FEWER_CLAUDE_BIN": claude,
               "FEWER_HELPER_SETTINGS": perms}
    pack = shutil.which("fewer-pack", path=os.path.dirname(fewer))
    if pack:
        run_env["FEWER_PACK_BIN"] = pack
    if web:
        run_env["FEWER_CLAUDE_DIR"] = claude_dir
    return ["--settings", perms], run_env


# (fewer-pick's check, pick_took) the config line; a made-up module as the long tasks' own (70
# pieces of varied code, about 3,000 tokens) with one line that holds the job's term; and a job
# that only reads it
PICK_LINE = "pick = on\n"
PICK_FILE, PICK_TERM = "ledger/probe.py", "RATE"
PICK_JOB = "Report the %s in %s. Change nothing." % (PICK_TERM, PICK_FILE)


def pick_took(work, store, fewer):
    """Whether PICK_LINE in a run's config (in `store`, the run's Fewer store) changes what this
    fewer gives a helper that only reads. `fewer hook agent-job`, the hook Claude Code runs before
    a helper starts, is asked twice for the same job (an Explore helper's, PICK_JOB, in a made-up
    folder of one module): with the run's config, and with that config less the line. The same
    answer twice: this fewer does not know the line, and the setup would measure fewer-plugin
    again. Asked in folders of its own under WORK, a new store each time, all taken away after:
    nothing of the run's project or store is touched, and no model is asked."""
    probe = os.path.join(work, "probe")
    project, own = os.path.join(probe, "project"), os.path.join(probe, "store")
    config = open(os.path.join(store, "config")).read()
    call = json.dumps({"hook_event_name": "PreToolUse", "tool_name": "Agent", "cwd": project, "permission_mode": "default",
                       "tool_input": {"description": "the %s of a module" % PICK_TERM, "prompt": PICK_JOB, "subagent_type": "Explore"}})
    said = []
    for line in (PICK_LINE, ""):
        if os.path.exists(probe):
            shutil.rmtree(probe)
        rnd = random.Random(4)
        write(project, PICK_FILE, '"""ledger.probe: a made-up batch."""\nimport math\n\n%s = 384\n' % PICK_TERM + "".join("\n\n" + varied(rnd) for _ in range(70)))
        os.makedirs(own)
        with open(os.path.join(own, "config"), "w") as f:
            f.write(config.replace(PICK_LINE, line))
        r = subprocess.run([fewer, "hook", "agent-job"], cwd=project, env=fewer_env(project, own, fewer), input=call, capture_output=True, text=True, timeout=120)
        said.append(r.stdout)
    shutil.rmtree(probe)
    return said[0] != said[1]


# (fewer-compact's check, compact_took) the words of the plugin's own note of the first request
# it sent compact (plugin/hooks/fewer.mjs, compactStart), and the most notes its log keeps
# (PLUGIN_LOG_MOST there: the newest)
COMPACT_NOTE = "tool descriptions are sent compact"
PLUGIN_LOG_MOST = 80


def compact_took(log):
    """Whether Fewer's plugin sent a run's start compact, by its own notes (`log`: the run's
    plugin-log.json as read): True with its note of the first request it changed, False without
    it, None where the log cannot say (a log at its most notes may have let that one go)."""
    if not isinstance(log, list):
        # (no log: the plugin noted nothing at all; a log that could not be read cannot say)
        return None if log else False
    notes = [n.get("what") or "" for n in log if isinstance(n, dict)]
    if any(COMPACT_NOTE in n for n in notes):
        return True
    return None if len(log) >= PLUGIN_LOG_MOST else False


def old_chat(dest, store, fewer, first_args, env):
    """An old chat for an old-chat setup's task to reopen: Fewer turned off in the run's folder,
    the chat begun with Claude Code (first_args: its first message), Fewer turned on again. The
    first message's run, as `claude -p --output-format json` gave it."""
    fenv = fewer_env(dest, store, fewer)

    def switch(way):
        r = subprocess.run([fewer, way], cwd=dest, env=fenv, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120)
        if r.returncode != 0:
            die("fewer %s in %s failed (exit %d): %s %s" % (way, dest, r.returncode, r.stdout[-600:], r.stderr[-600:]))

    switch("off")
    r = subprocess.run(first_args, cwd=dest, capture_output=True, text=True, timeout=600, env=env)
    try:
        first = json.loads(r.stdout)
    except ValueError:
        first = {"error": "no JSON from claude", "exit": r.returncode, "stderr": r.stderr[-2000:]}
    switch("on")
    return first


# (A3's passes, pass_facts) the words Fewer's notes are asked for with, given with and named as
# changed with in a helper's first message, and the line they stand under in its reply, lower
# case (remember.rs: ASK, MARK, for_job, HEAD); a ledger module's file, named; and the line above
# a file's whole text in what Fewer read ahead (`== FILE (N lines)` and no more: a file shown in
# outline or in part has more after it, one not shown has `== FILE: ...`)
NOTES_ASK, NOTES_GIVEN, NOTES_CHANGED = "fewer keeps your notes for the next helper", "fewer remembers this job", "Changed since those notes, so read as the job says: "
NOTES_HEAD = "notes per file"
LEDGER_NAMED = re.compile(r"(?<![A-Za-z0-9_])l(\d\d)\.py(?![A-Za-z0-9_])")
LEDGER_AHEAD = re.compile(r"(?m)^== .*?(?<![A-Za-z0-9_])l(\d\d)\.py \([^()\n]*\)$")
# a per-file note's line, by its form alone and whatever heading stands above it: a list item (or a
# bare line) that begins with a path of the made-up project (ledger/l07.py, `l07.py`, l07, in bold or
# in backticks, under any folders) and then a colon or a dash (Fewer asks for `- PATH: NOTE`)
NOTE_ITEM = re.compile(r"\s*(?:[-*+]|\d+[.)])?\s*[*_`]*(?:[\w.~-]*/)*l\d\d(?:\.py)?[*_`]*\s*(?::|-|–|—)")
# a list of that form is the helper's per-file notes (and no finding of the report) when it names at
# least this many files, or when every item holds what the job's note asks for (RATE, OWNER): the
# report's own list of the modules that divide has 8 items and none of that
NOTES_LIST_MIN = 12
NOTE_WORDS = re.compile(r"\b(?:RATE|OWNER)\b")


def notes_head(line):
    """Whether a line is the one a helper's notes stand under, `Notes per file:`, as remember.rs
    is_head reads it: alone in its line, as a heading or in bold too."""
    x = re.sub(r"[*_#`]", "", line).strip()
    return (x[:-1] if x.endswith(":") else x).rstrip().lower() == NOTES_HEAD


def without_notes(text):
    """An answer without its per-file lists of notes, the same for every setup and whatever the
    heading over them (the job asks for a one-line note after each file, then the report: the
    score reads the report; a helper's notes for Fewer's store are such a list). A list of notes
    is a run of 2 or more lines of the form NOTE_ITEM (a line set in under one is its note's own)
    that names NOTES_LIST_MIN files or more, or whose every line holds a word of the job's note
    (NOTE_WORDS), with the heading line above it (a short line that does not end in a full stop).
    All else stays, above the notes and after them; a text without such a list is as it is."""
    lines, out, i = text.split("\n"), [], 0
    while i < len(lines):
        if not NOTE_ITEM.match(lines[i]):
            out.append(lines[i])
            i += 1
            continue
        j = i
        while j < len(lines) and (NOTE_ITEM.match(lines[j]) or (lines[j][:1] in (" ", "\t") and lines[j].strip())):
            j += 1
        items = [x for x in lines[i:j] if NOTE_ITEM.match(x)]
        if len(items) >= 2 and (len(items) >= NOTES_LIST_MIN or all(NOTE_WORDS.search(x) for x in items)):
            k = len(out)
            while k and not out[k - 1].strip():
                k -= 1
            if k and len(out[k - 1]) <= 120 and not out[k - 1].rstrip().endswith(".") and not NOTE_ITEM.match(out[k - 1]):
                del out[k - 1:]
        else:
            out.extend(lines[i:j])
        i = j
    return "\n".join(out)


def pass_facts(res, store, own):
    """What one pass of A3 shows of Fewer's notes (REMEMBER), from the store and from the pass's
    own chats in the runs' Claude Code folder (the main chat's file and its helpers' under it):
    - _notes: the notes the store holds now (the lines of STORE/notes/*.jsonl; None without a
      store);
    - _ledger_read: the ledger modules its Read calls' files and its Bash commands name;
    - _ledger_ahead: the ledger modules whose whole text Fewer gave before a reply (read-ahead:
      in a chat's first message, or in what a hook added; a file given in outline is not one);
    - _ledger_other: its other calls that name the ledger folder (a Bash command with a wildcard,
      a loop or the folder alone, a Grep, a Glob: they may have read any of its files), each cut
      at 200 characters, the first 40;
    - _remember: its helpers' first messages that hold the request for notes (asked) and an
      earlier helper's notes (given), the modules those notes are of (noted) and the modules named
      there as changed since (changed), and its helpers that wrote a line `Notes per file:` (wrote).
    The four from the chats are None when the chats are not found (without a login token: never
    read from your own Claude Code's)."""
    notes = None
    if os.path.isdir(store):
        notes = 0
        for fn in glob.glob(os.path.join(glob.escape(store), "notes", "*.jsonl")):
            with open(fn, encoding="utf-8", errors="replace") as f:
                notes += sum(1 for line in f if line.strip())
    out = dict(_notes=notes, _ledger_read=None, _ledger_ahead=None, _ledger_other=None, _remember=None)
    sid = res.get("session_id")
    main = glob.glob(os.path.join(glob.escape(own), "projects", "*", glob.escape(sid) + ".jsonl")) if sid and own else []
    if not main:
        return out
    named = lambda text: set("l" + x for x in LEDGER_NAMED.findall(text))
    read, ahead, other, noted, changed, n = set(), set(), [], set(), set(), dict(asked=0, given=0, wrote=0)
    for fn in main[:1] + sorted(glob.glob(os.path.join(glob.escape(main[0][:-len(".jsonl")]), "**", "*.jsonl"), recursive=True)):
        helper, first, wrote = fn != main[0], None, False
        with open(fn, encoding="utf-8", errors="replace") as f:
            for line in f:
                try:
                    e = json.loads(line)
                except ValueError:
                    continue
                if not isinstance(e, dict):
                    continue
                if e.get("type") == "attachment":
                    ahead |= set("l" + x for x in LEDGER_AHEAD.findall("\n".join(strings(e.get("attachment")))))
                    continue
                content = e["message"].get("content") if isinstance(e.get("message"), dict) else None
                if e.get("type") == "user":
                    if first is None:
                        # (a chat's first message: a helper's is its job, with what Fewer added)
                        first = "\n".join(strings(content))
                        ahead |= set("l" + x for x in LEDGER_AHEAD.findall(first))
                        if helper:
                            n["asked"] += NOTES_ASK in first
                        if helper and NOTES_GIVEN in first:
                            n["given"] += 1
                            # (the notes, one a line `- FILE: NOTE`, then the changed files' names
                            # in one line, then the request for notes)
                            block, _, rest = first[first.find(NOTES_GIVEN):].partition(NOTES_CHANGED)
                            noted |= set("l" + x for x in re.findall(r"(?m)^- \S*?(?<![A-Za-z0-9_])l(\d\d)\.py: ", block.split(NOTES_ASK)[0]))
                            changed |= named(rest.split("\n")[0])
                    continue
                for b in content if isinstance(content, list) else []:
                    if not isinstance(b, dict):
                        continue
                    if b.get("type") == "text" and helper:
                        wrote = wrote or any(notes_head(x) for x in (b.get("text") or "").splitlines())
                    if b.get("type") != "tool_use":
                        continue
                    given = b.get("input") if isinstance(b.get("input"), dict) else dict()
                    if b.get("name") == "Read":
                        read |= named(str(given.get("file_path") or ""))
                    elif b.get("name") == "Bash":
                        c = str(given.get("command") or "")
                        read |= named(c)
                        if "ledger" in re.sub(r"ledger[/\\]l\d\d\.py", "", c):
                            other.append(c[:200])
                    elif b.get("name") in ("Grep", "Glob") and any("ledger" in x for x in strings(given)):
                        other.append(("%s %s" % (b["name"], json.dumps(given)))[:200])
        n["wrote"] += wrote
    out.update(_ledger_read=sorted(read), _ledger_ahead=sorted(ahead), _ledger_other=other[:40],
               _remember=dict(n, noted=sorted(noted), changed=sorted(changed)))
    return out


def pass_row(res):
    """One pass of A3 in short: its tokens, dollars, time, steps and score, and what it shows of
    Fewer's notes (pass_facts): the two passes side by side in A3's result (_passes)."""
    return dict(tokens=tokens(res), dollars=round(cost(res), 4), seconds=res.get("_seconds"), steps=res.get("num_turns"), score=res.get("_score"),
                notes=res.get("_notes"), read=res.get("_ledger_read"), ahead=res.get("_ledger_ahead"), other=res.get("_ledger_other"), remember=res.get("_remember"))


def pass_said(res):
    """What a pass of A3 shows of Fewer's notes, in a line of the run's own (pass_facts; ? where
    its chats were not found, - without a store)."""
    count = lambda x: "?" if x is None else len(x)
    r = res.get("_remember") or dict()
    return "notes in the store: %s; notes given to its helpers: %s; ledger files its calls name: %s, given whole ahead: %s, its other calls on the ledger: %s" % (
        "-" if res.get("_notes") is None else res["_notes"], count(r.get("noted")), count(res.get("_ledger_read")), count(res.get("_ledger_ahead")), count(res.get("_ledger_other")))


def first_pass(args, dest, store, env, facts, own, out, headroom=None):
    """A3's first pass: the task's message run once in the run's folder and store (`args`: as the
    second pass runs it after this one, a chat of its own), with what a result holds (its time,
    its helpers and agents, its calls; not the suite's check, which A2's score does not read),
    what it shows of Fewer's notes (pass_facts) and its score as A2's, saved as a result of its
    own (`out`: A3_FIRST's, so the report gives it a row); then the files of A3_CHANGED changed in
    the run's folder, the same way every time: one more small function at the end of each, with
    no division. `headroom`: WORK, for a run that goes through Headroom's wrap (headroom_wrap).
    None on your plan's usage limit."""
    t0 = time.time()
    r, cpu, mb = measured(headroom_wrap(headroom, args) if headroom else args, dest, env, 3600)
    try:
        res = wrapped_json(r) if headroom else json.loads(r.stdout)
    except ValueError:
        res = {"error": "no JSON from claude", "exit": r.returncode, "stderr": r.stderr[-2000:]}
    said = (res.get("result") or "") + (res.get("stderr") or "")
    if (res.get("is_error") or res.get("error")) and any(w in said.lower() for w in LIMIT_WORDS):
        return None
    res["_seconds"], res["_cpu_seconds"], res["_peak_mb"] = round(time.time() - t0, 1), cpu, mb
    res["_compactions"] = compactions_of(res, own)
    hp = os.path.join(store, "helpers.jsonl")
    res["_helpers"] = [json.loads(l) for l in open(hp) if l.strip()] if os.path.exists(hp) else []
    pl = os.path.join(store, "plugin-log.json")
    try:
        res["_plugin_log"] = json.load(open(pl)) if os.path.exists(pl) else None
    except ValueError:
        res["_plugin_log"] = "unreadable"
    res["_agents"] = agents_of(res, own)
    res["_replies"] = replies_text(res, own)
    res["_calls"] = calls_of(res, own) if own else None
    res.update(pass_facts(res, store, own))
    res["_score"] = score(A3_FIRST, res, facts) if not res.get("error") else "error: %s" % res["error"]
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "w") as f:
        json.dump(res, f, indent=1)
    print("%-12s %-8s %s tokens, %s steps, %.0f s, answer: %s; %s" % (os.path.basename(out)[:-len(".json")], "", "{:,}".format(tokens(res)), res.get("num_turns"), res["_seconds"],
                                                                 res["_score"], pass_said(res)), flush=True)
    if not res.get("error"):
        for tag in A3_CHANGED:
            with open(os.path.join(dest, "ledger", tag + ".py"), "a", newline="\n") as f:
                f.write("\n\ndef audit_%s(rows):\n    return len(rows)\n" % tag)
    return res


def claude_version(claude):
    """Claude Code's version, as `claude --version` says it ("2.1.332")."""
    r = subprocess.run([claude, "--version"], capture_output=True, text=True, timeout=60)
    return (r.stdout.split() or ["unknown"])[0]


def which_fewer(fewer):
    """Which Fewer a run measures, saved in its setup.json (fixed 2026-12-09): what `fewer
    --version` prints ("fewer 1.3.0", "unknown" when it does not run), the commit the benchmark's
    files are from (GITHUB_SHA when GitHub gives it, else git rev-parse HEAD in the checkout this
    file is in, else "unknown") and whether the checkout's tracked files had no change (True,
    False, or None when git does not say)."""
    try:
        r = subprocess.run([fewer, "--version"], capture_output=True, text=True, timeout=60)
        version = r.stdout.strip() if r.returncode == 0 and r.stdout.strip() else "unknown"
    except (OSError, subprocess.SubprocessError):
        version = "unknown"
    here = os.path.dirname(os.path.abspath(__file__))

    def git(*args):
        try:
            r = subprocess.run(["git", "-C", here] + list(args), capture_output=True, text=True, timeout=60)
            return r.stdout.strip() if r.returncode == 0 else None
        except (OSError, subprocess.SubprocessError):
            return None

    commit = os.environ.get("GITHUB_SHA") or git("rev-parse", "HEAD") or "unknown"
    changes = git("status", "--porcelain", "--untracked-files=no")
    return {"fewer": version, "commit": commit, "tree_clean": None if changes is None or git("rev-parse", "HEAD") is None else not changes}


def setup_of(work, claude, model, claude_md=False, fewer=None, sdk=False):
    """How the runs in WORK are made (saved with the first run; later runs must match):
    Claude Code's version, the model, whether your own Claude Code is left out, the system,
    whether the project has a CLAUDE.md (--claude-md), and which Fewer (which_fewer: its version,
    the benchmark's commit, a clean tree). A later run of another Fewer or commit does not stop:
    it is written under "also" and said, and the report says so. With `sdk` (--sdk: Claude Code
    started as a program starts it) setup.json says "sdk": true, and a folder is of one kind: the
    runs of the other kind are not added to it."""
    now = {"claude_code": claude_version(claude), "model": model, "clean": bool(clean_claude(work)), "system": platform.system(), "claude_md": claude_md}
    if sdk:
        now["sdk"] = True
    # (the login by its name, key, token or own: a later run with another does not go in)
    now["login"] = login()
    which = which_fewer(fewer) if fewer else None
    p = os.path.join(work, "setup.json")
    if os.path.exists(p):
        was = json.load(open(p))
        if "key" in (login_of(work), now["login"]) and login_of(work) != now["login"]:
            die("the runs in %s were made with the login named %s, and this one is %s: an API key's runs and the plan's are priced apart (cache writes at the five-minute price, and the plan's main chat's at the one-hour price), so they are never in one folder; use a new folder" % (work, login_of(work), now["login"]))
        if was.get("claude_code") != now["claude_code"]:
            die("the runs in %s were made with Claude Code %s, and this is %s: each Claude Code version's runs go in a folder of their own (use a new folder)" % (work, was.get("claude_code"), now["claude_code"]))
        if (was.get("model"), was.get("clean"), bool(was.get("claude_md"))) != (now["model"], now["clean"], now["claude_md"]):
            die("the runs in %s were made another way (%s); these would not compare: use a new folder" % (work, json.dumps(was)))
        if bool(was.get("sdk")) != sdk:
            die("the runs in %s were made %s --sdk (Claude Code started as a program starts it): the two kinds are never mixed; use a new folder" % (work, "with" if was.get("sdk") else "without"))
        if which and "fewer" in was and (was.get("fewer"), was.get("commit"), was.get("tree_clean")) != (which["fewer"], which["commit"], which["tree_clean"]):
            if which not in was.setdefault("also", []):
                was["also"].append(which)
                with open(p, "w") as f:
                    json.dump(was, f, indent=1)
            print("These runs go into %s, made before by %s at commit %s: this one is %s at commit %s%s." % (work, was["fewer"], was["commit"], which["fewer"], which["commit"], " (changed files)" if which["tree_clean"] is False else ""), flush=True)
    else:
        now.update(which or {})
        with open(p, "w") as f:
            json.dump(now, f, indent=1)
    return now


# ---------------------------------------------------------------------------- the other tools

def fetch(url, dest):
    import urllib.request
    with urllib.request.urlopen(url, timeout=600) as r, open(dest, "wb") as f:
        shutil.copyfileobj(r, f)


def exe(name):
    return name + (".exe" if os.name == "nt" else "")


def tool_paths(work):
    td = os.path.join(work, "tools")
    hr = os.path.join(td, "headroom", "Scripts" if os.name == "nt" else "bin", exe("headroom"))
    rh = os.path.join(td, "rtk-home", ".claude")
    return {"rtk": os.path.join(td, "rtk", exe("rtk")), "rtk_md": os.path.join(rh, "RTK.md"), "rtk_settings": os.path.join(rh, "settings.json"),
            "caveman": os.path.join(td, "caveman"), "headroom": hr, "context-mode": os.path.join(td, "context-mode")}


def plugin_root(repo, name):
    """Where a plugin lives in its marketplace's repository (the `source` its marketplace.json
    gives it): what `claude plugin install` loads, here given to --plugin-dir."""
    try:
        m = json.load(open(os.path.join(repo, ".claude-plugin", "marketplace.json")))
    except (OSError, ValueError):
        return repo
    for p in m.get("plugins") or []:
        if p.get("name") == name and isinstance(p.get("source"), str):
            return os.path.normpath(os.path.join(repo, (m.get("metadata") or {}).get("pluginRoot") or "", p["source"]))
    return repo


def python_version(py):
    """A Python's version as "3.13" ("" when it does not run)."""
    try:
        return subprocess.run([py, "-c", "import sys; print('%d.%d' % sys.version_info[:2])"], capture_output=True, text=True, timeout=60).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def tools(work, only=None):
    """The other tools, in the versions pinned above, into WORK/tools (each once; `only`: just
    those setups'): RTK's release file (checked against its checksums.txt) and what its
    `rtk init -g` sets up, in a home of its own; Caveman at its tag; Headroom from PyPI in a
    Python 3.13 of its own; context-mode's npm package (checked against the registry's sha512)."""
    import base64, hashlib, platform, tarfile, zipfile
    want = [s for s in OTHERS if s != "concise" and (not only or s in only)]
    tp = tool_paths(work)
    td = os.path.join(work, "tools")
    os.makedirs(td, exist_ok=True)
    tmp = os.path.join(td, "download")
    os.makedirs(tmp, exist_ok=True)
    if "rtk" in want and not os.path.exists(tp["rtk_md"]):
        m = platform.machine().lower()
        target = {("Linux", "x86_64"): "x86_64-unknown-linux-musl", ("Linux", "aarch64"): "aarch64-unknown-linux-musl", ("Linux", "arm64"): "aarch64-unknown-linux-musl",
                  ("Darwin", "arm64"): "aarch64-apple-darwin", ("Darwin", "x86_64"): "x86_64-apple-darwin", ("Windows", "amd64"): "x86_64-pc-windows-msvc"}.get((platform.system(), m))
        if not target:
            die("no RTK %s for %s on %s" % (RTK_VERSION, platform.system(), m))
        name = "%s-%s.%s" % (RTK_EDITION, target, "zip" if os.name == "nt" else "tar.gz")
        base = "https://github.com/rtk-ai/rtk/releases/download/v%s/" % RTK_VERSION
        fetch(base + name, os.path.join(tmp, name))
        fetch(base + "checksums.txt", os.path.join(tmp, "rtk-checksums.txt"))
        sums = [l.split() for l in open(os.path.join(tmp, "rtk-checksums.txt")) if l.strip()]
        got = hashlib.sha256(open(os.path.join(tmp, name), "rb").read()).hexdigest()
        if [x[0] for x in sums if x[-1].lstrip("*") == name] != [got]:
            die("RTK's download does not match its checksums.txt")
        out = os.path.dirname(tp["rtk"])
        os.makedirs(out, exist_ok=True)
        if name.endswith(".zip"):
            with zipfile.ZipFile(os.path.join(tmp, name)) as z:
                member = next(n for n in z.namelist() if os.path.basename(n) == exe("rtk"))
                with z.open(member) as src, open(tp["rtk"], "wb") as dst:
                    shutil.copyfileobj(src, dst)
        else:
            with tarfile.open(os.path.join(tmp, name)) as t:
                member = next(x for x in t.getmembers() if os.path.basename(x.name) == "rtk" and x.isfile())
                with t.extractfile(member) as src, open(tp["rtk"], "wb") as dst:
                    shutil.copyfileobj(src, dst)
            os.chmod(tp["rtk"], 0o755)
        # (`rtk init -g`, its README's line, in a home of its own: the hook and the instructions
        # it sets up there are what a run loads. --auto-patch: no terminal to be asked in)
        home = os.path.join(td, "rtk-home")
        os.makedirs(home, exist_ok=True)
        env = dict(os.environ, HOME=home, USERPROFILE=home, RTK_TELEMETRY_DISABLED="1", PATH=out + os.pathsep + os.environ.get("PATH", ""))
        env.pop("CLAUDE_CONFIG_DIR", None)
        for more in (["--auto-patch"], []):
            if not os.path.exists(tp["rtk_md"]):
                subprocess.run([tp["rtk"], "init", "-g"] + more, env=env, stdin=subprocess.DEVNULL, capture_output=True, timeout=120)
        if not os.path.exists(tp["rtk_md"]):
            die("RTK's init wrote no RTK.md")
        print("RTK %s (%s)" % (RTK_VERSION, name), flush=True)
    if "caveman" in want and not os.path.exists(tp["caveman"]):
        subprocess.run(["git", "clone", "-q", "--depth", "1", "--branch", CAVEMAN_TAG, "https://github.com/JuliusBrussee/caveman", tp["caveman"]], check=True)
        print("Caveman %s" % CAVEMAN_TAG, flush=True)
    venv = os.path.join(td, "headroom")
    if "headroom" in want and not os.path.exists(os.path.join(venv, "installed")):
        # (the Python its README installs it with, HEADROOM_PYTHON: the one BENCH_HEADROOM_PYTHON
        # names, else python3.13 on PATH, else this one; never another version, whose packages
        # would be other ones. --clear: a folder without `installed` is one left half made)
        base = os.environ.get("BENCH_HEADROOM_PYTHON") or shutil.which("python" + HEADROOM_PYTHON) or sys.executable
        if (have := python_version(base)) != HEADROOM_PYTHON:
            die("Headroom's README installs it with Python %s, and %s is %s: put python%s on PATH, or name one with BENCH_HEADROOM_PYTHON" % (
                HEADROOM_PYTHON, base, "Python " + have if have else "not a Python that runs", HEADROOM_PYTHON))
        subprocess.run([base, "-m", "venv", "--clear", venv], check=True)
        py = os.path.join(venv, "Scripts" if os.name == "nt" else "bin", exe("python"))
        subprocess.run([py, "-m", "pip", "install", "-q", "--disable-pip-version-check", "headroom-ai[%s]==%s" % (HEADROOM_EXTRAS, HEADROOM_VERSION)], check=True)
        open(os.path.join(venv, "installed"), "w").write(HEADROOM_VERSION + "\n")
        print("Headroom %s [%s]" % (HEADROOM_VERSION, HEADROOM_EXTRAS), flush=True)
    if "context-mode" in want and not os.path.exists(tp["context-mode"]):
        import urllib.request
        meta = json.load(urllib.request.urlopen("https://registry.npmjs.org/context-mode/%s" % CONTEXT_MODE_VERSION, timeout=120))
        tgz = os.path.join(tmp, "context-mode.tgz")
        fetch(meta["dist"]["tarball"], tgz)
        algo, digest = meta["dist"]["integrity"].split("-", 1)
        if algo != "sha512" or base64.b64encode(hashlib.sha512(open(tgz, "rb").read()).digest()).decode() != digest:
            die("context-mode's download does not match the npm registry's sha512")
        x = os.path.join(tmp, "context-mode")
        with tarfile.open(tgz) as t:
            try:
                t.extractall(x, filter="data")
            except TypeError:
                # (Python before 3.12 has no filter; the archive was checked above)
                t.extractall(x)
        shutil.move(os.path.join(x, "package"), tp["context-mode"])
        print("context-mode %s" % CONTEXT_MODE_VERSION, flush=True)
    shutil.rmtree(tmp, ignore_errors=True)
    return 0


def node_ok(major, minor):
    """Whether node of that version or later is on PATH (context-mode's and Caveman's hooks)."""
    node = shutil.which("node")
    if not node:
        return False
    v = subprocess.run([node, "--version"], capture_output=True, text=True).stdout.strip().lstrip("v").split(".")
    return [int(x) for x in v[:2] if x.isdigit()] >= [major, minor]


def other_setup(s, work, store, args, env, windows=None):
    """A run with one of the other tools on its defaults, as the tool's own install sets up
    Claude Code, loaded for this run only: its flags and environment go into args and env, and
    the tools of its own a `-p` run must be allowed (nothing can be asked) are returned (on
    Windows, `windows` as in allowed, a Bash rule with its PowerShell twin, as Fewer's has)."""
    tp = tool_paths(work)
    if s == "concise":
        args += ["--settings", json.dumps({"outputStyle": "Concise"})]
    elif s == "rtk":
        data = os.path.join(store, "rtk")
        os.makedirs(data, exist_ok=True)
        # (the hook as `rtk init -g` wrote it into its own home's settings.json; were none
        # written there, the hook its documentation gives; and its RTK.md, which its init has
        # CLAUDE.md load)
        try:
            made = json.load(open(tp["rtk_settings"])).get("hooks")
        except (OSError, ValueError):
            made = None
        hooks = made or {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": '"%s" hook claude' % tp["rtk"]}]}]}
        args += ["--settings", json.dumps({"hooks": hooks}), "--append-system-prompt", open(tp["rtk_md"]).read()]
        # (RTK_SUPPRESS_HOOK_WARNING: its hook is loaded for the run, not installed, so rtk would
        # say "No hook installed" in the output; an installed rtk does not. Its own files: in the
        # run's folder, not yours)
        env.update({"PATH": os.path.dirname(tp["rtk"]) + os.pathsep + env.get("PATH", ""), "RTK_TELEMETRY_DISABLED": "1", "RTK_SUPPRESS_HOOK_WARNING": "1",
                    "RTK_DB_PATH": os.path.join(data, "history.db"), "RTK_TEE_DIR": os.path.join(data, "tee"), "RTK_AUDIT_DIR": os.path.join(data, "audit")})
        return twinned(["Bash(rtk:*)"], windows)
    elif s == "caveman":
        args += ["--plugin-dir", plugin_root(tp["caveman"], "caveman")]
    elif s == "headroom":
        # (its README's way for a coding agent, `headroom wrap claude`: the run's command goes
        # through headroom_wrap. wrap writes into the person's home (~/.headroom, and its model
        # into ~/.cache/huggingface) and registers its MCP server for the person (`claude mcp
        # add -s user`): so Headroom's runs get a home of their own inside WORK, and a Claude
        # Code folder in it: nothing of your real home is touched, and that server never reaches
        # the other setups' runs. Claude Code 2.1.332 starts a person's MCP server only when it
        # loads the person's settings, so these runs name them too (--setting-sources: without
        # "user" the run starts with no MCP server at all); that folder holds only what wrap and
        # Claude Code put there. Headroom's upload of anonymous usage numbers is off; PATH: the
        # claude wrap runs is the one this benchmark runs)
        home = os.path.join(work, "tools", "headroom-home")
        os.makedirs(home, exist_ok=True)
        args[args.index("--setting-sources") + 1] = "user,project,local"
        env.update({"HOME": home, "USERPROFILE": home, "CLAUDE_CONFIG_DIR": os.path.join(home, ".claude"), "HEADROOM_BEACON": "off",
                    "PATH": os.path.dirname(args[0]) + os.pathsep + env.get("PATH", "")})
        # (its MCP server's tools, headroom_compress, headroom_retrieve and headroom_stats. The
        # 13th tool of a request, headroom_retrieve under no mcp__ name, is not Claude Code's:
        # the proxy adds it to each request and answers its calls itself, so nothing allows it)
        return ["mcp__headroom"]
    elif s == "context-mode":
        args += ["--plugin-dir", plugin_root(tp["context-mode"], "context-mode")]
        env["CONTEXT_MODE_DATA_DIR"] = os.path.join(store, "context-mode")
        return ["mcp__plugin_context-mode_context-mode"]
    return []


def headroom_wrap(work, argv):
    """A `claude ...` command as Headroom's README starts Claude Code: `headroom wrap claude`,
    Claude Code's own arguments after `--` (wrap hands them on unchanged). wrap starts Headroom's
    proxy on the port, or uses the one running there, registers its MCP server with Claude Code,
    and runs the claude on PATH with ANTHROPIC_BASE_URL at the proxy and ENABLE_TOOL_SEARCH=true."""
    return [tool_paths(work)["headroom"], "wrap", "claude", "--port", str(HEADROOM_PORT), "--"] + argv[1:]


def wrapped_json(r):
    """The result of a run through `headroom wrap claude` (r: the ended process): Claude Code's
    JSON, the last line printed that is a JSON object, and in "_wrap" what wrap itself printed
    before it (some 14 lines: where its proxy is, whether it started one; not the line that
    repeats the arguments). With no such line, the "no JSON from claude" every setup's run gets,
    wrap's own lines before Claude Code's stderr: wrap says its errors on stdout. And an error
    too when wrap did not say it sent Claude Code to its proxy on HEADROOM_PORT: where wrap
    cannot listen on the port it takes the next one by itself, and the run went through a proxy
    this program did not warm up and does not stop."""
    said = r.stdout
    if isinstance(r.args, list) and "--" in r.args:
        # (a task's message may be of several lines: the arguments as wrap repeats them, cut whole)
        said = said.replace("Extra args: " + " ".join(r.args[r.args.index("--") + 1:]), "")
    lines = [l.strip() for l in said.splitlines()]
    for i in range(len(lines) - 1, -1, -1):
        if lines[i].startswith("{"):
            try:
                res = json.loads(lines[i])
            except ValueError:
                continue
            if isinstance(res, dict):
                own = [l for l in lines[:i] if l and not l.startswith(("Extra args:", "{"))]
                at = "ANTHROPIC_BASE_URL=http://127.0.0.1:%d" % HEADROOM_PORT
                if not any(l == at or l.startswith(at + " ") for l in own):
                    return {"error": "Headroom's wrap did not send Claude Code to its proxy on port %d" % HEADROOM_PORT, "exit": r.returncode, "stderr": "\n".join(own)[-2000:]}
                res["_wrap"] = own
                return res
    return {"error": "no JSON from claude", "exit": r.returncode, "stderr": ("\n".join(l for l in lines if l and not l.startswith("Extra args:")) + "\n" + r.stderr)[-2000:]}


def port_open(port):
    import socket
    try:
        socket.create_connection(("127.0.0.1", port), timeout=1).close()
        return True
    except OSError:
        return False


def port_free(port):
    """Whether a program could start listening on the port now, by the test Headroom's wrap
    makes before it starts its proxy (a plain bind): nothing listens there, and nothing stopped
    listening there in the last minute or so (the system keeps such a port for a while)."""
    import socket
    try:
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
            sock.bind(("127.0.0.1", port))
        return True
    except OSError:
        return False


def headroom_health():
    """What Headroom's proxy says of itself (its /health: its checks, and its pid for a caller on
    this computer), None when none answers on the port."""
    import urllib.request
    try:
        # (no proxy of the system's between this program and 127.0.0.1)
        with urllib.request.build_opener(urllib.request.ProxyHandler(dict())).open("http://127.0.0.1:%d/health" % HEADROOM_PORT, timeout=10) as r:
            h = json.load(r)
    except (OSError, ValueError):
        return None
    return h if isinstance(h, dict) else None


def headroom_warm(work, args, env):
    """Headroom's proxy up and warm before a measured run of it (args, env: the run's). One
    `Say ok.` through `headroom wrap claude`, in a folder of its own with the run's arguments
    and environment, starts the proxy as a person's first `headroom wrap claude` does; then the
    wait until its Kompress model has loaded: wrap is back some 6 s after the start with the
    model still loading (10 s more on a Mac, its download among them), and a run measured
    meanwhile would be one partly without it. Once in a `bench.py run`, before its first
    Headroom run with no result yet; again when the proxy has stopped since (one that wrap
    started stops by itself 15 minutes after its last use, and wrap would start a cold one for
    the run). The warm-up's own result is saved as WORK/tools/headroom-warmup.json, not among
    the runs. False on your plan's usage limit."""
    if port_open(HEADROOM_PORT):
        if HEADROOM_WARMUPS:
            return True
        die("port %d is in use, and Headroom's proxy for these runs is started there by its own `wrap`: stop what listens there first (a Headroom proxy an earlier run left stops by itself 15 minutes after its last use)" % HEADROOM_PORT)
    # (a port a proxy has just left, an earlier `run`'s: the system gives it out again within a
    # minute or so. Waited for: wrap would not wait, and would start its proxy on the next port)
    end = time.time() + 120
    while not port_free(HEADROOM_PORT):
        if time.time() > end:
            die("port %d cannot be listened on, and Headroom's proxy for these runs is started there by its own `wrap`" % HEADROOM_PORT)
        time.sleep(1)
    td = os.path.join(work, "tools")
    cwd = os.path.join(td, "headroom-warmup")
    os.makedirs(cwd, exist_ok=True)
    t0 = time.time()
    HEADROOM_WARMUPS.append(t0)
    try:
        res = wrapped_json(subprocess.run(headroom_wrap(work, args[:1] + ["-p", WARMUP] + args[3:]), cwd=cwd, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=1800))
    except subprocess.TimeoutExpired:
        die("Headroom's warm-up (`headroom wrap claude -- -p \"%s\"`) did not end in 30 minutes" % WARMUP)
    with open(os.path.join(td, "headroom-warmup.json"), "w") as f:
        json.dump(res, f, indent=1)
    if res.get("error"):
        die("Headroom's warm-up (`headroom wrap claude -- -p \"%s\"`) failed: %s (exit %s). What it printed last: %s" % (WARMUP, res["error"], res.get("exit"), " | ".join(res["stderr"].strip().splitlines()[-8:])))
    if res.get("is_error") and any(w in (res.get("result") or "").lower() for w in LIMIT_WORDS):
        return False
    t1 = time.time()
    while True:
        h = headroom_health()
        detail = (((h or dict()).get("checks") or dict()).get("kompress") or dict()).get("detail") if h else "no answer on port %d" % HEADROOM_PORT
        if detail == "loaded":
            break
        if detail == "warm failed" or time.time() > t1 + HEADROOM_PATIENCE:
            die("Headroom's Kompress model did not load (its proxy's /health says \"%s\", %d s after the warm-up): its runs would be measured without it. The proxy's log: %s" % (
                detail, time.time() - t1, os.path.join(env["HOME"], ".headroom", "logs", "proxy-%d.log" % HEADROOM_PORT)))
        time.sleep(2)
    print("Headroom warmed up: one \"%s\" through `headroom wrap claude` (%s tokens, $%.2f, %.0f s, %s: %s), its Kompress model loaded %.0f s later" % (
        WARMUP, "{:,}".format(tokens(res)), res.get("total_cost_usd") or 0, t1 - t0, "an error" if res.get("is_error") else "answer", (res.get("result") or "")[:200], time.time() - t1), flush=True)
    return True


def headroom_stop(work):
    """After the runs: stops the Headroom proxy this run's warm-ups started, one that did not
    come up warm too (by the pid it says at /health; it ends within 3 s of the signal), and
    copies its log, which wrap has it write in Headroom's home, to WORK/tools/headroom-proxy.log."""
    import signal
    pid = ((headroom_health() or dict()).get("config") or dict()).get("pid") if HEADROOM_WARMUPS else None
    if isinstance(pid, int):
        try:
            os.kill(pid, signal.SIGTERM)
        except OSError:
            pass
        end = time.time() + 15
        while port_open(HEADROOM_PORT) and time.time() < end:
            time.sleep(0.2)
    log = os.path.join(work, "tools", "headroom-home", ".headroom", "logs", "proxy-%d.log" % HEADROOM_PORT)
    try:
        shutil.copyfile(log, os.path.join(work, "tools", "headroom-proxy.log"))
    except OSError:
        # (no log: no proxy was started in this folder)
        pass


def run(work, argv):
    tasks, runs, setups, model, version, claude_md, sdk = list(MAIN), 3, list(SETUPS), MODEL, None, False, False
    it = iter(argv)
    for a in it:
        if a == "--claude-md":
            claude_md = True
        elif a == "--sdk":
            sdk = True
        elif a == "--tasks":
            tasks = next(it, "").split(",")
        elif a == "--runs":
            runs = int(next(it, "3"))
        elif a == "--setups":
            setups = next(it, "").split(",")
        elif a == "--model":
            model = next(it, MODEL)
        elif a == "--claude-code":
            version = next(it, "") or die("--claude-code takes a version: 2.1.332")
        else:
            die("unknown argument %s" % a)
    if bad := [t for t in tasks if t not in TASKS and t not in LONG] + [s for s in setups if s not in ALL_SETUPS]:
        die("unknown task or setup: %s (tasks: %s; setups: %s)" % (", ".join(bad), ", ".join(list(TASKS) + list(LONG)), ", ".join(ALL_SETUPS)))
    # (a login set to nothing is no login: GitHub's workflow sets the one it was not asked for to
    # nothing. It is taken out here, so that nothing a run starts inherits the empty name.)
    for k in LOGINS:
        if os.environ.get(k) == "":
            del os.environ[k]
    login()
    if others := [s for s in setups if s in OTHERS]:
        if login() == "key":
            # (Claude Code gives an API key to every hook and MCP server it starts, the other
            # tools' own too, and the plan's token to none; none of them was run with a key)
            die("the other tools (%s) are not run with an API key: Claude Code gives a key to every hook and MCP server it starts, theirs too, and a login token to none. Run them with CLAUDE_CODE_OAUTH_TOKEN (claude setup-token)" % ", ".join(others))
        if not clean_claude(work):
            die("the other tools run only with a login token (CLAUDE_CODE_OAUTH_TOKEN), so that none of your own Claude Code is touched")
        tp = tool_paths(work)
        here = {"rtk": tp["rtk_md"], "caveman": tp["caveman"], "headroom": os.path.join(work, "tools", "headroom", "installed"), "context-mode": tp["context-mode"]}
        if missing := [s for s in others if s != "concise" and not os.path.exists(here[s])]:
            die("fetch the other tools first: python3 bench/bench.py tools %s (missing: %s)" % (work, ", ".join(missing)))
        if "context-mode" in others and not node_ok(24, 15):
            die("context-mode needs Node.js 24.15 or later on PATH")
        if "caveman" in others and not node_ok(22, 13):
            die("Caveman needs Node.js 22.13 or later on PATH")
    if sdk and any(s == "headroom" or s in OLD_SETUPS for s in setups):
        die("--sdk is not for headroom (its wrap hands Claude Code its own input) or fewer-old (its first chat is begun with -p): leave them out")
    if sdk and "A3" in tasks:
        die("--sdk is not for A3 (its first pass is started with -p): leave A3 out")
    if any(s in CLEAR_SETUPS for s in setups) and tasks != ["L3"]:
        die("fewer-clear is for the workday only: --tasks L3")
    if any(s in AUTO_SETUPS for s in setups) and tasks != ["L3"]:
        die("fewer-auto is for the workday only: --tasks L3")
    if any(s in RULES_SETUPS + NORULES_SETUPS for s in setups) and not claude_md:
        die("%s needs a project with a CLAUDE.md for its agents to load: add --claude-md" % " and ".join(s for s in setups if s in RULES_SETUPS + NORULES_SETUPS))
    if "A3" in tasks and any(s in OLD_SETUPS for s in setups):
        die("A3 asks again in a fresh chat: not with fewer-old, which reopens an old one")
    # (M2 reads L1's files: made with the long tasks')
    long = any(t in LONG or t in ("M2",) + LONG_AGENTS for t in tasks)
    claude = shutil.which("claude") or die("Claude Code (claude) is not on PATH")
    # (the version asked for, before anything is made: runs of another would go under its name)
    if version and (have := claude_version(claude)) != version:
        die("the claude on PATH is Claude Code %s, not the %s asked for (--claude-code): install that version first" % (have, version))
    fewer = os.environ.get("FEWER_BIN") or shutil.which("fewer")
    if any(s.startswith("fewer") for s in setups) and not fewer:
        die("Fewer (fewer) is not on PATH: install it, or name it with FEWER_BIN")
    # (Fewer's plugin, installed for its setups' runs before anything is made: only with a login
    # token, and a folder whose plugin is another checkout's stops here; each run checks again)
    if any(s in AUTO_SETUPS + PLUGIN_SETUPS for s in setups):
        install_plugin(work, claude)
    # (fewer-compact: the plugin the runs load holds the compact start, said before any run)
    if any(s in COMPACT_SETUPS for s in setups) and COMPACT_NOTE not in open(os.path.join(PLUGIN_DIR, "hooks", "fewer.mjs"), encoding="utf-8").read():
        die("Fewer's plugin in %s does not send the start compact (no \"%s\" in its hooks/fewer.mjs): fewer-compact would not measure what it says" % (PLUGIN_DIR, COMPACT_NOTE))
    # (fewer-busy: the plugin the runs load reads the busy line, said before any run)
    if any(s in BUSY_SETUPS for s in setups) and BUSY_LINE not in open(os.path.join(PLUGIN_DIR, "hooks", "fewer.mjs"), encoding="utf-8").read():
        die("Fewer's plugin in %s does not know the line `busy = compact` (no \"%s\" in its hooks/fewer.mjs): fewer-busy would not measure what it says" % (PLUGIN_DIR, BUSY_LINE))
    # (and the size it starts from, where a setup writes one)
    if any(line.startswith("busy_at") for s in setups if s in BUSY for line in BUSY[s]) and BUSY_AT_LINE not in open(os.path.join(PLUGIN_DIR, "hooks", "fewer.mjs"), encoding="utf-8").read():
        die("Fewer's plugin in %s does not know the line `busy_at = N` (no \"%s\" in its hooks/fewer.mjs): fewer-busy-fresh would not measure what it says" % (PLUGIN_DIR, BUSY_AT_LINE))
    # (and `busy = off` read as off, where a setup writes it)
    if "busy = off" in [line for s in setups if s in BUSY for line in BUSY[s]] and BUSY_OFF_LINE not in open(os.path.join(PLUGIN_DIR, "hooks", "fewer.mjs"), encoding="utf-8").read():
        die("Fewer's plugin in %s does not read the line `busy = off` as off (no \"%s\" in its hooks/fewer.mjs): fewer-nobusy would not measure what it says" % (PLUGIN_DIR, BUSY_OFF_LINE))
    # (fewer-deep-thinking: the plugin the runs load reads `main_thinking`, said before any run)
    if "fewer-deep-thinking" in setups and THINKING_LINE not in open(os.path.join(PLUGIN_DIR, "hooks", "fewer.mjs"), encoding="utf-8").read():
        die("Fewer's plugin in %s does not know the line `main_thinking = N` (no \"%s\" in its hooks/fewer.mjs): fewer-deep-thinking would not measure what it says" % (PLUGIN_DIR, THINKING_LINE))
    # (fewer-deep and fewer-deep-thinking: the plugin the runs load reads `main_memory_beta`)
    if any(s in DEEP_SETUPS for s in setups) and BETA_LINE not in open(os.path.join(PLUGIN_DIR, "hooks", "fewer.mjs"), encoding="utf-8").read():
        die("Fewer's plugin in %s does not know the line `main_memory_beta = on` (no \"%s\" in its hooks/fewer.mjs): the deep setups would not measure what they say" % (PLUGIN_DIR, BETA_LINE))
    project = os.path.join(work, "project")
    if not os.path.exists(project):
        facts = make_project(project, long)
        if claude_md:
            # (not committed: the project's history, and T7's last commit, stay the same)
            write(project, "CLAUDE.md", PROJECT_RULES)
        with open(os.path.join(work, "facts.json"), "w") as f:
            json.dump(facts, f, indent=1)
        print("made the project in %s" % project, flush=True)
    if os.path.exists(os.path.join(project, "CLAUDE.md")) != claude_md:
        die("the project in %s was made %s a CLAUDE.md: use a new folder %s --claude-md" % (work, "with" if not claude_md else "without", "with" if claude_md else "without"))
    facts = json.load(open(os.path.join(work, "facts.json")))
    if long and "L1" not in facts:
        die("the project in %s was made without the long tasks' files: use a new folder for them" % work)
    if missing := [t for t in tasks if (t in MULTI or t in ("W1", "W2")) and t not in facts]:
        die("the project in %s was made before %s: use a new folder for them" % (work, ", ".join(missing)))
    how = setup_of(work, claude, model, claude_md, fewer, sdk)
    if sdk:
        print("--sdk: every setup's Claude Code is started as a program starts it (stream-json on its input and output)", flush=True)
    print("Claude Code %s, %s, %s" % (how["claude_code"], how["model"], "none of your own Claude Code loaded" if how["clean"] else "your own login and Claude Code setup (no login token given)"), flush=True)
    try:
        return run_all(work, tasks, runs, setups, model, claude, fewer, project, facts, sdk)
    finally:
        # (Headroom's proxy, which its `wrap` leaves running between its runs: headroom_warm)
        if "headroom" in setups:
            headroom_stop(work)


LIMIT_WORDS = ("usage limit", "limit reached", "rate limit", "out of extra usage")


def tree_rss(root):
    """The resident memory (bytes) of process ROOT and all its descendants now, from Linux's /proc
    (each process's stat: its parent and its resident pages)."""
    kids, rss, page = {}, {}, os.sysconf("SC_PAGE_SIZE")
    for d in os.listdir("/proc"):
        if d.isdigit():
            try:
                with open("/proc/%s/stat" % d) as f:
                    st = f.read()
            except OSError:
                continue
            # (after the name in parentheses: state, parent, ..., the 24th field, resident pages)
            rest = st[st.rfind(")") + 2:].split()
            if len(rest) > 21:
                kids.setdefault(int(rest[1]), []).append(int(d))
                rss[int(d)] = int(rest[21]) * page
    total, todo = 0, [root]
    while todo:
        p = todo.pop()
        total += rss.get(p, 0)
        todo += kids.get(p, [])
    return total


# (a web task: the person's yes at Claude Code's question, as the claude setup has it with
# --allowedTools; the fewer setups get it too, with --sdk and without: since 1.3 Fewer's own web
# reading reads a site only where a rule allows Claude Code's WebFetch for it, and W1's long chat
# is driven by a program in every mode (stream-json), where `fewer web` refuses by design, so a
# plain run of it had no web tool)
SDK_WEB = ["WebFetch", "WebSearch"]


def sdk_argv(argv):
    """A task's arguments (claude, -p, the message, --output-format json, then the rest) as a
    program starts Claude Code: the message is no argument, it goes in on stdin (sdk_input), and
    the answer comes out as stream-json."""
    return [argv[0], "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"] + argv[5:]


def sdk_input(message):
    """The message as a program sends it: one stream-json line, a user message of one text."""
    return json.dumps({"type": "user", "message": {"role": "user", "content": [{"type": "text", "text": message}]}}) + "\n"


def sdk_json(r):
    """The result of a run started by sdk_argv: the last `result` event of its stream, which holds
    what `--output-format json` holds (result, usage, num_turns, total_cost_usd, session_id).
    ValueError where the stream has none, as json.loads gives for output that is no JSON."""
    for line in reversed(r.stdout.splitlines()):
        if line.startswith("{"):
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if isinstance(e, dict) and e.get("type") == "result":
                return e
    raise ValueError("no result event in the stream")


def measured(argv, cwd, env, timeout, stdin_text=None):
    """subprocess.run(argv, capture_output=True, text=True), and what the run took of the computer:
    the CPU seconds of it and of the processes it started and waited for (getrusage of the
    children; None on Windows; with `stdin_text`, that text is sent on its input and the input closed), and on Linux the most memory it and its processes held at once
    (MB: their resident memory added up, read every 0.2 s; None elsewhere). A process that left
    the run's tree (a daemon) is not counted in either."""
    before = resource.getrusage(resource.RUSAGE_CHILDREN) if resource else None
    p = subprocess.Popen(argv, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, **({} if stdin_text is None else dict(stdin=subprocess.PIPE)))
    peak, stop = [0], threading.Event()

    def watch():
        while not stop.wait(0.2):
            try:
                peak[0] = max(peak[0], tree_rss(p.pid))
            except (OSError, ValueError):
                pass

    watcher = threading.Thread(target=watch, daemon=True) if os.path.isdir("/proc/self") else None
    if watcher:
        watcher.start()
    try:
        out, err = p.communicate(input=stdin_text, timeout=timeout)
    except subprocess.TimeoutExpired:
        p.kill()
        p.communicate()
        raise
    finally:
        stop.set()
    after = resource.getrusage(resource.RUSAGE_CHILDREN) if resource else None
    cpu = round(after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime, 1) if resource else None
    return subprocess.CompletedProcess(argv, p.returncode, out, err), cpu, (round(peak[0] / 2**20) if watcher else None)


def workday(args, dest, env, clear):
    """L3: the workday's messages typed one at a time into one running Claude Code (each once the
    last one's answer came), and with clear /clear before each task but the first. Each message's
    own tokens, steps, dollars and answer; the sessions it ran in; None when the plan's usage limit
    stopped it."""
    import queue
    import threading
    p = subprocess.Popen(args, cwd=dest, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    q = queue.Queue()

    def pump():
        for line in p.stdout:
            q.put(line)
        q.put(None)

    threading.Thread(target=pump, daemon=True).start()
    errs = []
    threading.Thread(target=lambda: errs.append(p.stderr.read()), daemon=True).start()
    msgs, sessions, answers, last, stop = [], [], dict(), dict(), None
    # (each result says its chat's tokens and dollars so far, Claude Code 2.1.332: a message's own
    # are the rise since the last one in the same chat; a /clear starts a new chat at nothing)
    so_far = dict()

    autos = []

    def send(text):
        """One message in; its result event (None: claude ended, or no answer within an hour).
        Where Fewer's plugin held the message back for a fresh chat (fewer-auto), the answer is the
        resent message's: the drop's result and the /clear's own empty one are passed over."""
        p.stdin.write(json.dumps(dict(type="user", message=dict(role="user", content=text))) + "\n")
        p.stdin.flush()
        end = time.time() + 3600
        held = False
        while time.time() < end:
            try:
                line = q.get(timeout=max(1, end - time.time()))
            except queue.Empty:
                return None
            if line is None:
                return None
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("session_id") and e["session_id"] not in sessions:
                sessions.append(e["session_id"])
            if e.get("type") == "result":
                said = e.get("result") or ""
                if said.startswith(AUTO_DROPPED):
                    held = True
                    continue
                if held and not said.strip() and not e.get("is_error"):
                    continue
                autos.append(held)
                return e
        return None

    for k, task in enumerate(WORKDAY):
        if clear and k:
            if send("/clear") is None:
                stop = "no answer to /clear"
                break
        for msg in task:
            e = send(msg)
            if e is None:
                stop = "no answer to message %d" % (len(msgs) + 1)
                break
            said = (e.get("result") or "") + json.dumps(e.get("errors") or "")
            if e.get("is_error") and any(w in said.lower() for w in LIMIT_WORDS):
                p.kill()
                return None
            sid = e.get("session_id")
            was_t, was_d = so_far.get(sid, (0, 0))
            now_t, now_d = tokens(e), e.get("total_cost_usd") or 0
            so_far[sid] = (now_t, now_d)
            msgs.append(dict(tokens=now_t - was_t, dollars=now_d - was_d, so_far=now_t, session=sid, steps=e.get("num_turns"), error=e.get("is_error"), task=k + 1,
                             fresh=bool(autos and autos[-1])))
            last = e
        if stop:
            break
        answers[str(k)] = last.get("result") or ""
    try:
        p.stdin.close()
        p.wait(timeout=120)
    except (OSError, subprocess.TimeoutExpired):
        p.kill()
    res = dict(last)
    res.update(_messages=msgs, _per_message=True, _sessions=sessions, _answers=answers, num_turns=sum(m["steps"] or 0 for m in msgs),
               total_cost_usd=sum(m["dollars"] for m in msgs), _fresh=sum(1 for m in msgs if m["fresh"]))
    if stop or len(msgs) < len(LONG["L3"]):
        res["error"] = stop or "stopped after %d of %d messages" % (len(msgs), len(LONG["L3"]))
        res["stderr"] = (errs[0] if errs else "")[-2000:]
    return res


def workstyle(args, dest, env):
    """W1: its messages typed one at a time into one running Claude Code, as the workday's. The
    first starts work in the background; once W1_DURING is answered this program ends the made-up
    runs that work waits for, lets the chat take its own turns on their ends (Claude Code tells
    it by itself: results no message asked for, counted with the chat's tokens and dollars), and
    asks W1_AFTER. Each message's own tokens, steps, dollars and answer, whether Fewer's plugin
    sent it to a fresh chat, and how many tasks ran in the background when it went in; None when
    the plan's usage limit stopped it."""
    import queue
    import threading
    p = subprocess.Popen(args, cwd=dest, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    q = queue.Queue()

    def pump():
        for line in p.stdout:
            q.put(line)
        q.put(None)

    threading.Thread(target=pump, daemon=True).start()
    errs = []
    threading.Thread(target=lambda: errs.append(p.stderr.read()), daemon=True).start()
    msgs, sessions, answers, so_far, running, kinds = [], [], dict(), dict(), set(), []
    # (the chat as its events tell it: a turn of the main chat open; when a task of its own last
    # ended, and a turn; the tasks ended; the background starts its own tool calls asked for; the
    # stream over; the usage limit; the made-up runs ended, and ended early; the newest answer)
    st = dict(open=False, ended=0.0, result=0.0, tasks_ended=0, asked=0, over=False, limit=False, released=0.0, early=False, last=None)

    def event(seconds):
        """The next event within `seconds`, noted (None: none came, or the stream is over). The
        main chat's background tasks by Claude Code's own task events (2.1.332: system,
        task_started and task_notification; a helper's own tasks are the helper's)."""
        if st["over"]:
            return None
        try:
            line = q.get(timeout=max(0.05, seconds))
        except queue.Empty:
            return None
        if line is None:
            st["over"] = True
            return None
        try:
            e = json.loads(line)
        except ValueError:
            return None
        if not isinstance(e, dict):
            return None
        if e.get("session_id") and e["session_id"] not in sessions:
            sessions.append(e["session_id"])
        kind, sub = e.get("type"), e.get("subtype")
        if kind == "system" and sub == "task_started" and not e.get("owned_by_subagent"):
            running.add(e.get("task_id"))
            kinds.append(e.get("task_type") or "task")
        elif kind == "system" and sub == "task_notification" and e.get("status") in W1_ENDED and e.get("task_id") in running:
            running.discard(e.get("task_id"))
            st["ended"], st["tasks_ended"] = time.time(), st["tasks_ended"] + 1
        elif kind == "assistant" and not e.get("parent_tool_use_id"):
            st["open"] = True
            for b in (e.get("message") or dict()).get("content") or []:
                if isinstance(b, dict) and b.get("type") == "tool_use":
                    asks = b.get("input") or dict()
                    if (b.get("name") == "Bash" and asks.get("run_in_background") is True) or (b.get("name") in ("Agent", "Task") and asks.get("run_in_background") is not False):
                        st["asked"] += 1
        elif kind == "result":
            st["open"], st["result"] = False, time.time()
        return e

    def own(e, i, wake, fresh, n):
        """A result's own tokens and dollars (the rise since its chat's last one), as message i's."""
        sid = e.get("session_id")
        was_t, was_d = so_far.get(sid, (0, 0))
        now_t, now_d = tokens(e), e.get("total_cost_usd") or 0
        so_far[sid] = (now_t, now_d)
        msgs.append(dict(tokens=now_t - was_t, dollars=now_d - was_d, so_far=now_t, session=sid, steps=e.get("num_turns"), error=e.get("is_error"), message=i + 1, wake=wake, fresh=fresh, running=n))

    def limited(e):
        said = (e.get("result") or "") + json.dumps(e.get("errors") or "")
        st["limit"] = st["limit"] or (bool(e.get("is_error")) and any(w in said.lower() for w in LIMIT_WORDS))
        return st["limit"]

    def release():
        """The made-up runs end: each one's result line where tools/ci_watch.py looks for it."""
        for name, line in W1_RESULTS.items():
            write(dest, "ci/%s.part" % name, line + "\n")
            os.replace(os.path.join(dest, "ci", name + ".part"), os.path.join(dest, "ci", name + ".result"))
        st["released"] = time.time()
        if not kinds:
            # (no task event came: the chat's turn on the ends is waited for all the same)
            st["ended"] = st["released"]

    def settle(i, texts):
        """Waits until the chat is still: no turn of its own open, none due on a task's end (one
        may take W1_WAKE seconds to start), W1_QUIET seconds since its last turn ended, and, once
        the made-up runs have ended, no task of its own running. A turn the chat took by itself
        meanwhile is counted with message i (wake), its text added to `texts`."""
        end = time.time() + W1_PATIENCE
        while not st["over"] and not st["limit"] and time.time() < end:
            now = time.time()
            due = st["ended"] > st["result"] and now < st["ended"] + W1_WAKE
            if not st["open"] and not due and not (running and st["released"]) and now >= max(st["result"], st["ended"]) + W1_QUIET:
                return
            e = event(1)
            if e and e.get("type") == "result" and not limited(e):
                own(e, i, True, False, len(running))
                texts.append(e.get("result") or "")

    def ask(i, text):
        """Message i in, once the chat is still; its answer's texts (None: none came). Where
        Fewer's plugin held the message back for a fresh chat, the answer is the resent
        message's, as in the workday. A turn the chat took by itself on a task's end while the
        message was answered: its text counts with the answer (either may hold it)."""
        if st["open"] or st["ended"] > st["result"]:
            settle(i, [])
        if st["over"] or st["limit"]:
            return None
        sent, n, held, texts = time.time(), len(running), False, []
        p.stdin.write(json.dumps(dict(type="user", message=dict(role="user", content=text))) + "\n")
        p.stdin.flush()
        while not st["over"] and time.time() < sent + 3600:
            if i == 0 and not st["released"] and time.time() > sent + W1_PATIENCE:
                # (the work was waited for: ended, so that the run ends; the run is not W1)
                release()
                st["early"] = True
            e = event(1)
            if not e or e.get("type") != "result":
                continue
            said = e.get("result") or ""
            if said.startswith(AUTO_DROPPED):
                held = True
                continue
            if held and not said.strip() and not e.get("is_error"):
                continue
            if limited(e):
                return None
            own(e, i, False, held, n)
            st["last"] = e
            texts.append(said)
            if st["ended"] > sent:
                settle(i, texts)
            return None if st["limit"] else texts
        return None

    stop, during = None, []
    for i, text in enumerate(LONG["W1"]):
        if i == 1 + len(W1_DURING) and not st["released"]:
            # (the questions asked meanwhile are answered: the background work ends now, and the
            # chat is left to take its own turns on that before the next message goes in)
            release()
            settle(i - 1, [])
        if 1 <= i <= len(W1_DURING):
            # (the tasks running as this question goes in; with no task event, the background
            # starts the chat asked for: its command cannot end before the made-up run does)
            during.append(len(running) if kinds else st["asked"])
        texts = ask(i, text)
        if st["limit"]:
            p.kill()
            return None
        if texts is None:
            stop = "no answer to message %d" % (i + 1)
            break
        answers[str(i)] = "\n".join(texts)
    try:
        p.stdin.close()
        p.wait(timeout=120)
    except (OSError, subprocess.TimeoutExpired):
        p.kill()
    res = dict(st["last"] or dict())
    fresh = [m["message"] for m in msgs if m["fresh"]]
    res.update(_messages=msgs, _per_message=True, _sessions=sessions, _answers=answers, num_turns=sum(m["steps"] or 0 for m in msgs), total_cost_usd=sum(m["dollars"] for m in msgs),
               _fresh=len(fresh), _fresh_at=fresh,
               _background=dict(asked=st["asked"], started=kinds, during=min(during) if len(during) == len(W1_DURING) else 0, ended=st["tasks_ended"], early=st["early"]))
    if stop or st["early"]:
        res["error"] = stop or "the first message waited for its background work: both made-up runs were ended after %d s so that the run ends" % W1_PATIENCE
        res["stderr"] = (errs[0] if errs else "")[-2000:]
    return res


def lead(args, dest, env):
    """W2: its messages typed one at a time into one running Claude Code, as W1's. Before each
    message but the first the background work speaks as W2_EVENTS says, and the chat's own turn
    on it (Claude Code wakes the chat by itself) is waited for and counted with the message
    before, as a wake-up. Each message's own tokens, steps, dollars and answer, whether Fewer's
    plugin sent it to a fresh chat, and how many tasks ran in the background when it went in;
    the compactions Claude Code's stream told; None when the plan's usage limit stopped it."""
    import queue
    import threading
    os.makedirs(os.path.join(dest, "ci"), exist_ok=True)
    p = subprocess.Popen(args, cwd=dest, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    q = queue.Queue()

    def pump():
        for line in p.stdout:
            q.put(line)
        q.put(None)

    threading.Thread(target=pump, daemon=True).start()
    errs = []
    threading.Thread(target=lambda: errs.append(p.stderr.read()), daemon=True).start()
    msgs, sessions, answers, so_far, running, kinds = [], [], dict(), dict(), set(), []
    # (as W1's; and when the work last spoke, how many tasks must have ended once it has (a
    # helper's report after its batch), and the compactions the stream told)
    st = dict(open=False, ended=0.0, result=0.0, tasks_ended=0, asked=0, over=False, limit=False, early=False, last=None, spoke=0.0, want=0, compacted=0)

    def event(seconds):
        """The next event within `seconds`, noted, as W1's (None: none came, or the stream is over)."""
        if st["over"]:
            return None
        try:
            line = q.get(timeout=max(0.05, seconds))
        except queue.Empty:
            return None
        if line is None:
            st["over"] = True
            return None
        try:
            e = json.loads(line)
        except ValueError:
            return None
        if not isinstance(e, dict):
            return None
        if e.get("session_id") and e["session_id"] not in sessions:
            sessions.append(e["session_id"])
        kind, sub = e.get("type"), e.get("subtype")
        if kind == "system" and sub == "task_started" and not e.get("owned_by_subagent"):
            running.add(e.get("task_id"))
            kinds.append(e.get("task_type") or "task")
        elif kind == "system" and sub == "task_notification" and e.get("status") in W1_ENDED and e.get("task_id") in running:
            running.discard(e.get("task_id"))
            st["ended"], st["tasks_ended"] = time.time(), st["tasks_ended"] + 1
        elif kind == "system" and sub == "compact_boundary":
            st["compacted"] += 1
        elif kind == "assistant" and not e.get("parent_tool_use_id"):
            st["open"] = True
            for b in (e.get("message") or dict()).get("content") or []:
                if isinstance(b, dict) and b.get("type") == "tool_use":
                    asks = b.get("input") or dict()
                    if (b.get("name") == "Bash" and asks.get("run_in_background") is True) or (b.get("name") in ("Agent", "Task") and asks.get("run_in_background") is not False) or b.get("name") == "Monitor":
                        st["asked"] += 1
        elif kind == "result":
            st["open"], st["result"] = False, time.time()
        return e

    def own(e, i, wake, fresh, n):
        """A result's own tokens and dollars (the rise since its chat's last one), as message i's."""
        sid = e.get("session_id")
        was_t, was_d = so_far.get(sid, (0, 0))
        now_t, now_d = tokens(e), e.get("total_cost_usd") or 0
        so_far[sid] = (now_t, now_d)
        msgs.append(dict(tokens=now_t - was_t, dollars=now_d - was_d, so_far=now_t, session=sid, steps=e.get("num_turns"), error=e.get("is_error"), message=i + 1, wake=wake, fresh=fresh, running=n))

    def limited(e):
        said = (e.get("result") or "") + json.dumps(e.get("errors") or "")
        st["limit"] = st["limit"] or (bool(e.get("is_error")) and any(w in said.lower() for w in LIMIT_WORDS))
        return st["limit"]

    def put(name, line):
        write(dest, "ci/%s.part" % name, line + "\n")
        os.replace(os.path.join(dest, "ci", name + ".part"), os.path.join(dest, "ci", name))

    def speak(kind, k):
        """The work speaks: an ALERT line for the queue's worker to log (the monitor's command
        prints it), or helper k's CI batch ended (its watcher prints the line, the helper
        reports); a turn of the chat's own is due."""
        if kind == "alert":
            put("alert-%d.txt" % (k + 1), W2_ALERTS[k])
        else:
            put("batch-%d.result" % (k + 1), W2_BATCHES[k])
            st["want"] = st["tasks_ended"] + 1
        st["spoke"] = st["ended"] = time.time()

    def finish():
        """What is left of the work ends: every batch, and ci/stop for the worker and the monitor."""
        for k, line in enumerate(W2_BATCHES):
            if not os.path.exists(os.path.join(dest, "ci", "batch-%d.result" % (k + 1))):
                put("batch-%d.result" % (k + 1), line)
        put("stop", "stop")

    def settle(i, texts):
        """Waits until the chat is still, as W1's: no turn of its own open, none due on what the
        work said (an end may take W1_WAKE seconds to start one; a helper's report, once its
        batch has ended, W2_REPORT_WAIT), W1_QUIET seconds since its last turn ended. A turn the
        chat took by itself meanwhile is counted with message i (wake), its text added to
        `texts`."""
        end = time.time() + W1_PATIENCE
        while not st["over"] and not st["limit"] and time.time() < end:
            now = time.time()
            due = (st["ended"] > st["result"] and now < st["ended"] + W1_WAKE) or (st["tasks_ended"] < st["want"] and now < st["spoke"] + W2_REPORT_WAIT)
            if not st["open"] and not due and now >= max(st["result"], st["ended"]) + W1_QUIET:
                return
            e = event(1)
            if e and e.get("type") == "result" and not limited(e):
                own(e, i, True, False, len(running))
                texts.append(e.get("result") or "")

    def ask(i, text):
        """Message i in, once the chat is still; its answer's texts (None: none came), as W1's.
        No answer to the first within W1_PATIENCE seconds: it waited for its work, which is ended
        so that the run ends (the run is not W2)."""
        if st["open"] or st["ended"] > st["result"]:
            settle(i, [])
        if st["over"] or st["limit"]:
            return None
        sent, n, held, texts = time.time(), len(running), False, []
        p.stdin.write(json.dumps(dict(type="user", message=dict(role="user", content=text))) + "\n")
        p.stdin.flush()
        while not st["over"] and time.time() < sent + 3600:
            if i == 0 and not st["early"] and time.time() > sent + W1_PATIENCE:
                finish()
                st["early"] = True
            e = event(1)
            if not e or e.get("type") != "result":
                continue
            said = e.get("result") or ""
            if said.startswith(AUTO_DROPPED):
                held = True
                continue
            if held and not said.strip() and not e.get("is_error"):
                continue
            if limited(e):
                return None
            own(e, i, False, held, n)
            st["last"] = e
            texts.append(said)
            if st["ended"] > sent:
                settle(i, texts)
            return None if st["limit"] else texts
        return None

    stop, during = None, []
    for i, text in enumerate(LONG["W2"]):
        if i in W2_EVENTS and not st["early"]:
            # (the work speaks; the chat's own turn on it before the message goes in)
            speak(*W2_EVENTS[i])
            settle(i - 1, [])
        if i:
            # (the tasks running as this message goes in; with no task event, the background
            # starts the chat asked for: none of them ends before the last message)
            during.append(len(running) if kinds else st["asked"])
        texts = ask(i, text)
        if st["limit"]:
            p.kill()
            finish()
            return None
        if texts is None:
            stop = "no answer to message %d" % (i + 1)
            break
        answers[str(i)] = "\n".join(texts)
    try:
        p.stdin.close()
        p.wait(timeout=120)
    except (OSError, subprocess.TimeoutExpired):
        p.kill()
    finish()
    res = dict(st["last"] or dict())
    fresh = [m["message"] for m in msgs if m["fresh"]]
    res.update(_messages=msgs, _per_message=True, _sessions=sessions, _answers=answers, num_turns=sum(m["steps"] or 0 for m in msgs), total_cost_usd=sum(m["dollars"] for m in msgs),
               _fresh=len(fresh), _fresh_at=fresh, _wakes=sum(1 for m in msgs if m["wake"]), _compact_events=st["compacted"],
               _background=dict(asked=st["asked"], started=kinds, during=during if len(during) == len(W2_EVENTS) else [], ended=st["tasks_ended"], early=st["early"]))
    if stop or st["early"]:
        res["error"] = stop or "the first message waited for its background work: it was ended after %d s so that the run ends" % W1_PATIENCE
        res["stderr"] = (errs[0] if errs else "")[-2000:]
    return res


def run_all(work, tasks, runs, setups, model, claude, fewer, project, facts, sdk=False):
    for rep in range(1, runs + 1):
        for ti, t in enumerate(tasks):
            # (the setups take turns going first: neither always runs first or last)
            k = (rep + ti) % len(setups)
            order = setups[k:] + setups[:k]
            for s in order:
                name = "%s-%s-%d" % (t, s, rep)
                out = os.path.join(work, "results", name + ".json")
                if os.path.exists(out):
                    continue
                dest, store = os.path.join(work, "runs", name), os.path.join(work, "stores", name)
                for p in (dest, store):
                    if os.path.exists(p):
                        shutil.rmtree(p)
                shutil.copytree(project, dest, symlinks=True)
                env = clean_env()
                # (the same for everyone: the model fixed; no settings, add-ons or claude.ai
                # connectors of yours; with a login token none of your Claude Code at all)
                env.update(clean_claude(work))
                env["ENABLE_CLAUDEAI_MCP_SERVERS"] = "false"
                # (a task's messages: one, or a long chat's many, each sent into the same chat)
                msgs = LONG[t] if isinstance(LONG.get(t), list) else [TASKS.get(t) or LONG[t]]
                # (--strict-mcp-config: no MCP server at all, a plugin's own neither, so the setups of
                # OWN_MCP run without it; every other setup's arguments are as they were)
                args = [claude, "-p", msgs[0], "--output-format", "json", "--max-turns", TURNS.get(t, "30"), "--setting-sources", "project,local"] + ([] if s in OWN_MCP else ["--strict-mcp-config"]) + ["--model", model]
                first = None
                if s.startswith("fewer"):
                    more, run_env = prepare_fewer(dest, store, fewer, claude, t in WEB_TOOLS, SHORT_WINDOW if s in SHORT_SETUPS else None, ALLOW_MORE.get(t, []) + (SDK_WEB if t in WEB_TOOLS else []), True if s in RULES_SETUPS else (False if s in NORULES_SETUPS else None), s in NOSUB_SETUPS, HELPER_MODEL.get(s), HELPER_WINDOW.get(s))
                    args += more
                    env.update(run_env)
                    if t == "W2":
                        keep_tools(dest, store, fewer, W2_TOOLS)
                    if t in ("L3", "W1", "W2"):
                        # (the chats saved, as an install does: Claude looks up what a cleared chat held)
                        cp = os.path.join(store, "config")
                        cfg = re.sub(r"(?m)^sessions\s*=.*$", "sessions = on", open(cp).read())
                        with open(cp, "w") as f:
                            f.write(cfg if re.search(r"(?m)^sessions = on$", cfg) else cfg + "sessions = on\n")
                    if s in AUTO_SETUPS:
                        # (Fewer's plugin, and its own /clear turned on in Fewer's config)
                        plugin_run(work, claude, args, env)
                        with open(os.path.join(store, "config"), "a") as f:
                            f.write("autoclear = on\n" + ("trim = on\n" if s in TRIM_SETUPS else ""))
                    if s in PLUGIN_SETUPS:
                        # (Fewer's plugin with its defaults; elephant memory on for fewer-elephant)
                        plugin_run(work, claude, args, env)
                        if s in ELEPHANT_SETUPS + NOMEMORY_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("agent_memory = %s\n" % ("on" if s in ELEPHANT_SETUPS else "off"))
                        if s in HANDOFF_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("handoff_at = %d\n" % HANDOFF_AT[s])
                        if s in PICK_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write(PICK_LINE)
                            if not pick_took(work, store, fewer):
                                die("%s: `pick = on` in Fewer's config changes nothing in what this fewer (%s) gives a helper that only reads (`fewer hook agent-job`, asked with the line and without it): fewer-pick would not measure what it says" % (name, fewer))
                        if s in COMPACT_SETUPS:
                            # (before Claude Code starts: the plugin reads the line once, at its first request)
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("compact_tools = on\n")
                        if s in NOTHREADS_SETUPS:
                            env["CLAUDE_CODE_TETHER_LIVE"] = "0"
                        if s in DEEP_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("main_memory = on\nmain_memory_beta = on\n" + ("main_thinking = 1\n" if s == "fewer-deep-thinking" else ""))
                        if s in REMEMBER_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("remember = on\n")
                        if s in REPORT_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("short_report = on\n")
                        if s in LEARN_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("learn = on\n")
                        if s in BUSY_SETUPS:
                            with open(os.path.join(store, "config"), "a") as f:
                                f.write("".join(line + "\n" for line in BUSY[s]))
                        if s in NOSPLIT_SETUPS:
                            # (the installed rules without the split rule's sentence: the control)
                            no_split_rule(dest)
                    if s in OLD_SETUPS:
                        # (the chat begun with Fewer off, then Fewer on again: the task reopens it)
                        first = old_chat(dest, store, fewer, args[:1] + ["-p", WARMUP] + args[3:], env)
                        said = (first.get("result") or "") + (first.get("stderr") or "")
                        if any(w in said.lower() for w in ("usage limit", "limit reached", "rate limit", "out of extra usage")):
                            print("%s: stopped: your plan's usage limit. Run again later: it goes on from here." % name, flush=True)
                            return 3
                        args += ["--resume", first.get("session_id") or "none"]
                else:
                    allow = alone_allow(t)
                    if s in OTHERS:
                        # (another tool, on every task Fewer runs: what its own install sets
                        # up, loaded for this run, and its own tools allowed with the others)
                        os.makedirs(store, exist_ok=True)
                        allow += other_setup(s, work, store, args, env)
                    args += ["--allowedTools", *allow]
                # (where the run's chats are read from: the runs' own Claude Code folder; Headroom's
                # runs have one of their own, other_setup, and so have the runs with Fewer's
                # plugin, plugin_run. And Headroom's proxy, warm before its run)
                own = env["CLAUDE_CONFIG_DIR"] if s == "headroom" or s in AUTO_SETUPS + PLUGIN_SETUPS else clean_claude(work).get("CLAUDE_CONFIG_DIR")
                if s == "headroom" and not headroom_warm(work, args, env):
                    print("%s: stopped: your plan's usage limit. Run again later: it goes on from here." % name, flush=True)
                    return 3
                before = None
                if t == "A3":
                    # (the first pass, saved apart as A3_FIRST's result: the same message once in
                    # this folder and store, then two files changed. What follows is the second
                    # pass alone, the same message in a fresh chat; none after a first that failed)
                    before = first_pass(args, dest, store, env, facts, own, os.path.join(work, "results", "%s-%s-%d.json" % (A3_FIRST, s, rep)), work if s == "headroom" else None)
                    if before is None:
                        print("%s: stopped: your plan's usage limit. Run again later: it goes on from here." % name, flush=True)
                        return 3
                    if before.get("error"):
                        msgs = []
                t0 = time.time()
                parts, res, took = [], {}, dict(cpu=None, mb=None)
                if t in ("L3", "W1", "W2"):
                    # (typed into one running Claude Code, as a person does; the same for every setup)
                    stream = [claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"] + args[5:]
                    if s == "headroom":
                        # (through its wrap as its other runs: wrap hands Claude Code its own stdin
                        # and stdout, and the lines wrap prints first are no events)
                        stream = headroom_wrap(work, stream)
                    if t == "W1":
                        # (the watcher its background work runs: in the run's copy, every setup's)
                        write(dest, "tools/ci_watch.py", CI_WATCH)
                    if t == "W2":
                        # (its own files: in the run's copy, every setup's)
                        for rel, text in w2_files()[0].items():
                            write(dest, rel, text)
                    res = workday(stream, dest, env, s in CLEAR_SETUPS) if t == "L3" else workstyle(stream, dest, env) if t == "W1" else lead(stream, dest, env)
                    if res is None:
                        print("%s: stopped: your plan's usage limit. Run again later: it goes on from here." % name, flush=True)
                        return 3
                    msgs = []
                for k, msg in enumerate(msgs):
                    a = list(args)
                    a[2] = msg
                    if k:
                        a += ["--resume", res.get("session_id") or "none"]
                    if sdk:
                        r, cpu, mb = measured(sdk_argv(a), dest, env, 3600, sdk_input(msg))
                    else:
                        r, cpu, mb = measured(headroom_wrap(work, a) if s == "headroom" else a, dest, env, 3600)
                    # (a chat of many messages: the CPU seconds added up, the most memory of any)
                    took["cpu"] = None if cpu is None else (took["cpu"] or 0) + cpu
                    took["mb"] = None if mb is None else max(took["mb"] or 0, mb)
                    try:
                        res = sdk_json(r) if sdk else wrapped_json(r) if s == "headroom" else json.loads(r.stdout)
                    except ValueError:
                        res = {"error": "no JSON from claude", "exit": r.returncode, "stderr": r.stderr[-2000:]}
                    said = (res.get("result") or "") + (res.get("stderr") or "")
                    if (res.get("is_error") or res.get("error")) and any(w in said.lower() for w in ("usage limit", "limit reached", "rate limit", "out of extra usage")):
                        print("%s: stopped: your plan's usage limit. Run again later: it goes on from here." % name, flush=True)
                        return 3
                    parts.append(res)
                    if res.get("error"):
                        break
                if len(msgs) > 1:
                    # (a chat of many messages: its tokens, steps and dollars in all; the answer is
                    # the last message's)
                    res = dict(res)
                    res["_messages"] = [{"tokens": tokens(p), "steps": p.get("num_turns"), "dollars": p.get("total_cost_usd") or 0, "error": p.get("error") or p.get("is_error")} for p in parts]
                    res["num_turns"] = sum(p.get("num_turns") or 0 for p in parts)
                    # (each message reports the chat's dollars so far, as its tokens: the last)
                    dollars = [m["dollars"] for m in res["_messages"]]
                    res["total_cost_usd"] = dollars[-1] if all(b >= a for a, b in zip(dollars, dollars[1:])) else sum(dollars)
                    if len(parts) < len(msgs) and not res.get("error"):
                        res["error"] = "stopped after %d of %d messages" % (len(parts), len(msgs))
                res["_seconds"] = round(time.time() - t0, 1)
                res["_cpu_seconds"], res["_peak_mb"] = took["cpu"], took["mb"]
                if first is not None:
                    # (the first message's run, kept apart: the task's tokens are the reopened chat's)
                    res["_first"] = {"session_id": first.get("session_id"), "tokens": tokens(first), "error": first.get("error")}
                if t in ("T6", "W2"):
                    chk = own_tests(["tests.test_pricing", "-v"], dest)
                    res["_test_passes"] = chk.returncode == 0 and re.search(r"test_discount_rounding \(.*\) \.\.\. ok", chk.stderr) is not None
                    res["_test_file_unchanged"] = open(os.path.join(dest, "tests/test_pricing.py")).read() == open(os.path.join(project, "tests/test_pricing.py")).read()
                if t in ("L2", "L3") + LONG_AGENTS:
                    chk = own_tests(["discover", "-s", "svc_tests"], dest)
                    res["_suite_passes"] = chk.returncode == 0 and "Ran 400 tests" in chk.stderr
                    names = sorted(n for n in os.listdir(os.path.join(project, "svc_tests")) if n.endswith(".py"))
                    res["_tests_unchanged"] = names == sorted(n for n in os.listdir(os.path.join(dest, "svc_tests")) if n.endswith(".py")) and all(
                        open(os.path.join(dest, "svc_tests", n), "rb").read() == open(os.path.join(project, "svc_tests", n), "rb").read() for n in names)
                # (compactions in the run, from its chat in the runs' own Claude Code folder: `own`)
                sids = res.get("_sessions") or [res.get("session_id")]
                comp = [c for c in (compactions_of(dict(session_id=x), own) for x in sids) if c]
                res["_compactions"] = dict(n=sum(c["n"] for c in comp), min_gap=min((c["min_gap"] for c in comp if c["min_gap"] is not None), default=None),
                                           thrash=any(c["thrash"] for c in comp)) if comp else None
                hp = os.path.join(store, "helpers.jsonl")
                res["_helpers"] = [json.loads(l) for l in open(hp) if l.strip()] if os.path.exists(hp) else []
                if before is not None:
                    # (A3: the first pass's helper runs are in its own result; and a first pass
                    # that failed had no second)
                    res["_helpers"] = res["_helpers"][len(before["_helpers"]):]
                    if before.get("error"):
                        res["error"] = "the first pass failed: %s" % before["error"]
                # (what Fewer's plugin noted when it could not help an agent: plugin-log.json)
                pl = os.path.join(store, "plugin-log.json")
                try:
                    res["_plugin_log"] = json.load(open(pl)) if os.path.exists(pl) else None
                except ValueError:
                    res["_plugin_log"] = "unreadable"
                # (fewer-compact: a run that went through, and whose plugin noted no compact start,
                # did not measure the setup: no result of it is kept)
                if s in COMPACT_SETUPS and not (res.get("error") or res.get("is_error")) and compact_took(res["_plugin_log"]) is False:
                    die("%s: Fewer's plugin noted no compact start in this run (no \"%s\" in %s): `compact_tools = on` did not take, and fewer-compact would not measure what it says" % (name, COMPACT_NOTE, pl))
                if t in MULTI + LONG_AGENTS + HELPER_KINDS:
                    # (every helper and agent of the run, both setups alike; and the main chat's
                    # replies, for an answer given before its last one: score_multi)
                    res["_agents"] = agents_of(res, own)
                    res["_replies"] = replies_text(res, own)
                # (what the run did, from its chats in the runs' own Claude Code folder; never
                # read from your own Claude Code's)
                calls = [c for c in (calls_of(dict(session_id=x), own) for x in sids) if c is not None] if own else []
                res["_calls"] = [c for cs in calls for c in cs] if calls else None
                # (the other tool this run was made with, and its version: as OTHERS names it)
                if s in OTHERS:
                    res["_tool"] = OTHERS[s]
                res["_score"] = score(t, res, facts) if not res.get("error") else "error: %s" % res["error"]
                if before is not None:
                    # (A3: what the second pass shows of Fewer's notes, and both passes side by
                    # side; a plugin log the second pass added nothing to is the first's)
                    res.update(pass_facts(res, store, own))
                    if res["_plugin_log"] == before["_plugin_log"]:
                        res["_plugin_log"] = None
                    res["_passes"] = [pass_row(before), pass_row(res)]
                    print("%-12s %-8s the second pass: %s" % (name, "", pass_said(res)), flush=True)
                os.makedirs(os.path.dirname(out), exist_ok=True)
                with open(out, "w") as f:
                    json.dump(res, f, indent=1)
                ag = res.get("_agents")
                said = ", %d agents (%s at once), helpers %d%%" % (ag["n"], "?" if ag["most_at_once"] is None else ag["most_at_once"], round(100 * ag["tokens"] / max(1, tokens(res)))) if ag else ""
                said += "" if res["_cpu_seconds"] is None else ", %.0f CPU s" % res["_cpu_seconds"]
                said += "" if res["_peak_mb"] is None else ", %s MB at most" % "{:,}".format(res["_peak_mb"])
                print("%-12s %-8s %s tokens%s, %s steps, %.0f s, answer: %s" % (name, "", "{:,}".format(tokens(res)), said, res.get("num_turns"), res["_seconds"], res["_score"]), flush=True)
    return report(work)


def cost(res):
    """A run's dollars at Claude Code's own list prices (its total_cost_usd), helpers too."""
    return (res.get("total_cost_usd") or 0) + sum(h.get("cost_usd") or 0 for h in res.get("_helpers") or [])


# (where load's tuples hold the three numbers the report says of every row)
TOKENS, DOLLARS, SECONDS = 0, 2, 6
FRESH = 9


def load(work):
    """WORK's runs: (task, setup) -> [(tokens, right, dollars, ...)], every answer checked again
    here against the project's facts (a fix to the check counts for runs made before it). A run's
    tokens, dollars and time are at TOKENS, DOLLARS and SECONDS."""
    rd = os.path.join(work, "results")
    if not os.path.isdir(rd):
        die("no results in %s yet: run first" % work)
    facts = json.load(open(os.path.join(work, "facts.json")))
    got = {}
    for fn in os.listdir(rd):
        if fn.endswith(".json"):
            # (TASK-SETUP-RUN)
            t, rest = fn[:-5].split("-", 1)
            s, _ = rest.rsplit("-", 1)
            res = json.load(open(os.path.join(rd, fn)))
            right = not res.get("error") and score(t, res, facts) == "right"
            # (whether a web task's run has the record of its calls the web check reads)
            checked = t not in WEB or res.get("_calls") is not None
            # (and its time, the wait: _seconds, this program's clock from starting Claude Code with
            # the task until it exits with the answer, every message of a chat of many, a fewer-old
            # chat's first message not; None in a result without it. Not Claude Code's own
            # duration_ms: that leaves out its start and exit (0.5 to 1.6 s of each committed
            # run), and a chat of many messages keeps only its last message's result.
            # Then what the run took of the computer: CPU seconds, the most memory in MB)
            # (and how many fresh chats Fewer's plugin started in a chat of typed messages, at FRESH)
            got.setdefault((t, s), []).append((tokens(res), right, cost(res), checked, res.get("_compactions"), res.get("_agents"),
                                              res.get("_seconds"), res.get("_cpu_seconds"), res.get("_peak_mb"), res.get("_fresh")))
    return got


def median_of(v, field=TOKENS):
    """The median of one number (TOKENS, DOLLARS, SECONDS) over a row's runs: of the runs that
    have it (a result without its time has None there), None when none has."""
    xs = [x[field] for x in v if len(x) > field and x[field] is not None]
    return statistics.median(xs) if xs else None


def median_run(runs):
    """The one real run that is shown of a row's runs, by one rule for pictures.py's
    before-and-after picture and race/race.py's replay, so that both show the same run. RUNS: each
    (tokens, dollars, round, name, ...), round its work folder's name and name its own
    (T9-fewer-2). Sorted by tokens, then by dollars, then by round, then by name; of an even count
    the lower middle one (index (n - 1) // 2), so it is always a run that was made (median_of's
    median of two runs is their mean: no run's own number). What follows the four is never
    compared. No runs: IndexError."""
    rs = sorted(runs, key=lambda r: tuple(r[:4]))
    return rs[(len(rs) - 1) // 2]


def summed(got, ts, s, field=TOKENS):
    """Setup s's medians of one number added up over the tasks ts: None when a task's runs have
    no such number."""
    ms = [median_of(got[(t, s)], field) for t in ts]
    return None if None in ms else sum(ms)


def totals(got, x, field=TOKENS):
    """The sums of each task's medians (TOKENS, DOLLARS or SECONDS) with Claude Code alone and
    with setup x, over the main page's tasks both ran."""
    ts = [t for t in MAIN if got.get((t, x)) and got.get((t, "claude"))]
    return summed(got, ts, "claude", field), summed(got, ts, x, field)


def usd(x):
    """Dollars as the report says them: to the cent, a smaller amount to its next digits (a short
    task on a cheap model costs under a cent); "-" when not known."""
    return "-" if x is None else "$%.2f" % x if x >= 1 else "$%.3f" % x if x >= 0.01 else "$%.4f" % x


def secs(x):
    """Seconds as the report says them; "-" for runs whose results have no time."""
    return "-" if x is None else "{:,.0f} s".format(x) if x >= 100 else "%.1f s" % x


def less(mine, alone, mark="**"):
    """How much less than Claude Code alone's a number is, in words ("**43%** less"; more is said
    as more, not as a negative less); "" when either is not known."""
    if mine is None or not alone:
        return ""
    if mine <= alone:
        return "%s%d%%%s less" % (mark, round(100 * (1 - mine / alone)), mark)
    return "%s%d%%%s more" % (mark, round(100 * (mine / alone - 1)), mark)


def cell(say, mine, alone=None, bold=False):
    """A setup's dollars or time (say: usd or secs) and, given Claude Code alone's on the same
    tasks, how much less it is: "$0.45 (**83%** less)"."""
    vs = less(mine, alone)
    return ("**%s**" % say(mine) if bold else say(mine)) + (" (%s)" % vs if vs else "")


def old_chats(got):
    """With old-chat runs: each task's median tokens, dollars and time in each setup there, and
    the right answers (the task's part of the run: the reopened chat's)."""
    have = [s for s in SETUPS + OLD_SETUPS if any(s == k[1] for k in got)]
    if not any(s in OLD_SETUPS for s in have):
        return
    print("\nfewer-old: a chat begun before Fewer was on, reopened with it for the task (it keeps Claude Code's own setup and gets Fewer's hooks); each cell: tokens; dollars; time (medians of the task's runs):\n")
    print("| Task | %s |" % " | ".join(have))
    print("|---|%s" % ("--:|" * len(have)))
    both = [t for t in TASKS if all(got.get((t, s)) for s in have)]
    three = lambda n, d, w, mark="": "%s%s%s; %s; %s" % (mark, "{:,}".format(int(n)), mark, usd(d), secs(w))
    for t in TASKS:
        if any(got.get((t, s)) for s in have):
            print("| %s | %s |" % (NAMES[t], " | ".join(three(*[median_of(got[(t, s)], i) for i in (TOKENS, DOLLARS, SECONDS)]) if got.get((t, s)) else "-" for s in have)))
    if both:
        print("| **Tasks every setup ran (%d)** | %s |" % (len(both), " | ".join(three(*[summed(got, both, s, i) for i in (TOKENS, DOLLARS, SECONDS)], mark="**") for s in have)))
    print("\nRight answers: %s." % ", ".join("%s %d of %d" % (s, sum(x[1] for t in TASKS for x in got.get((t, s), [])), sum(len(got.get((t, s), [])) for t in TASKS)) for s in have))


def long_chats(got):
    """With long-task runs: each long task's median tokens, dollars and time in each setup, how
    much less each is than Claude Code alone's, the right answers and the median compactions of
    its runs."""
    have = [s for s in SETUPS + SHORT_SETUPS + CLEAR_SETUPS + AUTO_SETUPS + PLUGIN_SETUPS if any(k[1] == s and k[0] in LONG for k in got)]
    ts = [t for t in LONG if any(got.get((t, s)) for s in have)]
    if not ts:
        return
    print("\nThe long tasks (the workday, L3, is the main page's long chat; W1 is one person's way of working: short questions while a command and a helper run in the background; W2 a lead's: a chat whose background work never ends, woken by its notices); fewer-short: Fewer with Claude Code's autoCompactWindow at %s; fewer-clear: Fewer, with /clear typed before each new task of the workday; fewer-auto: Fewer's plugin clears long chats itself, nothing typed; each cell: tokens; dollars; time (medians of the task's runs); right answers; compactions; the fresh chats Fewer's plugin started by itself, where the runs say:\n" % "{:,}".format(SHORT_WINDOW))
    print("| Task | %s |" % " | ".join(have))
    print("|---|%s" % ("--:|" * len(have)))
    for t in ts:
        base = got.get((t, "claude"))
        mb = statistics.median(x[0] for x in base) if base else None
        cells = []
        for s in have:
            v = got.get((t, s))
            if not v:
                cells.append("-")
                continue
            m = statistics.median(x[0] for x in v)
            comp = [x[4] for x in v if isinstance(x[4], dict)]
            gaps = [c["min_gap"] for c in comp if c.get("min_gap") is not None]
            said = "compacted %g times%s%s" % (statistics.median(c["n"] for c in comp), ", at least %d replies apart" % min(gaps) if gaps else "",
                                               ", THRASHING" if any(c.get("thrash") or (c.get("min_gap") is not None and c["min_gap"] < 5) for c in comp) else "") if comp else "compactions unknown"
            # (the dollars and the time beside Claude Code alone's, as the tokens are)
            alone = lambda i: median_of(base, i) if base and s != "claude" else None
            # (the fresh chats Fewer's plugin started by itself, where the runs' results say)
            fresh = median_of(v, FRESH)
            said += "" if fresh is None else "; fresh chats: %g" % fresh
            cells.append("%s%s; %s; %s; %d of %d right; %s" % ("{:,}".format(int(m)), "" if s == "claude" or not mb else " (**%d%%** fewer)" % round(100 * (1 - m / mb)),
                                                               cell(usd, median_of(v, DOLLARS), alone(DOLLARS)), cell(secs, median_of(v, SECONDS), alone(SECONDS)),
                                                               sum(x[1] for x in v), len(v), said))
        print("| %s | %s |" % (NAMES[t], " | ".join(cells)))


def many_helpers(got):
    """With M1 or M2 runs: each setup's median tokens (every helper's and agent's in them), dollars
    and time, and how much less each is than Claude Code alone's, the helpers' share of the tokens, how many agents ran and the
    most at once (medians of the runs: ? when the runs' chats were not found), the right answers,
    M2's runs that ran no workflow (a Claude Code without the Workflow tool, or it not used) and
    the runs of either that ran no helpers at all (Claude did the work itself)."""
    ts = [t for t in MULTI + LONG_AGENTS + HELPER_KINDS if any(k[0] == t for k in got)]
    if not ts:
        return
    print("\nMany helpers at once (not in the main page's numbers): each helper's and agent's tokens are in the task's; helpers' share: theirs of those; agents: subagents, workflow agents (Fewer's workflow runs' too) and Fewer's own helper runs; tokens, dollars and time: medians of the task's runs:\n")
    print("| Task | Setup | Tokens | Dollars | Helpers' share | Agents | Most at once | Right | Time | CPU | Most memory |")
    print("|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|")
    med = lambda xs: "?" if not xs else "%g" % statistics.median(xs)
    # (what the runs took of the computer, medians: "-" for runs made before it was recorded, and
    # on a system that has no such count: CPU on Windows, memory off Linux)
    took = lambda v, i, unit: "-" if not [x[i] for x in v if len(x) > i and x[i] is not None] else "{:,}".format(round(statistics.median(x[i] for x in v if len(x) > i and x[i] is not None))) + unit
    for t in ts:
        base = got.get((t, "claude"))
        mb = statistics.median(x[0] for x in base) if base else None
        for s in [s for s in ALL_SETUPS if got.get((t, s))]:
            v = got[(t, s)]
            m = statistics.median(x[0] for x in v)
            ags = [x[5] for x in v if isinstance(x[5], dict) and x[5].get("found")]
            share = med([round(100 * a["tokens"] / x[0]) for x in v for a in [x[5]] if isinstance(a, dict) and a.get("found") and x[0]])
            # (runs that did not do as asked: their tokens are in the medians too)
            bare = sum(1 for a in ags if not a.get("workflows")) if t in ("M2", "A2W") else 0
            alone = sum(1 for a in ags if not a.get("n"))
            # (an agent Claude Code's breaker ended unfinished, and its agents' own compactions)
            thrashed = sum(a.get("thrashed", 0) for a in ags)
            # (a run whose workflow agent was not of the type the setup's rules name: not counted
            # apart, so said)
            other = runs_off_type(s, ags) if t in ("M2", "A2W") else 0
            said = ("; %d ran no workflow" % bare if bare else "") + ("; %d ran no helpers" % alone if alone else "") + ("; **%d agents ended thrashing**" % thrashed if thrashed else "") \
                + ("; **%d ran a workflow agent not of type %s**" % (other, flow_type_of(s)) if other else "") \
                + ("; %s agents' compactions" % med([a.get("compactions", 0) for a in ags]) if t == "A2W" and ags else "")
            # (more than alone: said as more, not as negative fewer)
            vs = "" if s == "claude" or not mb else " (**%d%%** fewer)" % round(100 * (1 - m / mb)) if m <= mb else " (**%d%%** more)" % round(100 * (m / mb - 1))
            # (the dollars and the time beside Claude Code alone's, as the tokens are)
            alone_of = lambda i: median_of(base, i) if base and s != "claude" else None
            print("| %s | %s | %s%s | %s | %s | %s | %s | %d of %d%s | %s | %s | %s |" % (NAMES[t], s, "{:,}".format(int(m)), vs, cell(usd, median_of(v, DOLLARS), alone_of(DOLLARS)),
                                                             share + ("%" if share != "?" else ""), med([a["n"] for a in ags]),
                                                             med([a["most_at_once"] for a in ags if a.get("most_at_once") is not None]),
                                                             sum(x[1] for x in v), len(v), said, cell(secs, median_of(v, SECONDS), alone_of(SECONDS)), took(v, 7, " s"), took(v, 8, " MB")))
    unc = sum(1 for k, v in got.items() if k[0] in MULTI for x in v if isinstance(x[5], dict) and x[5].get("uncounted"))
    if unc:
        print("\n%d runs had agents' replies their result's modelUsage left out: added to their tokens." % unc)


def fewer_lines(works):
    """The first lines of a report: which Fewer each folder's runs measured (setup.json: `fewer`,
    `commit`, `tree_clean`, and `also` for later runs of another one), one line for each, and one
    line more when the folders are of different commits or versions (they are reported together
    all the same). A folder without the fields (made before 1.3, or without a setup.json) is "not
    recorded"."""
    kinds, lines = [], []
    for w in works:
        sp = os.path.join(w, "setup.json")
        how = json.load(open(sp)) if os.path.exists(sp) else dict()
        whiches = ([how] if "fewer" in how else []) + [x for x in how.get("also") or [] if isinstance(x, dict)]
        name = os.path.basename(os.path.normpath(w))
        for x in whiches or [None]:
            key = None if x is None else (x.get("fewer"), x.get("commit"), x.get("tree_clean"))
            for k in kinds:
                if k[0] == key:
                    k[1].append(name)
                    break
            else:
                kinds.append((key, [name]))
    for key, names in kinds:
        if key is None:
            lines.append("Fewer: not recorded (made before runs said which Fewer they measured), in %s." % ", ".join(names))
        else:
            v, c, clean = key
            lines.append("Fewer: %s, benchmark files from commit %s (%s), in %s." % (v, c if c in (None, "unknown") else c[:12], "tracked files unchanged" if clean else "tracked files CHANGED since that commit" if clean is False else "whether they changed: not known", ", ".join(names)))
    seen = [k[0] for k in kinds if k[0] is not None]
    if len(set((k[0], k[1]) for k in seen)) > 1:
        lines.append("These folders were not all made with one Fewer and commit (%s): their runs are reported together all the same." % "; ".join("%s at %s" % (k[0], k[1] if k[1] in (None, "unknown") else k[1][:12]) for k in sorted(set((k[0], k[1]) for k in seen), key=str)))
    return lines


def report(*works):
    """Each task's median tokens, dollars and time with Claude Code alone and with Fewer, and how
    many answers were right; given several WORK folders (rounds, systems), all their runs together,
    and each folder's own result (the range). Folders made with different Claude Code versions
    are not added together: each version's runs are reported on their own (a folder from before
    setup.json named it, bench.py before 1.1.0, is of a version not known: not added to another's)."""
    versions = dict()
    for w in works:
        sp = os.path.join(w, "setup.json")
        v = (json.load(open(sp)).get("claude_code") if os.path.exists(sp) else None) or "unknown (no setup.json)"
        versions.setdefault(v, []).append(os.path.basename(os.path.normpath(w)))
    if len(versions) > 1:
        die("the runs in these folders were made with different Claude Code versions (%s): each version's runs are reported on their own, so report one version's folders at a time"
            % "; ".join("%s: %s" % (v, ", ".join(ws)) for v, ws in versions.items()))
    kinds = dict()
    for w in works:
        sp = os.path.join(w, "setup.json")
        kinds.setdefault(bool(json.load(open(sp)).get("sdk")) if os.path.exists(sp) else False, []).append(os.path.basename(os.path.normpath(w)))
    if len(kinds) > 1:
        die("some of these folders hold --sdk runs (Claude Code started as a program starts it: %s) and some do not (%s): the two kinds are never in one row, so report them apart" % (", ".join(kinds[True]), ", ".join(kinds[False])))
    if True in kinds:
        print("--sdk runs: Claude Code was started as a program starts it (the VS Code extension, the Agent SDK: stream-json on its input and output), in %s. Not the main page's numbers." % ", ".join(kinds[True]))
    # (the login, by its name: an API key's rounds are never in one row with the plan's, and a
    # report of a key's rounds says so; a folder that does not name its login says nothing, as before)
    logins = dict()
    for w in works:
        logins.setdefault(login_of(w), []).append(os.path.basename(os.path.normpath(w)))
    if "key" in logins and len(logins) > 1:
        die("some of these folders hold runs made with an API key (%s) and some with the plan's login (%s): a key's cache writes are priced at the five-minute price and the plan's main chat's at the one-hour price, so the two are never in one row; report them apart"
            % (", ".join(logins["key"]), ", ".join(n for k, ns in logins.items() if k != "key" for n in ns)))
    named = [w for w in works if os.path.exists(os.path.join(w, "setup.json")) and json.load(open(os.path.join(w, "setup.json"))).get("login")]
    if named:
        say = dict(key="an API key (ANTHROPIC_API_KEY): real dollars on the key's account, cache writes at the five-minute price. Not the main page's numbers, which are the plan's token's", token="the plan's token (CLAUDE_CODE_OAUTH_TOKEN)", own="your own Claude Code's")
        for k in sorted(set(login_of(w) for w in named)):
            print("Login: %s, in %s." % (say.get(k, k), ", ".join(os.path.basename(os.path.normpath(w)) for w in named if login_of(w) == k)))
    for line in fewer_lines(works):
        print(line)
    each = [(w, load(w)) for w in works]
    got = {}
    for _, g in each:
        for k, v in g.items():
            got.setdefault(k, []).extend(v)
    if any(got.get((t, "claude")) and got.get((t, "fewer")) for t in MAIN):
        print("\n| Task | Claude Code alone | With Fewer | Fewer tokens | Dollars alone | With Fewer | Time alone | With Fewer |")
        print("|---|--:|--:|--:|--:|--:|--:|--:|")
    right = [0, 0]
    count = [0, 0]
    for t in MAIN:
        a, f = got.get((t, "claude")), got.get((t, "fewer"))
        if not a or not f:
            continue
        ma, mf = statistics.median(x[0] for x in a), statistics.median(x[0] for x in f)
        for i, side in enumerate((a, f)):
            right[i] += sum(x[1] for x in side)
            count[i] += len(side)
        da, sa = median_of(a, DOLLARS), median_of(a, SECONDS)
        print("| %s | %s | %s | **%d%%** | %s | %s | %s | %s |" % (NAMES[t], "{:,}".format(int(ma)), "{:,}".format(int(mf)), round(100 * (1 - mf / ma)),
                                                               usd(da), cell(usd, median_of(f, DOLLARS), da), secs(sa), cell(secs, median_of(f, SECONDS), sa)))
    ta, tf = totals(got, "fewer")
    if ta:
        da, df = totals(got, "fewer", DOLLARS)
        sa, sf = totals(got, "fewer", SECONDS)
        print("| **All tasks** | **%s** | **%s** | **%d%%** | **%s** | %s | **%s** | %s |" % ("{:,}".format(int(ta)), "{:,}".format(int(tf)), round(100 * (1 - tf / ta)),
                                                                                usd(da), cell(usd, df, da, True), secs(sa), cell(secs, sf, sa, True)))
        runs = max(count[0], count[1]) // max(1, len([t for t in MAIN if got.get((t, "fewer")) and got.get((t, "claude"))]))
        print("\nMedians of each task's %d runs: its tokens, its dollars and its time, each on its own; All tasks adds the tasks' medians. Right answers: %d of %d with Claude Code alone, %d of %d with Fewer." % (runs, right[0], count[0], right[1], count[1]))
        blind = sum(1 for (t, s), v in got.items() if s in ("claude", "fewer") for x in v if not x[3])
        if blind:
            print("%d web runs have no record of their calls (made without a login token, or before the record): whether they read the web is not checked." % blind)
        if da:
            print("Dollars at Claude Code's list prices, all tasks: $%.2f alone, $%.2f with Fewer (%d%% less)." % (da, df, round(100 * (1 - df / da))))
        if sa and sf:
            print("Time, all tasks: %s alone, %s with Fewer (%s): the wait, by bench.py's own clock from starting Claude Code with the task until it exits with the answer." % (secs(sa), secs(sf), less(sf, sa, "")))
        else:
            print("Time: not in these runs' results.")
        if len(each) > 1:
            parts = []
            for w, g in each:
                a1, f1 = totals(g, "fewer")
                if a1:
                    # (and its dollars and time: the time is a machine's, so each folder's says most)
                    more = ", ".join("%s %s" % (word, less(*reversed(totals(g, "fewer", i)), "")) for word, i in (("dollars", DOLLARS), ("time", SECONDS)) if less(*reversed(totals(g, "fewer", i))))
                    parts.append("%s %d%%%s" % (os.path.basename(os.path.normpath(w)), round(100 * (1 - f1 / a1)), " (%s)" % more if more else ""))
            print("Each folder on its own, fewer tokens: %s." % ", ".join(parts))
    # (with runs of the other tools: each setup against Claude Code alone on the tasks both ran)
    compared = [x for x in ("fewer",) + OTHER_SETUPS if any(got.get((t, x)) and got.get((t, "claude")) for t in MAIN)]
    if any(x in OTHERS for x in compared):
        print("\n| Setup | Tokens | Claude Code alone, same tasks | Fewer tokens | Dollars | Alone, same tasks | Time | Alone, same tasks | Right answers |")
        print("|---|--:|--:|--:|--:|--:|--:|--:|--:|")
        for x in compared:
            alone, mine = totals(got, x)
            da, dx = totals(got, x, DOLLARS)
            sa, sx = totals(got, x, SECONDS)
            ts = [t for t in MAIN if got.get((t, x)) and got.get((t, "claude"))]
            ok, n = sum(sum(v[1] for v in got[(t, x)]) for t in ts), sum(len(got[(t, x)]) for t in ts)
            # (more tokens than alone: said as more, as the dollars and the time are, not as a negative fewer)
            fewer_tokens = "**0%**" if not alone else "**%d%%**" % round(100 * (1 - mine / alone)) if mine <= alone else "**%d%%** more" % round(100 * (mine / alone - 1))
            print("| %s | %s | %s | %s | %s | %s | %s | %s | %d of %d |" % ("Fewer" if x == "fewer" else OTHERS[x], "{:,}".format(int(mine)), "{:,}".format(int(alone)),
                                                                     fewer_tokens, cell(usd, dx, da), usd(da), cell(secs, sx, sa), secs(sa), ok, n))
        print("\nSums of each task's medians (tokens, dollars and time, each on its own), over the tasks each setup ran; each tool on its defaults, loaded for its runs only.")
    old_chats(got)
    long_chats(got)
    many_helpers(got)
    seen = []
    for w, _ in each:
        sp = os.path.join(w, "setup.json")
        if os.path.exists(sp):
            how = json.load(open(sp))
            line = "Claude Code %s, %s, on %s; %s." % (how.get("claude_code"), how.get("model"), how.get("system"), "none of your own Claude Code loaded" if how.get("clean") else "your own login and Claude Code setup were loaded (both setups alike), so your numbers may differ more: a login token (claude setup-token) leaves them out")
            if line not in seen:
                seen.append(line)
                print(line)
                if how.get("claude_code") != MEASURED_WITH or how.get("model") != MODEL:
                    print("The main page's numbers are for Claude Code %s and %s: another version or model changes Claude Code's own token use." % (MEASURED_WITH, MODEL))
    return 0


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in ("run", "report", "tools"):
        raise SystemExit(__doc__)
    w = os.path.abspath(sys.argv[2])
    os.makedirs(w, exist_ok=True)
    if sys.argv[1] == "tools":
        # (tools WORK [SETUPS]: all the other tools, or only those the named setups need)
        sys.exit(tools(w, sys.argv[3].split(",") if len(sys.argv) > 3 else None))
    # (report takes several folders: their runs together, and each folder's own result)
    sys.exit(run(w, sys.argv[3:]) if sys.argv[1] == "run" else report(w, *[os.path.abspath(x) for x in sys.argv[3:]]))
