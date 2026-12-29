#!/usr/bin/env python3
"""Measure what Otto's rendering costs in five fixed scenarios.

    render-baseline.py run [--name baseline] [--runs 3] [--seconds 60]
    render-baseline.py report RESULTS.json [OTHER.json]

Run it in a terminal inside an Otto session on the hardware, built and
started with (see docs/developer/render-baseline.md):

    cargo build --release --features "perf-counters,debug-hooks"
    RUST_LOG=info,otto::perf=debug target/release/otto --tty-udev

Each scenario runs for --seconds, --runs times over. The frame numbers come
from the `otto::perf.frame` lines in Otto's log, GPU busy from intel_gpu_top
and package power from RAPL; the last two need root, so run `sudo -v` first
(without it they are left out). `report` prints the median of the runs and
how far apart they are; with a second file it compares the two.

Leave the machine alone while it runs: open windows, a moving pointer and a
charging battery all show up in the numbers.
"""

import argparse
import datetime
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

# As `bucket_of` in crates/otto-render/src/render_phase_stats.rs.
BUCKETS_PER_OCTAVE = 16
PHASES = ["engine_update", "render_frame", "scene_draw", "skia_flush", "plane_sync", "gpu_time"]
SCENARIOS = ["idle", "typing", "video", "expose", "swipes"]
APP_ID = "otto-render-baseline"
# The debug gesture driver plays one step per tick of this length.
GESTURE_TICK_S = 0.008
SETTLE_S = 4
# Runs further apart than this say more about the harness than about Otto.
MAX_SPREAD = 0.10

# (key, label, unit, must repeat within MAX_SPREAD)
METRICS = [
    ("fps", "flips per second", "", True),
    ("missed_pct", "missed refreshes", "%", False),
    ("engine_update_p50", "engine tick p50", "us", True),
    ("engine_update_p99", "engine tick p99", "us", False),
    ("scene_draw_p50", "Skia record p50", "us", True),
    ("scene_draw_p99", "Skia record p99", "us", False),
    ("render_frame_p50", "render_frame p50", "us", True),
    ("render_frame_p99", "render_frame p99", "us", False),
    ("gpu_time_p50", "GPU time p50", "us", True),
    ("gpu_time_p99", "GPU time p99", "us", False),
    ("gpu_busy_pct", "GPU busy", "%", True),
    ("package_w", "package power", "W", True),
    ("layers", "layers", "", False),
    ("shown", "layers shown", "", False),
    ("occluders", "opaque occluders", "", False),
    ("damage_rects_mean", "damage rects per tick", "", False),
    ("damage_rects_max", "damage rects, most", "", False),
]


# --- the log -----------------------------------------------------------------

FRAME_LINE = re.compile(r"^(\S+)\s+DEBUG otto::perf\.frame: (.*)$")


def parse_histogram(text):
    if text == "-":
        return {}
    return {int(b): int(n) for b, n in (pair.split(":") for pair in text.split(","))}


def parse_frame_line(line):
    """One `otto::perf.frame` window as a dict, or None for any other line."""
    match = FRAME_LINE.match(line.rstrip())
    if not match:
        return None
    fields = dict(re.findall(r"(\w+)=(\S+)", match[2]))
    window = {k: int(v) for k, v in fields.items() if k not in PHASES and v.isdigit()}
    for phase in PHASES:
        window[phase] = parse_histogram(fields.get(phase, "-"))
    window["end"] = datetime.datetime.fromisoformat(match[1].replace("Z", "+00:00")).timestamp()
    return window


def percentile(histogram, q):
    """The q-quantile in µs, spread evenly inside the bucket it falls in."""
    total = sum(histogram.values())
    if not total:
        return None
    rank, seen = q * total, 0
    for bucket in sorted(histogram):
        samples = histogram[bucket]
        if seen + samples >= rank:
            return 2 ** ((bucket + (rank - seen) / samples) / BUCKETS_PER_OCTAVE)
        seen += samples
    return None


