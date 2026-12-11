# Fewer's benchmark

## How it is measured

In every round Fewer used 89–94% fewer tokens on 9 everyday jobs added together, with the same answers.

The benchmark builds a small test project, the same way every time, and gives Claude Code the same 9 tasks twice: once alone, once with Fewer. Each task has the facts its answer must contain, written in `bench.py` before any run. The script checks every answer against them, so nobody judges by eye.

It ran on GitHub's clean machines, on Linux and on Windows, two rounds each. A round is 3 runs of every task on each side. Each task counts as its middle run of the 3.

| Round | Claude Code alone | With Fewer | Fewer tokens | Answers right |
|---|---:|---:|---:|---|
| Linux 1 | 1,828,490 | 148,146 | 92% | 27 of 27 both ways |
| Linux 2 | 1,371,792 | 148,124 | 89% | 27 of 27 both ways |
| Windows 1 | 3,613,318 | 223,779 | 94% | 27 of 27 both ways |
| Windows 2 | 3,761,073 | 224,008 | 94% | 27 of 27 both ways |

All rounds: 216 runs, 108 of 108 answers right alone, 108 of 108 with Fewer.

The percent is tokens added over the 9 tasks, so a task that reads more counts for more. Tokens are what Claude Code read, input and cache.

## Run it

You need Claude Code, Python 3, git and Fewer.

```sh
python3 bench/bench.py run ~/fewer-bench
```

- It uses your own Claude usage: 54 runs of Claude Code.
- Try it small first:

```sh
python3 bench/bench.py run ~/fewer-bench --tasks T1,T7 --runs 1
```

- If it hits your usage limit, it stops. Run the same command later and it goes on.
- It ends with a report of tokens and time for each task, beside Claude Code alone's.

## The 9 tasks

| | Task |
|---|---|
| T1 | Find why the tests fail |
| T3 | Count the errors in a log |
| T5 | Add up the totals in a CSV file |
| T7 | Explain the last commit |
| T21 | Find two status codes in a web page |
| T22 | A web search: when Rust 1.0 came out |
| T6 | Fix a bug, then run its test |
| T8 | Read 13 files and answer 5 questions |
| T9 | Review 20 files one by one |

The exact wording of each task is at the top of `bench.py`. Every run behind the table of rounds is in [results](results).

## More

- [LOGIN.md](LOGIN.md): logging in with the plan's token or an API key, what a key reaches, how a login is kept out of the results.
- [SETUPS.md](SETUPS.md): another model or version, other jobs and setups, and what the report says.
- [TOOLS.md](TOOLS.md): the same tasks on five other tools.
- [scb/README.md](scb/README.md): SCBench, a coding benchmark that is not ours.
- [skb/README.md](skb/README.md): SkillsBench, the JetBrains-style test.
- [race/README.md](race/README.md): the race video, and how to record it again.
- [RESULTS.md](RESULTS.md): the folders of runs, the numbers and pictures made from them, the web tasks.
