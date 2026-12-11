# The race video

How the race on the main page (`assets/race.gif`) is made, which two runs it shows, and how to record it again.

The main page's race (`assets/race.gif`) replays two measured runs of one task side by side in one terminal (`bench/race/race.py`). The totals, the seconds and the tool calls are the runs' own.

## Which runs

- Each side is its median run by one rule (`bench.py`'s `median_run`). The runs are sorted by tokens, then by the next number, then by their work folder's name, then by their own name. Of an even count, the lower middle one.
- The main page's before-and-after picture (`assets/before-after-*.svg`, drawn by `bench/pictures.py`) takes its two runs by the same rule from the same folders.
- So the race and the picture show the same two runs. `bench/pictures_test.py` holds them together on the committed results.

## Record it again

One command records the main page's race again and writes the video and the GIF. It needs VHS, ffmpeg and Google Chrome; `CHROME=` names another Chrome.

```sh
python3 bench/race/render.py --mp4 race.mp4   # the GIF: assets/race.gif (--gif PATH)
```

- With no folder it takes the main page's work folders that are there (`bench/results/main-*`), their runs pooled.
- You can name one work folder alone, or several pooled (two folders' `T9-fewer-2` are two runs):

```sh
python3 bench/race/render.py bench/results/NAME --mp4 race.mp4
python3 bench/race/render.py bench/results/NAME bench/results/OTHER --mp4 race.mp4
```

## The file it writes

- Beside the GIF it writes the file of what it recorded: the GIF's path and `.json`. For the main page, that is `assets/race.gif.json`.
- It holds the GIF's size and SHA-256, and the two runs the replay shows.
  - Each run has its work folder's name, its own name, its tokens, seconds and tool calls.
- `--no-runs`: no such file.
- No test can read two runs out of a recording, but it can read that file.
- `bench/race/race_test.py` holds the main page's GIF to it. The GIF is the recording the file tells of. Its two runs are the ones `race.py` takes of the main page's folders today.
- `bench/pictures_test.py` holds those two to the before-and-after picture's.
- So when new results move the median run, the tests fail until the race is recorded again.

## The recording

- VHS records `bench/race/race.tape`, which types `race.py` and nothing else.
- Above the recording, never on it, a band holds still pictures from `assets/cartoon/hero-dark.svg`.
- Claude Code (the little terminal whose glass head holds the goldfish, its brain) is over the pane of Claude Code alone, the Claude Code name tag beside it.
- The elephant (Fewer) is over the pane with Fewer.
- They stand still from the first frame to the last and cover no number of the replay.
- The recording alone, without the band: `RACE_RESULTS=bench/results/NAME vhs bench/race/race.tape -o race.mp4`. Several folders: one space between, no space inside a path. Not set: the main page's folders.
