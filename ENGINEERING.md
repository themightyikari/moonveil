# Rendering and measurement notes

[Interactive lab](https://themightyikari.github.io/moonveil/#lab) • [Source overview](README.md) • [Raw timing table](docs/study.csv)

## What reaches the desktop

```mermaid
flowchart LR
 A[Programs or demo population] --> B[Swim, feed and pose]
 B --> C[wgpu scene and shadows]
 C --> D[Raster color, depth and motion]
 D --> E[Native post processing]
 D --> F[Optional DXR queries]
 F --> G[Reconstruction and optional neural passes]
 G --> H[Wallpaper interpolation]
 H --> I[Dock and presentation]
 E --> I
```

The [simulation](src/sim) retains each fish’s disposition between snapshots. [Fish shaders](src/gfx/shaders/fish.wgsl) follow local body coordinates so pigment moves with the skin. The [renderer](src/gfx/renderer.rs) draws a single floor range and its active garden. Scene thumbnails refresh in rotation, one miniature raster view per base frame while that page is visible.

### Where the checkerboard came from

In the old Pacific capture, rows of dark dashes followed the shallow slope. Disabling DXR removed them. Animated vertical displacement and reef-specific drops had moved the visible surface away from a shared ray mesh. The fix selects the same triangles for raster, velocity and [ray queries](src/rtx/dxr.rs). A passing animal now disturbs surface shading. The [terrain generator](src/scene/env/floors.rs) varies spacing and diagonals, accumulates normals and samples the supporting triangle for stones and shells. The optional garden can disappear without taking the terrain with it.

![Pacific through the former ray artifact](docs/art/pacific-after.webp)

### Light and reconstruction

The experimental DirectX 12 path issues inline DXR 1.1 queries before upscaling. Shadow, ambient occlusion and reflection controls affect separate contributions. Samples apply per enabled effect. Roughness spreads reflected rays. Moving fish instances update their transforms. Secondary rays approximate deforming fins and vegetation with resting geometry. Translucent jellies and particles stay outside the ray structure. A hidden reflection can use an approximate color.

Select the output first and the input second. At 16∶9, 1280 × 720 contains 921,600 pixels. A 2560 × 1440 target has four times that many. The lab’s resolution pair uses the native renderer at full and half scale. The earlier timing study used a separate RTX path.

In 1.0.5 the public `--dx12` route uses a regular DXGI swap chain. Ray queries and the aquarium interpolator run independently of Streamline. If the optional runtime passes verification, Moonveil requests only DLSS feature 0 on the selected adapter, tags color, depth and motion and checks the evaluation result. Without SR it disables subpixel jitter and retains motion history for interpolation. The earlier experimental “DLSS 5” controls require a different provider. The public downloader supplies neither that provider nor NVIDIA Frame Generation. [Runtime integration](src/rtx.rs) · [Bindings](src/streamline.rs) · [Downloader](tools/release/DlssSetup.cs)

### Frame generation and budgets

The [wallpaper interpolator](src/rtx/interpolate.rs) uses [GPU compute](src/rtx/interpolate.wgsl), depth and motion vectors. It can submit a base image plus one intermediate at 30 base FPS, or two intermediates at 20. The aquarium’s own interpolation produced the cited output numbers. They do not demonstrate hardware NVIDIA Frame Generation on an RTX 3080.

Full detail keeps the selected scene dimensions and ray count. Adaptive quality can lower sample count, raster scale and eventually the base cap. The neural input stays at the requested size to avoid model reloads. Restoring quality takes sustained headroom. If you need the GPU back immediately, use Pause. A covering window taking at least 90% of each aquarium display also suspends normal wallpaper work. Quit releases resident resources.

## Investigating the 31 ms interval

A 1.0 Pacific run recorded a 31.0 ms interval. The sample affected consecutive overlapping windows and aged out before the final report. Five-second counters missed the individual cause. Later diagnostics separated scheduled time, wake-up, dispatch, event-loop delay, copy submission and the return from Present. Periodic diagnostic writes were a source of CPU overruns in subsequent testing and were deferred. The original 31 ms interval cannot be assigned to a particular stage. The terrain artifact was a separate problem.

## Comparison protocol

1. Use a stable display mode, the same open applications, fixed reef, time, camera and ray count. Record actual surface, target and input sizes independently.
2. Close the normal instance for an isolated run. Use the prepared RTX executable for the same display path. The native binary is useful for raster comparisons.
3. Run the following from a working RTX installation. The temporary no-throttle switch keeps the test alive if the desktop becomes covered.

```powershell
$env:MOONVEIL_TRACE_FRAMES = '1'
try {
  .\Moonveil.exe --wallpaper --reef Pacific --hour 9 --tab 4 --no-throttle --exit-after 120 > Pacific.out 2> Pacific.log
} finally {
  Remove-Item Env:MOONVEIL_TRACE_FRAMES -ErrorAction SilentlyContinue
}
```

4. Inspect [the analysis script](tools/release/analyze_pacing.py). Its preset checks require matching test profiles. Discard the first five seconds after output starts. Calculate FPS from elapsed submission time. Sort intervals longest first and divide 1,000 by the mean of the slowest 1% or 0.1% in milliseconds. With short traces the latter can represent just three intervals.
5. Report the base and output rates separately. The UI’s rolling window and the entire post-warm-up trace cover different intervals. A submission timestamp does not measure physical scanout.

## 1.0.4 results

On one RTX 3080 with Vivid pre, two ray samples, a 720p scene, a 1440p target and a 1080p Windows host, two 70-second launches produced these post-warm-up samples. Application startup is excluded.

| Reef | Sample | Base | Output | 1% low | 0.1% low | Maximum |
|---|---:|---:|---:|---:|---:|---:|
| Pacific | 48.7 s | 29.95 | 60.00 | 58.66 | 57.95 | 17.27 ms |
| Moonveil | 49.0 s | 29.99 | 60.00 | 58.67 | 57.83 | 17.36 ms |

The [seven-location study](docs/study.csv) predates these floors. Its 540p and 720p runs had different targets and some Windows host sizes differed. Treat the comparison as a set of configurations, not a controlled estimate of the input size alone.