def summarise(windows, start, end):
    """The metrics of the windows that mostly lie between start and end."""
    inside = [w for w in windows if start <= w["end"] - w["window_ms"] / 2000 <= end]
    out = {"windows": len(inside)}
    if not inside:
        return out

    def total(key):
        return sum(w.get(key, 0) for w in inside)

    flips, missed = total("flips"), total("missed")
    out["fps"] = flips / (end - start)
    if flips:
        out["missed_pct"] = 100 * missed / (flips + missed)
    for key in ("layers", "shown", "occluders"):
        out[key] = statistics.median(w.get(key, 0) for w in inside)
    if total("damage_ticks"):
        out["damage_rects_mean"] = total("damage_rects") / total("damage_ticks")
    out["damage_rects_max"] = max(w.get("damage_rects_max", 0) for w in inside)
    for phase in PHASES:
        merged = {}
        for w in inside:
            for bucket, samples in w[phase].items():
                merged[bucket] = merged.get(bucket, 0) + samples
        if merged:
            out[f"{phase}_p50"] = percentile(merged, 0.50)
            out[f"{phase}_p99"] = percentile(merged, 0.99)
    return out


# --- power and GPU -----------------------------------------------------------


def sudo_works():
    return subprocess.run(["sudo", "-n", "true"], capture_output=True).returncode == 0


class Energy:
    """Package energy from RAPL, which only root may read."""

    def __init__(self):
        self.zone = None
        for zone in sorted(Path("/sys/class/powercap").glob("intel-rapl:*")):
            try:
                if (zone / "name").read_text().strip() == "package-0":
                    self.zone = zone
            except OSError:
                pass

    def read(self):
        if self.zone is None:
            return None
        got = subprocess.run(
            ["sudo", "-n", "cat", self.zone / "energy_uj"], capture_output=True, text=True
        )
        return int(got.stdout) if got.returncode == 0 else None

    def watts(self, before, after, seconds):
        if before is None or after is None:
            return None
        if after < before:  # The counter wrapped.
            after += int((self.zone / "max_energy_range_uj").read_text())
        return (after - before) / 1e6 / seconds


def gpu_busy(text):
    """Mean render engine load in intel_gpu_top's JSON stream."""
    load = re.findall(r'"Render/3D(?:/0)?":\s*\{\s*"busy":\s*([\d.]+)', text)
    load = [float(x) for x in load[1:]]  # The first sample covers no time.
    return statistics.mean(load) if load else None


# --- scenarios ---------------------------------------------------------------


def foot(script):
    return ["foot", f"--app-id={APP_ID}", "sh", "-c", script]


class Gestures:
    """Feeds the debug gesture driver one pair of swipes at a time.

    The driver reads the next script when it has played the last, and its
    ticks run a little long, so a script for the whole minute would still be
    playing in the next scenario. A pair leaves exposé closed and the
    workspace where it was.
    """

    def __init__(self, lines):
        self.text = "\n".join(lines) + "\n"
        ticks = sum(int(steps) + 2 + int(settle) for _, _, steps, settle in map(str.split, lines))
        self.pair_s = ticks * GESTURE_TICK_S
        self.path = Path(os.environ.get("OTTO_GESTURE_FILE") or runtime_dir() / "otto-gesture")

    def play(self, until):
        started = time.time()
        while time.time() < until - 2 * self.pair_s:
            if not self.path.exists():
                staged = self.path.with_suffix(".new")
                staged.write_text(self.text)
                staged.rename(self.path)  # Never let Otto read half a script.
                started = time.time()
            elif time.time() - started > 5 * self.pair_s:
                self.path.unlink()
                sys.exit(f"Otto never took {self.path}; is it built with debug-hooks?")
            time.sleep(0.1)


def runtime_dir():
    return Path(os.environ.get("XDG_RUNTIME_DIR") or f"/run/user/{os.getuid()}")


def scenario_commands(name, clip, mpv_args):
    if name == "typing":
        # Twelve characters a second: a fast typist, seen from the screen.
        return [foot("while :; do printf x; sleep 0.083; done")]
    if name == "video":
        return [
            ["mpv", "--no-config", "--no-terminal", "--loop=inf", "--no-audio", "--osc=no"]
            + ["--hwdec=auto", "--geometry=1280x720", f"--wayland-app-id={APP_ID}"]
            + mpv_args
            + [str(clip)]
        ]
    if name == "expose":
        return [foot(f"seq {n} {n + 60}; exec sleep infinity") for n in range(10)]
    if name == "swipes":
        return [foot("seq 1 60; exec sleep infinity")]
    return []


SWIPES = {
    # dx dy steps settle: open and close exposé, next and previous workspace.
    "expose": ["0 -20 30 45", "0 20 30 45"],
    "swipes": ["-20 0 30 20", "20 0 30 20"],
}


