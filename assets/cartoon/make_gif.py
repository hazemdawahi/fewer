#!/usr/bin/env python3
"""Makes the cartoon's GIF (assets/cartoon.gif) from its page, assets/cartoon/loop.html.

loop.html?t=SECONDS draws that moment of the 8 s loop and runs no timer, so each frame is one
headless Chrome screenshot (1280 x 720, Chrome in profile folders of its own, never yours), and
ffmpeg joins them: the GIF 800 px wide on one palette (palettegen, paletteuse), at most 3 MB, and
with --mp4 a video for the posts (1280 x 720, H.264, yuv420p, no sound). Standard library only.

  python3 assets/cartoon/make_gif.py --work DIR                    the GIF
  python3 assets/cartoon/make_gif.py --work DIR --mp4 cartoon.mp4  the GIF and the video
  python3 assets/cartoon/make_gif.py --work DIR --at 0,2.5,5 --sheet sheet.png
                                       some moments as PNGs in DIR, and side by side (3 a row)
"""

import argparse
import os
import pathlib
import queue
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
PAGE = HERE / "loop.html"
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
LOOP = 8.0
MAX_GIF = 3 * 1024 * 1024
SIZE = (1280, 720)
# no update checks, sync or reports: the page needs nothing from the network
QUIET = ["--disable-background-networking", "--disable-component-update", "--disable-sync",
         "--disable-domain-reliability", "--no-pings", "--no-first-run", "--no-default-browser-check",
         "--disable-extensions", "--metrics-recording-only"]


def parse():
    a = argparse.ArgumentParser(description=__doc__.split("\n\n")[0], epilog=__doc__.split("\n\n", 2)[2],
                                formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--work", required=True, help="the folder for the frames (made if missing)")
    a.add_argument("--out", default=str(ROOT / "assets" / "cartoon.gif"), help="the GIF (default: assets/cartoon.gif)")
    a.add_argument("--mp4", help="also this MP4 (1280 x 720, H.264, yuv420p, 25 frames a second, no sound)")
    a.add_argument("--fps", type=float, default=12.5, help="frames a second (default 12.5: 8/100 s each, 100 frames)")
    a.add_argument("--width", type=int, default=800, help="the GIF's width (default 800)")
    a.add_argument("--colors", type=int, default=128, help="the GIF's palette (default 128)")
    a.add_argument("--jobs", type=int, default=4, help="Chromes at once (default 4)")
    a.add_argument("--profiles", help="where Chrome's own profile folders go (default: WORK/chrome)")
    a.add_argument("--chrome", default=os.environ.get("CHROME", CHROME), help="the Chrome program")
    a.add_argument("--ffmpeg", default=shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg", help="the ffmpeg program")
    a.add_argument("--reuse", action="store_true", help="join the frames already in WORK, take none")
    a.add_argument("--at", help="only these moments, in seconds, comma separated (WORK/at-NN.png)")
    a.add_argument("--sheet", help="with --at: those moments side by side in this PNG")
    return a.parse_args()


def shoot(chrome, profiles, t, out):
    """One screenshot of the moment t into out, in a free profile folder of ours."""
    prof = profiles.get()
    try:
        if out.exists():
            out.unlink()
        cmd = [chrome, "--headless=new", "--hide-scrollbars", "--force-device-scale-factor=1", *QUIET,
               "--window-size=%d,%d" % SIZE, "--screenshot=" + str(out), "--user-data-dir=" + str(prof),
               PAGE.as_uri() + "?t=%.4f" % t]
        r = subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=120)
        if not out.exists():
            raise RuntimeError("Chrome made no screenshot of t=%.2f: %s" % (t, r.stderr.decode(errors="replace")[-400:]))
    finally:
        profiles.put(prof)


def shoot_all(o, jobs):
    """jobs: (t, path) pairs, taken by o.jobs Chromes at once."""
    base = pathlib.Path(o.profiles) if o.profiles else pathlib.Path(o.work) / "chrome"
    profiles = queue.Queue()
    for k in range(max(1, o.jobs)):
        (base / ("p%d" % k)).mkdir(parents=True, exist_ok=True)
        profiles.put(base / ("p%d" % k))
    with ThreadPoolExecutor(max_workers=max(1, o.jobs)) as pool:
        for f in [pool.submit(shoot, o.chrome, profiles, t, p) for t, p in jobs]:
            f.result()


def ffmpeg(o, *args):
    subprocess.run([o.ffmpeg, "-y", "-v", "error", *args], check=True)


def main():
    o = parse()
    work = pathlib.Path(o.work)
    work.mkdir(parents=True, exist_ok=True)
    if o.at:
        times = [float(x) for x in o.at.split(",") if x.strip()]
        shots = [(t, work / ("at-%02d.png" % k)) for k, t in enumerate(times)]
        shoot_all(o, shots)
        for t, p in shots:
            print("t=%.2f s: %s" % (t, p))
        if o.sheet:
            rows = (len(shots) + 2) // 3
            ffmpeg(o, "-i", str(work / "at-%02d.png"), "-vf",
                   "scale=640:-2:flags=lanczos,tile=3x%d:padding=10:margin=10:color=white" % rows,
                   "-frames:v", "1", "-update", "1", o.sheet)
            print("sheet:", o.sheet)
        return 0
    n = int(round(LOOP * o.fps))
    frames = [(k / o.fps, work / ("f%04d.png" % k)) for k in range(n)]
    if not o.reuse:
        shoot_all(o, frames)
    pattern = str(work / "f%04d.png")
    graph = ("scale=%d:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=%d:stats_mode=full[p];"
             "[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" % (o.width, o.colors))
    ffmpeg(o, "-framerate", str(o.fps), "-i", pattern, "-lavfi", graph, "-loop", "0", o.out)
    size = os.path.getsize(o.out)
    print("%s: %d frames, %.1f frames a second, %d px wide, %d colours at most, %.2f MB"
          % (o.out, n, o.fps, o.width, o.colors, size / 1048576))
    if o.mp4:
        ffmpeg(o, "-framerate", str(o.fps), "-i", pattern, "-vf", "scale=%d:%d:flags=lanczos,fps=25" % SIZE,
               "-c:v", "libx264", "-preset", "slow", "-crf", "18", "-pix_fmt", "yuv420p", "-movflags", "+faststart",
               "-an", o.mp4)
        print("%s: %.2f MB" % (o.mp4, os.path.getsize(o.mp4) / 1048576))
    if size > MAX_GIF:
        print("over 3 MB: try --colors 64, then --fps 12 or --width 720", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
