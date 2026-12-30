# Render Baseline

How to measure what Otto's rendering costs on real hardware, before and after
a change. `scripts/render-baseline.py` runs five fixed scenarios in a live
session, several times over, and says whether the runs agree well enough to
compare anything with.

## Running it

The numbers need a session on the hardware: nothing here means much nested or
in a virtual machine. Log out of your normal session first, then, from a text
console:

```sh
cargo build --release --features "perf-counters,debug-hooks"
RUST_LOG=info,otto::perf=debug target/release/otto --tty-udev
```

In a terminal inside that session, with at least two workspaces and every
other window closed:

```sh
sudo -v
scripts/render-baseline.py run --name baseline
```

Three runs of the five scenarios take about 17 minutes. Unplug the charger or
leave it in, but do the same each time, keep the brightness fixed, and leave
the pointer alone. The results land in `render-baseline/<name>.json`.

It needs `foot`, `mpv`, `otto-msg`, and `ffmpeg` once, to make the test clip.
`intel_gpu_top` and `sudo` are optional: without them GPU busy and package
power are left out.

```sh
scripts/render-baseline.py report render-baseline/baseline.json
scripts/render-baseline.py report render-baseline/baseline.json render-baseline/after.json
```

## Scenarios

| Scenario | What happens |
|---|---|
| `idle` | Nothing |
| `typing` | A terminal prints twelve characters a second |
| `video` | A 1080p60 H.264 clip plays in a 1280×720 window |
| `expose` | Exposé opens and closes over ten windows |
| `swipes` | The workspace is swiped back and forth |

Exposé and the swipes go through the scripted gesture driver
(`src/debug_gesture.rs`), so they run the real gesture code, always at the
same speed. That driver is why the build needs `debug-hooks`. Its timer also
wakes the compositor 125 times a second in every scenario: compare idle power
between two such builds, and for what an idle release session draws, measure
`--scenarios idle typing video` on a build with `perf-counters` alone.

## Reading the result

A run counts as repeatable when the metrics marked in the script's `METRICS`
(frame rate, median timings, GPU busy, power) lie within 10% of each other;
those that do not get a `!` and end up in the `NOISY` line. Find out why
before comparing anything with them. The p99s are printed but not judged: a
few slow frames move them.

- **Missed refreshes** are VBlanks that passed without a flip although a frame
  was due since the VBlank before. A frame asked for while the output was idle
  is not counted, nor is one the pass found nothing to draw for.
- **GPU time** runs from the end of the compositor's pass to its fence
  signalling, so it includes waiting behind clients' work.
- **Damage rects per tick** is close to the number of changed layers: one per
  damaged layer, plus removed areas and blur shapes repainted whole.
- **Opaque occluders** are the shown layers that can hide others, the input
  that decides what the engine's occlusion pass costs.

With several displays the counters add up over all of them. Measure with one
unless the second is what you are measuring.

## Where the numbers come from

With `perf-counters`, `crates/otto-render/src/render_phase_stats.rs` collects
each phase's durations and logs once a second, whenever the session draws:

- `otto::perf.compose`, means and maxima for reading by eye. On Vulkan, its
  "flush step timings" line splits `skia_flush` into turning draws into
  command buffers, submitting them, and fencing. `cpu_mean_us` well below the
  sum of the three means the flush waits rather than works;
- `otto::perf.frame`, one line for the script. Timings are histograms
  (`bucket:samples`, sixteen buckets per doubling from 1 µs), because
  histograms add up and percentiles do not. `flips_after` and `uneven` say how
  smooth the motion was: flips by how many refreshes after the previous one
  they came (`4` is four or more), and how many came after a different number
  than the flip before. `pass_start` (VBlank to pass)
  and `flip_wait` (GPU done to VBlank) say where the rest of a period goes.
  Only the log has these, the script leaves them out.

An idle session logs nothing until it next draws, so a line can cover many
seconds; `window_ms` says how many. The scene is counted once per line, not
per frame, as that walks every layer.

## See also

- [Render loop](render_loop.md): when Otto draws, and the frame deadline.
- [Rendering](rendering.md) and [KMS planes](drm_plane.md).
