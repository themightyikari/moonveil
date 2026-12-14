# Moonveil 1.0.6

This guide covers Studio 1.0.6. For the seven connected 3D reefs, see [Moonveil Cove](COVE.md).

[Windows installer](https://github.com/themightyikari/moonveil/releases/download/v1.0.6/Moonveil-Setup-x64.exe) · [Installation and DLSS setup](START.md) · [Release notes](https://github.com/themightyikari/moonveil/releases/tag/v1.0.6)

Choose Native for the standard aquarium or DX12 for ray tracing, motion interpolation and optional DLSS Super Resolution. Open **GPU → DLSS SR** in DX12 to see whether the current frame used the optional runtime. Quit the active aquarium from the tray before switching between Start menu shortcuts.

## Find your aquarium in the aquarium

Open **Full → Tank**. The Moonveil row below the machine’s memory bar follows just the current process by PID, even with another copy open. On Windows the sampler uses private working set when available and the process memory reading otherwise. The display calls 1,048,576 bytes one MB. Hover the orca or press **L** in a focused window to cycle labels. The orca gets priority in the largest-fish labels. Demo mode uses a fictional aquarium.

Development tools, chat, media, office and other ordinary programs can grow into whale-class fish at 2,000 MB and return to their smaller forms below 1,600 MB. Browsers always use a whale-class model. Graphics, security, core programs and service hosts have their own forms. The guest setting applies separately from the resident. **Creatures → Large** controls orca visibility.

[Follow the same mock workload through two aquariums](https://themightyikari.github.io/moonveil/#lab/original) · [Read CPU and GPU graphs](README.md#the-frame-under-the-frame) · [Explore every page](https://themightyikari.github.io/moonveil/#dock)

## Reef floors

Choose a reef to change the underwater landscape along with its coral. Lagoon has shallow rippled sand, Ember has volcanic gravel, Moonveil has glowing opal silt, Abyss has a deep cobalt channel, Pacific has crushed coral, Kelp has mossy stones and Ruins has a broken line of paving slabs.

The visible bed, motion vectors and ray tracing now use matching geometry. Passing giants stir the surface shading without lifting the ground away from its ray-traced shadows. Changing reefs selects a prebuilt mesh. The active floor remains in place with the garden switched off.

## Pause and resume

Click **Pause** in the top row of any dock layout. Use the same button to resume. You can also open the Moonveil icon next to the Windows clock and choose **Pause aquarium** or **Resume aquarium**. The tray shows **Ctrl+Alt+Shift+P** if Windows made this shortcut available. It works while another application has focus. In a focused aquarium window the **Pause** key also works.

Pausing freezes the image, stops frame rendering and interpolation, suspends fish movement and process sampling, and silences the ambient audio. A visible dock gets a final update to show Resume. Closing other windows will not cancel a manual pause. If you resume while the desktop is covered, automatic suspension stays in effect until the aquarium is visible. Manual pause ends when you quit Moonveil. The scene remains in memory for a quick return. Use Quit to release its GPU and system memory.


Opening the app, the desktop shortcut or the sign-in entry starts the wallpaper. Reopening it returns an existing window to the desktop. Use the tray to change modes, or launch with --window. The --controls option reveals the dock without opening a separate window.

Moonveil is the Windows x64 Studio fork of [Ahmet Sahin’s PC Aquarium](https://github.com/ahmtsahin/pc-aquarium). See the [installation guide](START.md). Open the usual wallpaper shortcut, expand **Full**, then select a reef by name. **Scenes** has seven animated previews and three complete scene memories. The **Tank**, **Fish**, **Light**, **GPU** and **Perf** pages stay available. **Ocean +** opens the wreck, visitors and prehistoric controls. In a focused window, **H** shows or hides the panel and **R** cycles habitats.

## Scenes

Select a thumbnail to switch habitats while keeping your controls. The renderer refreshes a single miniature view each base frame only while this page is visible. These views share the live fish, light and time of day. They use a small raster pass and omit the full post-processing chain.

Use **Try** for an unsaved slot. A starts with a Moonveil night arc, B a Pacific dawn dolly and C a Ruins sunset tripod. Starter looks retain the current graphics pipeline, sound level, visitor rules and species choices. **Undo** returns to the previous scene. **Save** replaces a starter with your own memory. Saved slots show **Load** and require a second click to overwrite. Each slot holds the habitat, time setting, lighting, garden, creature settings, camera, ambient sound, labels and tuning including GPU controls. Live applications, positions, language, display selection and dock layout remain independent.

The original **Save / Load** library keeps its own page and all-tuning presets. In the experimental edition, the pinned wallpaper profile overrides its six neural settings on wallpaper startup. This release leaves existing profiles in place. Settings are in `%APPDATA%\PC Aquarium Studio\settings.txt`. The library and pin remain in `presets.json` and `wallpaper-dlss5.txt`.

## Light and gardens

| Habitat | Colony shapes | Reef lighting |
|---|---|---|
| Lagoon | Antlers and rose cups | Pearl Tide in mint and champagne |
| Ember | Lace fans and chimneys | Cinder Rise in scarlet and amber |
| Moonveil | Torch polyps and folded rosettes | Opal Veil in violet, cyan and blush |
| Abyss | Vents and sea pens | Twin Pulse in electric blue |
| Pacific | Tiered tables and staghorns | Sun Lace in pink and ivory |
| Kelp | Feather plumes and chalices | Fireflies in lime and honey |
| Ruins | Chalices, fans and low domes | Gilded Echo in turquoise and gold |

In **Light**, turn **Garden** and **Glow** on and raise **Reef glow** to see the effect. **Reef** selects the habitat animation. **Steady**, **Pulse** and **Wave** override it. The rate buttons go from 25% to 200%. Click the percentage to reset to 100%. Each habitat remembers its own animation and rate. Brightness and the on/off switches are shared. Daylight softens the glow. **B** toggles glow and **C** toggles coral when the window has focus.

## Creatures and field guide

Open **Creatures** and choose Reef, Large, Visitors or Ambient. Click a portrait to customize it or **i** to read its guide. Each of 21 entries has an illustration rendered from the model. You can change size and palette or hide a species. Ordinary program fish use the global density by default. The count buttons request a particular number from the live population, so a species with no eligible programs cannot be summoned this way. Reset to Auto to follow global density. Size multiplies the global slider. The controls never launch or stop applications.

The resident orca represents Moonveil itself. One additional guest can appear alongside it. Auto favors the megalodon when the orca is home. An explicit Orca guest selection can produce two orcas. Ocean visitors use relative visits per rotation and appear individually. Pick the squid under **Visitors** to watch its arms, longer feeding tentacles and mantle move. Return to automatic roaming afterward. The prehistoric option controls the plesiosaur. Lanternfish and the cleaner wrasse require deep-sea life.

## Camera, capture and sound

**Camera** offers Normal, Dolly, Arc and Tripod. Adjust zoom, pan, tilt and travel speed. Enable thirds for framing. **Reset view** returns to the default. Use **Save photo to Pictures** or **F12** in a focused window. PNG files go to `%USERPROFILE%\Pictures\PC Aquarium Studio`. Repeated shots receive distinct names.

- **Screen** captures the displayed rendering path with live effects and overlays.
- **Clean** redraws the scene without the dock, labels or framing guides.
- **Clean 4K** targets a 3840-pixel long edge and preserves aspect ratio within an 8.3-megapixel budget. Both clean modes use native raster rendering without temporal reconstruction or DXR. High-resolution capture and PNG encoding can briefly interrupt presentation.

**Scenes → Underwater sound** starts off. Enable it, then use the five-point volume steps. Stereo water ambience is synthesized locally on a separate thread. Muting or covering the wallpaper fades out playback and releases the audio stream. No system volume setting is changed.

## Performance and verification

The DX12 wallpaper uses depth and motion vectors for the aquarium's own interpolation. The output rate includes generated frames. The base rate counts simulation and rendered frames. A 60 FPS output typically uses 30 base FPS. Under pressure the cadence can change to 20 base frames per second. **GPU → Pacing** reports the output lows. **Full detail** keeps the configured scene resolution and ray count. The adaptive quality controls are optional. Full coverage pauses normal wallpaper updates.

For a reproducible test, keep the monitor, habitat, time option, open apps and GPU profile constant. A timed local run can use `--wallpaper --tab 4 --exit-after 120 --no-throttle`. This diagnostic switch bypasses coverage throttling. Use the normal shortcut for everyday operation. Compare the median and p99 submission intervals, rolling lows and base rate. The two lows use the slowest 18 and single slowest intervals in a full 1,800-frame window. They measure submission timing, not a direct physical display measurement.

Timed tests now buffer periodic diagnostic messages until shutdown to keep file writes off the presentation path. For a frame trace, set `MOONVEIL_TRACE_FRAMES=1` with `--exit-after` and redirect stdout to `Pacific.out` and stderr to `Pacific.log` (substitute the reef name). Use `python tools/release/analyze_pacing.py <log-directory> <csv-directory> Pacific` for a 90-second RTX run at the pinned Vivid pre profile with the garden, wildlife and glow enabled. The script excludes five seconds after the first output and reports lows over the entire remaining sample. Ordinary launches skip tracing and timed diagnostics.

The Studio checkout contains regression tests. Run `cargo test --release --offline --locked --bin pc-aquarium -- --include-ignored --test-threads=1` on a Windows desktop with the build dependencies. Run `tools\release\Test-Release.ps1` for isolated setup and rollback checks. See the [experimental results](ENGINEERING.md) and [measurement table](docs/study.csv).

## Installation and rollback

See the [private build guide](tools/release/README.md) for local package setup and rollback. Quit Moonveil before replacing a running executable. The installer checks the package digest, backs up installed executables and updates existing Native and RTX copies. Rollback checks those hashes before restoring. The archive excludes the machine's GPU runtime and personal settings. A fresh installation into an empty directory runs Native.