def stop(processes):
    for p in processes:
        p.terminate()
    for p in processes:
        try:
            p.wait(timeout=5)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()


def measure(name, args, clip, energy, root, log):
    """Runs one scenario once; returns its start, end, GPU busy and power."""
    windows = [
        subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for cmd in scenario_commands(name, clip, args.mpv_arg)
    ]
    gpu_log, gpu = log.with_suffix(".gpu.json"), None
    try:
        time.sleep(SETTLE_S)
        if any(p.poll() is not None for p in windows):
            sys.exit(f"{name}: a window of the scenario did not stay open")
        if root and shutil.which("intel_gpu_top"):
            with gpu_log.open("w") as out:
                gpu = subprocess.Popen(
                    # Ends by itself: a root process is not ours to signal.
                    ["sudo", "-n", "timeout", "-s", "INT", str(args.seconds)]
                    + ["intel_gpu_top", "-J", "-s", "1000"],
                    stdout=out,
                    stderr=subprocess.DEVNULL,
                )
        before, start = energy.read() if root else None, time.time()
        if name in SWIPES:
            Gestures(SWIPES[name]).play(start + args.seconds)
        time.sleep(max(0.0, start + args.seconds - time.time()))
        end, after = time.time(), energy.read() if root else None
        if gpu:
            gpu.wait(timeout=10)
    finally:
        stop(windows)
    busy = gpu_busy(gpu_log.read_text()) if gpu else None
    return {
        "scenario": name,
        "start": start,
        "end": end,
        "gpu_busy_pct": busy,
        "package_w": energy.watts(before, after, end - start),
    }


def test_clip(path):
    """A 1080p60 H.264 clip, so every machine decodes the same thing."""
    if not path.exists():
        if not shutil.which("ffmpeg"):
            sys.exit("the video scenario needs ffmpeg to make its clip, or --clip FILE")
        path.parent.mkdir(parents=True, exist_ok=True)
        print(f"making {path}")
        subprocess.run(
            ["ffmpeg", "-loglevel", "error", "-f", "lavfi"]
            + ["-i", "testsrc2=size=1920x1080:rate=60:duration=20"]
            + ["-c:v", "libx264", "-preset", "fast", "-pix_fmt", "yuv420p", str(path)],
            check=True,
        )
    return path


def session_info():
    try:
        got = subprocess.run(
            ["otto-msg", "-r", "-t", "get_debug_info"], capture_output=True, text=True, timeout=5
        )
        return json.loads(got.stdout)
    except (OSError, ValueError, subprocess.TimeoutExpired):
        sys.exit("Otto does not answer otto-msg; run this inside the Otto session")


def run(args):
    info = session_info()
    if info.get("backend") != "udev":
        sys.exit(f"this session runs on {info.get('backend')}, not on the hardware (--tty-udev)")
    if (info.get("renderer") or {}).get("api") != args.renderer:
        sys.exit(f"this session draws with {info.get('renderer')}, not {args.renderer}")
    if not info.get("log_path"):
        sys.exit("this session writes no log file")
    log = Path(info["log_path"])
    needs = {"typing": ["foot"], "video": ["mpv"], "expose": ["foot"], "swipes": ["foot"]}
    for tool in sorted({t for s in args.scenarios for t in needs.get(s, [])}):
        if not shutil.which(tool):
            sys.exit(f"needs {tool}")

    root = sudo_works()
    if not root:
        print("no sudo: GPU busy and package power are left out (run `sudo -v` first)")
    energy = Energy()
    cache = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
    clip = args.clip
    if "video" in args.scenarios and clip is None:
        clip = test_clip(cache / "otto-render-baseline" / "testsrc-1080p60.mp4")
    if "swipes" in args.scenarios:
        spaces = subprocess.run(
            ["otto-msg", "-r", "-t", "get_workspaces"], capture_output=True, text=True
        )
        spaces = json.loads(spaces.stdout)
        here = {w.get("output") for w in spaces if w.get("focused")}
        if sum(w.get("output") in here for w in spaces) < 2:
            sys.exit("the swipes scenario needs a second workspace on this display")

    args.out.mkdir(parents=True, exist_ok=True)
    out = args.out / f"{args.name}.json"
    if out.exists():
        sys.exit(f"{out} exists; pick another --name")
    minutes = args.runs * len(args.scenarios) * (args.seconds + SETTLE_S + 2) / 60
    print(f"about {minutes:.0f} minutes; starting in 5 s, leave the pointer alone")
    time.sleep(5)

    log_start = log.stat().st_size
    runs = []
    for n in range(args.runs):
        for name in args.scenarios:
            print(f"run {n + 1}/{args.runs}: {name}", flush=True)
            if root:
                subprocess.run(["sudo", "-n", "-v"], capture_output=True)
            runs.append(measure(name, args, clip, energy, root, out))
    # Otto logs a window when it next draws, so an idle one needs a push.
    push = subprocess.Popen(foot("seq 1 60; sleep 3"), stderr=subprocess.DEVNULL)
    time.sleep(3)
    stop([push])

    with log.open(errors="replace") as f:
        f.seek(log_start)
        windows = [w for w in map(parse_frame_line, f) if w]
    if not windows:
        sys.exit(
            f"no otto::perf.frame lines in {log}: Otto needs the perf-counters feature"
            " and RUST_LOG=info,otto::perf=debug"
        )
    for r in runs:
        r.update(summarise(windows, r["start"], r["end"]))
    result = {
        "name": args.name,
        "seconds": args.seconds,
        "session": {k: info.get(k) for k in ("version", "git_commit", "renderer", "outputs")},
        "kernel": os.uname().release,
        "runs": runs,
    }
    out.write_text(json.dumps(result, indent=1) + "\n")
    print(f"\nwrote {out}\n")
    report([result])


