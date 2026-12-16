# Synchronized aquarium comparison

[Open the 40-second comparison](https://themightyikari.github.io/moonveil/#lab/original) · [Workload](../../docs/workload.csv) · [Timing capture](../../docs/timings.csv)

The left side uses [Ahmet Sahin’s PC Aquarium 0.1.1](https://github.com/ahmtsahin/pc-aquarium/tree/d2e0908d538d6994d29203015434783214c0d679), the common ancestor where this fork began. The right side uses Moonveil 1.0.6. The harness works on separate copies. It bypasses process polling and adds an offline frame writer. The released app uses its normal sampler.

Each second supplies exactly 24 fictional single-process programs. RAM, CPU share, PID, executable, display name, school status, connection count, country and new connections are identical across both sides. Both use the OBS Studio category for the short OBS alias. No private process names, IP addresses or desktop pixels were captured. We compare the decoded inputs consumed by the worlds, including the assigned categories. The models, random motion and camera are each build’s own.

- Workload SHA-256 with LF endings is `352cc170ae9ce2937e15b86679d37e05328400d8c89f41c851938d62417c25a4`.
- Both decoded audit files produced `776ed12b3dfbcef88a623c2b44b889783e96d78d5ca9030765c41498c01cc626`. Each second includes total CPU, used RAM, process and connection counts, plus 24 individual records. Total simulated RAM is fixed at 16 GB.
- Each renderer warms up for 240 ticks on the opening snapshot at 21:30. The film then advances 24 fixed steps per snapshot for 960 frames. Studio uses native raster, 100% population density, life, garden, 175% glow and 145% bloom. The reef changes every 240 frames. This is an art comparison, separate from DLSS, DXR and performance testing.
- A single 960 × 1080 H.264 stream carries both views. Studio fills the upper half and the original fills the lower half. The browser samples the two halves on the same frame. The tracking marker follows projected coordinates, so it may point to a swimmer behind a rock or another animal.

## Reproduce on Windows

Use a full Git clone with the fork history, Rust, Python 3.10+ and FFmpeg. Reserve about 4 GB for the two raw files plus build output. Run from the repository root using fresh folders outside the checkout.

```powershell
foreach ($edition in 'original','studio') {
  python tools/showcase/replay.py "../capture-$edition" $edition
  if ($LASTEXITCODE) { throw 'Prepare failed' }
  Push-Location "../capture-$edition"
  try {
    cargo run --locked --release --bin pc-aquarium -- --demo --lang en --size 960x540 --no-help --no-panel --shot film.rgba
    if ($LASTEXITCODE) { throw 'Render failed' }
  } finally { Pop-Location }
}
python tools/showcase/recording.py ../capture-original ../capture-studio
if ($LASTEXITCODE) { throw 'Inconsistent captures' }
ffmpeg -f rawvideo -pixel_format rgba -video_size 960x540 -framerate 24 -i ../capture-studio/film.rgba -f rawvideo -pixel_format rgba -video_size 960x540 -framerate 24 -i ../capture-original/film.rgba -filter_complex "[0:v][1:v]vstack,format=yuv420p" -c:v libx264 -crf 22 -preset fast -g 48 -movflags +faststart -an replay.mp4
```

## A separate stopwatch

The Perf chart uses a diagnostic DX12 wallpaper run on an RTX 3080 with the demo population and the Performance panel open. An instrumented build buffered the latest dock values every third base frame and wrote them at exit. No screenshots were taken during this measurement. The CSV includes startup. The chart starts at frame 240. The horizontal axis follows sample order and the cursor reports elapsed time relative to that frame. A zero in a lows column means insufficient samples. The two time series are independent CPU and GPU spans. They can overlap and the GPU result can arrive later. The browser’s target line is arithmetic on this fixed recording. It never controls the local desktop.
