# The race (bench/race/race.py): a replay of two measured benchmark runs, recorded with VHS.
# It runs nothing but race.py. README.md's GIF again, from the repository's root (it records this
# tape, then lays the cast in a band above the recording, never on it: Claude Code, the little
# terminal whose glass head holds the goldfish, over the left pane, the Claude Code name tag beside
# it, standing still, and the elephant over the right pane):
#   python3 bench/race/render.py --mp4 race.mp4   (the GIF: assets/race.gif)
# With no folder it takes the main page's work folders that are there (bench/results/main-*), their
# runs pooled: the two runs of README.md's before-and-after picture (one rule for both,
# bench.median_run: by tokens, then by dollars, then by folder, then by run name; the lower middle
# one). For one work folder of bench.py alone, or several pooled, name them:
#   python3 bench/race/render.py bench/results/NAME --mp4 race.mp4
#   python3 bench/race/render.py bench/results/NAME bench/results/OTHER --mp4 race.mp4
# The recording alone, without the cast: RACE_RESULTS=bench/results/NAME vhs bench/race/race.tape -o race.mp4
# (RACE_RESULTS: the folders, one space between: the shell below reads it unquoted, one argument a
# folder, so no folder's path may hold a space or a character a shell reads: render.py checks each;
# not set: race.py's own default, as above)
Output race.mp4

Set Shell bash
Set Width 1280
Set Height 720
Set FontSize 28
Set Padding 24
Set LineHeight 1.0
Set Framerate 30
Set Theme { "name": "fewer-race", "black": "#0d1117", "red": "#f85149", "green": "#3fb950", "yellow": "#d29922", "blue": "#58a6ff", "magenta": "#bc8cff", "cyan": "#39c5cf", "white": "#e6edf3", "brightBlack": "#8b949e", "brightRed": "#ff7b72", "brightGreen": "#56d364", "brightYellow": "#e3b341", "brightBlue": "#79c0ff", "brightMagenta": "#d2a8ff", "brightCyan": "#56d4dd", "brightWhite": "#ffffff", "background": "#0d1117", "foreground": "#e6edf3", "selection": "#0d1117", "cursor": "#0d1117" }

Hide
Type@1ms "python3 bench/race/race.py $RACE_RESULTS"
Enter
Sleep 500ms
Show
Wait+Screen@90s /x (fewer|more) tokens/
Sleep 5s
