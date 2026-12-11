# The login of a benchmark run

How a benchmark run logs in to Claude Code, with the plan's token or with an API key, what each login reaches, and how a login is kept out of the results.

## The login on GitHub

- The benchmark workflow and SCBench's take `-f login=token` or `-f login=key`, and start by hand only.
- `token`, unless you say, is the repository's secret `CLAUDE_CODE_OAUTH_TOKEN` (`claude setup-token`). The run draws on that plan's usage, and the main page's numbers are made this way.
- `key` is an API key, the repository's secret `SKB_ANTHROPIC_API_KEY`, given as `ANTHROPIC_API_KEY`. A `key` run uses that key's account (set a usage limit on it), with nothing of the plan used.
- A `key` run is Claude Code as a person with an API key has it, with no switch set.
- A run has one login, never both, and a `key` run whose secret is not set stops in its first step.

## What the key reaches

- Claude Code 2.1.332 gives an API key to every command, hook and MCP server it starts, and the plan's token to none (measured on a Mac, with a made-up key and a made-up API).
- So in a key's run every task's command and each of Fewer's own hooks holds the key.
- A command can start a Claude Code of its own that logs in on the key's account. Under the plan's token it is not given the login to do that.
- On the Fewer side `fewer look`, `fewer web` and Fewer's helper and workflow commands then run. Each one is a line of the store's `helpers.jsonl`, whose tokens `bench.py` adds to its run's.
- A Claude Code that a task's own command starts some other way uses the key too.
- In SCBench `claude-fewer` carries that file out of the container beside the chat's records.
- [scb/count.py](scb/count.py) adds its lines to the Fewer side (the tokens of the runs that left no chat file). It says how many such runs there were.
- A key runs Fewer's own setups only (`claude`, `fewer`, `fewer-plugin` and Fewer's other setups). The hooks and servers of the five other tools are other people's programs.
- So with a key the five other tools are stopped by name in the benchmark workflow's first step, before anything is fetched, and again by `bench.py`.
- SCBench's harness runs the model's programs in a container with the network on; there the key is in the environment of every program the model writes and every package it installs, as in SkillsBench.
- Such a program could start a Claude Code of its own outside the side's stop.
- Both workflows name the key's secret, and GitHub keeps every secret a workflow names in the runner's memory, in a token's run too.
- The SkillsBench workflow takes `key` by default. There Harbor and the Claude Code in each task's container are given the key, and so is every command of the task.
- By hand, `bench.py` takes a key (`ANTHROPIC_API_KEY`) too, with that same reach, but not for the five other tools.
- So does `scb/run.sh` (`SCB_LOGIN=key`), where the key is also in the environment of its `git clone`, `docker build` and `uv sync`.

## The switch

- Claude Code's own switch `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB=1` took the key out of what all three were given on the Mac, and out of what Fewer's own hooks were given.
- Neither `bench.py` nor a workflow sets the switch: a run with it would not be what a person gets.
- The switch is no wall and no plain scrub: a program that looks still read the whole key from Claude Code's own process (`ps eww` on the Mac), as it can the plan's token.
- With the switch Claude Code refuses every Bash command that holds a `for`, `while` or `until` loop (an `until` loop that ran without it was refused with it).

## The cut

- The login reaches only the step that starts Claude Code and the step that cuts it out of the results.
- `bench.py` starts a run's own tests, which are the model's code by then, without the login.
- The cut starts Python with `-I -S`, so it takes no module from the folder it starts in. It is given the run's login, the key in a key's run, to find it.
- The cut still trusts the machine's own `python3`, `rm` and `cp` after the run's programs ran there.
- Before the upload, every file is read and the login is cut out: as it is, in base64, and any piece of 16 characters or more.
- A file that cannot be read, a compressed one, one named with the login and a link that points outside the results are not uploaded.
- The step warns on the run's page how many, not which (a name is the model's own text, and the log is public).
- No number comes from such a file, since `bench.py` and `scb/count.py` read only JSON, JSONL and text.
- The cut does not find a piece under 16 characters, another writing of the login (UTF-16, hex, percent signs, base32, base64 twice) or a compressed part inside a file.
- It guards against an accident, not against a program that holds the login.

## A key's cache

- Claude Code keeps its cached start an hour with a plan's login and five minutes with a key.
- A key's cache is gone after five minutes without a request, so a run that waits longer than that writes it again.
- No key's round is in [results](results): the rounds there are the plan's.

## How the login is recorded

- Each run's record names its login by name only.
- `"login"` in `setup.json` is `key`, `token`, or `own` when neither was set; a folder that names none is the plan's token, as every folder in [results](results) is.
- `login:` in SCBench's `run.txt` is carried by [scb/count.py](scb/count.py) into its table and summary.
- A key's runs and the plan's are never put together.
- `bench.py` does not add one to the other's folder or report. `scb/count.py` does not count two sides of different logins.
- [pictures.py](pictures.py) and `site/build.py` refuse, changing nothing, when the rounds of one picture or number were made with both. Keep one login's rounds in `bench/results`, and the other's in a folder of their own, `--results`.
- `pictures.py` asks the site's rule, which is over every round of Opus 5.5, before it writes anything. So README.md and the pictures are never new beside an old site.
- Rounds that are all of one login are drawn with no flag, whichever login it is, and the main README says which. For the plan's token its words are what they were, with nothing added.
- For a key, `pictures.py` writes one marked piece (`<!--n:login-->`) after "in Claude Code V with MODEL." that says the runs were logged in with an API key.
- `--check` holds it, a README with no place for it is refused, and the website's source line says the same.
- A part made from folders of its own may be of another login than the main page only where its own words say so beside its numbers.
- The other tools' picture, the VS Code table and a control get such a piece of their own (`login-tools`, `login-vscode`, `login-a1`), written and held the same way.
- SlopCodeBench's numbers, the helpers' picture, the models' picture and the Fable picture have no such words.
- `pictures.py` refuses each by name when its login is not the main page's, so keep those rounds on the page's login.
- The report and `pictures.py` say so when the rounds are a key's.

## The free check

- Before the first run with a new login, run `python3 bench/login_wiring.py`.
- It runs the benchmark workflow's own two steps (the run and the cut) with a made-up login, Claude Code pointed at a made-up API on this machine, once for each login.
- It shows that Claude Code got the login asked for and not the other, that `setup.json` names it, and that the cut took a planted login out of the folder the upload takes.
- It needs `claude` and `fewer` on PATH, and no login.