# --- report ------------------------------------------------------------------


def by_scenario(result):
    grouped = {}
    for r in result["runs"]:
        grouped.setdefault(r["scenario"], []).append(r)
    return grouped


def values(runs, key):
    return [r[key] for r in runs if r.get(key) is not None]


def spread(numbers):
    middle = statistics.median(numbers)
    return (max(numbers) - min(numbers)) / middle if middle else 0.0


def report(results):
    first, other = results[0], results[1] if len(results) > 1 else None
    noisy = []
    others = by_scenario(other) if other else {}
    for name, runs in by_scenario(first).items():
        head = f"{'median':>12} {'spread':>7}"
        if other:
            head = f"{first['name'][:12]:>12} {'spread':>7} {other['name'][:12]:>12} {'change':>8}"
        print(f"{name:<24}{head}")
        for key, label, unit, repeats in METRICS:
            got = values(runs, key)
            if not got:
                continue
            middle, apart = statistics.median(got), spread(got)
            mark = ""
            if repeats and apart > MAX_SPREAD:
                mark = " !"
                noisy.append(f"{name}: {label}")
            row = f"  {label:<22}{middle:>9.1f} {unit:<2} {apart:>6.0%}{mark:<2}"
            if other:
                theirs = values(others.get(name, []), key)
                if theirs:
                    theirs = statistics.median(theirs)
                    change = f"{(theirs - middle) / middle:+.0%}" if middle else "-"
                    row += f"{theirs:>9.1f} {unit:<2} {change:>8}"
            print(row.rstrip())
        print()
    if len(next(iter(by_scenario(first).values()), [])) < 2:
        print("one run: no spread to judge")
    elif noisy:
        print(f"NOISY: apart by more than {MAX_SPREAD:.0%}: " + "; ".join(noisy))
    else:
        print(f"OK: every run within {MAX_SPREAD:.0%}")


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    commands = parser.add_subparsers(dest="command", required=True)
    r = commands.add_parser("run", help="measure the running session")
    r.add_argument("--name", default="baseline", help="what the results are called")
    r.add_argument("--runs", type=int, default=3)
    r.add_argument("--seconds", type=int, default=60)
    r.add_argument("--scenarios", nargs="+", choices=SCENARIOS, default=SCENARIOS)
    r.add_argument("--renderer", choices=["vulkan", "gl"], default="vulkan")
    r.add_argument("--clip", type=Path, help="video to play instead of the generated one")
    r.add_argument("--mpv-arg", action="append", default=[], help="extra mpv option (repeat)")
    r.add_argument("--out", type=Path, default=Path("render-baseline"))
    s = commands.add_parser("report", help="print results, or compare two")
    s.add_argument("results", type=Path, nargs="+")
    args = parser.parse_args()
    if args.command == "run":
        run(args)
    elif len(args.results) > 2:
        parser.error("report takes one or two files")
    else:
        report([json.loads(p.read_text()) for p in args.results])


if __name__ == "__main__":
    main()
