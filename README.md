# PC Aquarium Studio

Local Windows fork of [ahmtsahin/pc-aquarium](https://github.com/ahmtsahin/pc-aquarium) at `d2e0908`. The current branch is `studio/tuning`. Earlier versions are on `studio/moonveil` and `studio/reef`. The upstream release links download the original edition.

Open **Moonveil RTX/Moonveil.exe** for the full kit. First launch can take 15–25 seconds while graphics components load. **PC Aquarium Studio.exe** in this folder is the earlier Moonveil release. Keep the two versions separate and run one at a time. **Moonveil comparison.html** one folder up shows the earlier feeding and modeling changes.

Open **Moonveil tuning guide.html** one folder up to compare the presets. **Moonveil scale comparison.jpg** shows both defaults together. These previews use sample data.

## Using the dock

Click **Moonveil · Controls** at the top right when the dock is collapsed. In Tank, **Controls** opens Fish and the reef name opens GPU. The key rows are clickable too. Click the reef name with the minus sign to collapse the dock. On the desktop, tap a slider to set it. Choose **Open aquarium window** in Tank to switch to a focused window.

Drag a slider and release to save. Hover over a slider for a hint. **Reset** applies to the whole selected tab, except that Rays has its own independent presets and reset.

| Tab | What to try |
| --- | --- |
| Tank | Inspect CPU, memory and connection totals. Hover over a flag to see connected programs. |
| Fish | Start at 54% size and 80% visibility. All species share one scale. Visibility uses a stable selection, so hiding fish leaves the system totals intact. Try Sparse for more open water. Choose 0 for flag size or activity alerts to hide them. |
| Light | Adjust exposure, bloom, shafts of light, sharpness, water haze and reef glow. Clear softens highlights. Radiant brings out the corals. B controls whether the glow is enabled. |
| GPU | Open Display, DLSS 5, Pacing or Rays. Eco reduces resolution and disables neural rendering and frame generation. Boost requests 3× generation and a 60 FPS base cap. |

### Display

Choose **Upscale to** first, then **Render at**. The plus and minus buttons step through common heights at the window's aspect ratio. Render scale switches back to a percentage of the chosen output. The scene is fitted to the actual window after upscaling, with the dock drawn at window resolution. **Match window size** follows resizes. Fixed outputs are limited to 4096 pixels wide. Start with 960 × 540 into 1920 × 1080 on a 16∶9 display.

### DLSS 5

Use the checkbox for an on/off comparison. It retains the pass count, strength, structure and tone. Choose 1–4 passes. **Pre-upscale** processes the smaller scene. **Post-upscale** processes the output and can cost substantially more. The plugin skipped evaluations at intermediate scales above Quality in testing, so post mode uses 50–67% or full-size DLAA. Your earlier scale returns when you leave post mode unless you changed it. The footer reports the measured stage, size and pass count when live. Let the plugin finish updating after a change. Rebuilding a feature or allocating a new target can briefly interrupt rendering.

### Rays

Open **GPU → Rays** in the RTX edition. Tap to change a slider in wallpaper mode or drag in a window. The **Ray tracing** checkbox keeps your values for comparisons. **Light** traces one sample per effect, **Reset** restores two and **Ultra** uses four. Each preset also sets effect strengths and roughness. These controls leave your DLSS and frame generation settings alone.

- **Soft shadows** traces visibility toward the surface light. **Ambient occlusion** darkens close contact between fish, rocks and the reef.
- **Reflections** controls reflected light on the water and geometry. **Surface roughness** spreads the reflected rays. Set an effect to zero to skip its rays.
- **Samples per effect** increases the number of rays per enabled effect at the scene resolution. The GPU readout measures the instance structure rebuild and ray pass, averaged over recent frames. It excludes DLSS and the rest of the scene.

The renderer uses inline DirectX Raytracing 1.1 before DLSS. It traces the reef, optional garden and individual fish meshes with current positions, rotations and scales. Secondary rays use resting meshes for fins and plants. Translucent jellyfish and particles do not enter the acceleration structure. Reflections sample the rendered material when visible and approximate colors for hidden surfaces. The native renderer keeps its existing lighting.

### Pacing

**Dynamic FG** requests the plugin's own 60 FPS target. It adjusts generation while keeping the manual multiplier for later. Turn it off to select Off, 2×, 3× or 4× manually. The base cap limits rendered frames. Watch the active multiplier and measured FPS to check what the GPU actually presented. A tilde means an estimate. Focus the window to resume generation. A 60 FPS target is not a guarantee. Manual 4× remains experimental. FG needs at least 540 pixels on the shorter window axis.

The two low readings measure real base frames, including time spent on live setting changes. They use the slowest 1% and 0.1% of up to 1,800 recent frame intervals after 60 warmup frames. The readings appear after 100 and 1,000 samples respectively. Minimized or covered time is excluded.

Wallpaper mode in the RTX edition uses the same DLSS 5 and upscaling path. Desktop windows do not normally have focus, so frame generation may stay idle while the neural pass runs. The screen saver uses native graphics. Fully covering the aquarium window, minimizing it, or covering every wallpaper display stops the render loop, simulation and ongoing process sampling. Lightweight visibility checks continue about every 300 ms. A visible display keeps a spanning aquarium running. Use the tray menu or the Tank button to return to the RTX window.

This RTX 3080 setup uses a third-party compatibility plugin. It is experimental and depends on local GPU runtime versions. Launch with `--native` to bypass the plugin, or run the new **Moonveil Native.exe** from the Studio folder. A build without the local runtime also starts in native mode. The earlier Studio executable shares the settings file and may discard new preferences if it saves changes.

Click in the water to scatter flakes. A ripple marks the click and uneaten flakes fade away. Right-click to startle fish. Hover over a program fish for details. The panel includes a short guide to the controls and dots marking active effects.

The translucent moon jellies and luminous lanternfish are decorative. They do not represent running programs, count toward the fish total or compete for food. The jellyfish mesh and lighting are in `src/gfx/shaders/medusa.wgsl`. Lanternfish use `src/app.rs` and `src/gfx/shaders/fish.wgsl`.

| Key | In the live window |
| --- | --- |
| R | Cycle Lagoon, Ember and Moonveil |
| J | Show or hide jellyfish and lanternfish |
| C | Show or hide the extra coral garden |
| B | Switch bioluminescence on or off |
| T | Cycle morning, noon, sunset, night and system time |
| H / L | Toggle the panel / cycle fish labels |
| P | Open the dock or switch between Fish and GPU |
| F12 | Save a screenshot, including the dock if visible |
| D | Switch between demo fish and live programs |
| W | Switch to wallpaper mode. Use the Tank button or the Studio tray icon to return to the window. |

The **Moonveil Aquarium** desktop shortcut uses `--controls`. It opens the existing aquarium in a window when it is already running, or starts one when closed. The Windows startup entry uses `--wallpaper`. The tray menu can toggle startup and change reef controls in wallpaper mode. Studio keeps its own preferences in `%APPDATA%\PC Aquarium Studio\settings.txt` and uses its own startup entry if enabled. The new tray items and status messages are in English.

To reproduce the build with Rust MSVC, put the Windows SDK DirectX Shader Compiler (dxc.exe) on PATH or set the DXC environment variable to its full path. Then run `cargo build --release --locked --bin pc-aquarium`. The binary will be in `target\release`. Place it in the prepared Moonveil RTX folder as `Moonveil.exe` after closing that instance. Keep the native build outside the runtime folder. Run `cargo test --release --locked --bin pc-aquarium` for the test suite.

The local runtime contains Streamline 2.14.16 under `streamline`, DLSS models under `dlss`, the compatibility plugin at `mfg/MFGUnlocker.dll` and `nvngx_dlssnr.dll` next to the executable. These binaries, logs and runtime settings stay outside Git. Studio uses its own copies. The experimental DirectX 12 path is in `src/rtx.rs`. The Streamline bindings in `src/streamline.rs` were adapted from the local Larp GPU code in vodka-v055-mods under GPL-3.0-or-later. See `LICENSE-streamline.txt` for that component. The upstream aquarium license remains in `LICENSE`. This is a local build with no publication or runtime redistribution.

For a preview, pass `--reef moonveil --glow --garden --life --demo --hour 23.5`. The switches `--no-glow`, `--no-garden` and `--no-life` disable individual effects. The added corals are decorative and share the same simulation as the original, so a fish can occasionally swim through a branch.

The garden meshes are in `src/scene/env/garden.rs`, palettes in `src/scene/mod.rs`, fish patterns in `src/fish/texgen.rs` and lighting in `src/gfx/shaders`.

---

<p align="center">
  <img src="media/icon.png" width="112" alt="PC Aquarium icon">
</p>

<h1 align="center">PC Aquarium</h1>

<p align="center">
  <b>Every program running on your PC is a fish.</b><br>
  Memory is its size, CPU is its speed, and every network connection bubbles to the surface<br>
  carrying the flag of the country it goes to.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/made%20with-Rust-CE422B?logo=rust&logoColor=white" alt="Made with Rust">
  <img src="https://img.shields.io/badge/renderer-wgpu%20(Vulkan%20%2F%20DX12)-1F6FEB" alt="Rendered with wgpu">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/single%20exe-13%20MB-2EA043" alt="A single 13 MB exe">
  <img src="https://img.shields.io/badge/network-nothing%20leaves%20your%20PC-2EA043" alt="Nothing leaves your PC">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2EA043" alt="MIT license"></a>
</p>

<p align="center">
  <img src="media/hero.webp" width="100%" alt="The aquarium: whales, sharks, tangs and clownfish labelled with program names">
</p>

<p align="center">
  <a href="media/showreel.mp4"><b>▶ Watch the one-minute showreel</b></a>
  &nbsp;·&nbsp; <a href="#download">Download</a>
  &nbsp;·&nbsp; <a href="#features">Features</a>
  &nbsp;·&nbsp; <a href="#built-with-rust">Built with Rust</a>
  &nbsp;·&nbsp; <a href="README.tr.md">Turkish</a>
</p>

PC Aquarium is a live picture of your computer. It runs as a **live wallpaper behind your desktop
icons**, as a window, fullscreen, or as a screensaver. It is one small `.exe` written in Rust: no
installer, no runtime, no account, no telemetry.

## What am I looking at?

- 🐋 **Size is memory.** A browser holding 3 GB is a humpback whale. A 3 MB helper is a sardine.
- 💨 **Speed is CPU.** An idle program drifts. A busy one races around and pants bubbles from its gills.
- 🫧 **Bubbles are network connections.** Each one carries the flag of the country the connection
  goes to. Local network traffic gets a `LAN` bubble.
- 🚪 **Open a program and its fish swims in** from the edge. Close it and the fish swims away.
- 🐳 **Outgrow 2 GB and it becomes a whale.** A program that swells while you watch turns into a
  humpback on the spot, and turns back once it slims down.

<p align="center">
  <img src="media/species.jpg" width="100%" alt="The eleven species and the kinds of programs they stand for">
</p>

<details>
<summary><b>Who is which fish?</b></summary>

<br>

| Programs | Fish |
|---|---|
| Browsers (Chrome, Edge, Firefox, Brave…) and anything using more than 2 GB | Humpback whale |
| Windows Defender and other security software | Shark |
| `svchost` instances and small helper processes | A school of sardines |
| Developer tools (VS Code, Python, Node, terminals, Docker…) | Bonito |
| Chat and mail (Discord, Teams, WhatsApp, Outlook…) | Clownfish, living around the anemone |
| Music, video, games (Spotify, VLC, Steam…) | Blue tang, yellow tang, Moorish idol |
| Office and file tools (Word, Excel, OneDrive, Notepad…) | Sea bream |
| Windows core processes (Explorer, Registry, System…) | Grouper |
| Graphics and GPU software (Blender, Photoshop, the desktop compositor…) | Manta ray |

All processes of one program become a single fish: Chrome's dozens of processes are one whale.
Its memory is the sum of their private working sets, the number Task Manager shows in its Memory
column. The biggest programs, and anything you have just opened, get a fish of their own; the
small fry join the sardine school. The 2 GB rule follows a program while it runs: above 2 GB it
turns into a whale, and below 1.6 GB it turns back into what it was.

</details>

## Features

### Play with it

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="media/feed.webp" width="100%" alt="Clicking drops food and the fish gather to eat"><br>
      <b>Left click: feed them.</b> Food sinks from where you clicked and everyone nearby comes to eat.
      In wallpaper mode, click the desktop.
    </td>
    <td width="50%" valign="top">
      <img src="media/startle.webp" width="100%" alt="A right click makes the school scatter"><br>
      <b>Right click: startle them.</b> Fish near the cursor bolt away and regroup.
      Small fish also keep their distance from the shark on their own.
    </td>
  </tr>
</table>

### Ask any fish who it is

Hover a fish to see the program behind it: memory, CPU, open connections and the countries it
talks to. Hover a flag in the panel to see **which programs are connected to that country**; only
their fish stay labelled in the tank.

<p align="center">
  <img src="media/hover.webp" width="100%" alt="Hovering a whale shows its info card; hovering a flag lists the programs connected to that country">
</p>

<details>
<summary><b>The info card up close</b></summary>

<br>

<p align="center">
  <img src="media/card.jpg" width="100%" alt="Google Chrome as a humpback whale: 2.75 GB of memory, 21 connections to six countries">
</p>

</details>

### It follows your clock

The light follows your PC's clock from dawn to night. Press <kbd>T</kbd> to pick a time yourself.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="media/day-night.webp" width="100%" alt="A full day in twelve seconds">
    </td>
    <td width="50%" valign="top">
      <img src="media/morning.jpg" width="49%" alt="Morning"> <img src="media/day.jpg" width="49%" alt="Noon"><br>
      <img src="media/sunset.jpg" width="49%" alt="Sunset"> <img src="media/night.jpg" width="49%" alt="Night">
    </td>
  </tr>
</table>

### The tank mirrors your system

- **CPU load is the current.** The harder your processor works, the stronger the water moves.
- **Memory pressure clouds the water.** As RAM fills up, the tank gets murkier.
- **A system panel** shows CPU, memory, process and connection counts, and the busiest countries.
- **Little notices** tell you which program just joined the tank and which one swam away.

### Lives on your desktop

- **Live wallpaper** behind your desktop icons. Clicking the desktop feeds the fish, a middle
  click startles them and hovering still works. When your windows cover every screen it drops
  to 2 frames per second, so it costs next to nothing while you work.
- **Window, fullscreen or screensaver.** Copy the file as `pc-aquarium.scr`, right click it and
  choose Install.
- **A tray icon** holds every setting, including "Start as wallpaper when Windows starts".
- **Smooth by design.** The 30 FPS wallpaper is locked to your display's refresh, so slow
  swimmers glide instead of stuttering.

### One aquarium across all your screens

With more than one monitor you choose where it lives: the main screen, another screen, or
**all screens as one wide tank** where fish swim from one monitor to the next. The panel and
notices stay on your main screen.

<p align="center">
  <img src="media/two-screens.webp" width="100%" alt="Two monitors showing one continuous aquarium">
</p>

<p align="center">
  <img src="media/two-screens.jpg" width="100%" alt="The full 3840×1084 frame spanning two screens">
</p>

### It speaks your language

Eight languages: English, Turkish, German, French, Spanish, Italian, Portuguese and Russian.
It starts in your Windows display language when that is one of them, and in English otherwise.
You can switch at any time from the tray menu or with <kbd>G</kbd>, and it remembers your choice.
Numbers, country names and the names of Windows' own programs follow the language too.

<p align="center">
  <img src="media/languages.jpg" width="100%" alt="The system panel in eight languages">
</p>

### And the small things

- Name labels for the big fish, for every fish, or for none.
- **Demo mode** swaps your real program list for sample data, handy for screenshots. Every image
  on this page was made that way.
- Press <kbd>S</kbd> to save a clean screenshot to `Pictures\PC Aquarium`.
- Your choices are remembered between runs.
- If the graphics card cannot keep up it lowers its own render resolution, and it restarts
  itself after a driver reset.

## Download

Download the zip from the [latest release](../../releases/latest), unzip it and double click
`pc-aquarium.exe`. There is nothing to install.

- **Requires** Windows 10 or 11 (64-bit) and a graphics card with Vulkan or DirectX 12.
- **Unzip it first.** It also runs straight from inside the zip, but "start with Windows" would
  then remember a temporary folder.
- The exe is not code-signed, so Windows SmartScreen may ask once. Choose **More info**, then
  **Run anyway**. You can also [build it yourself](#build-from-source).

## Controls

| Key | What it does |
|---|---|
| <kbd>W</kbd> | Wallpaper mode, behind the desktop icons |
| <kbd>F11</kbd> or <kbd>F</kbd> | Fullscreen |
| <kbd>L</kbd> | Name labels: big fish / all / off |
| <kbd>H</kbd> | System panel |
| <kbd>M</kbd> | Screen: main / second / … / all screens |
| <kbd>T</kbd> | Time of day: your clock / morning / noon / sunset / night |
| <kbd>D</kbd> | Demo data |
| <kbd>S</kbd> or <kbd>F12</kbd> | Save a screenshot |
| <kbd>G</kbd> | Next language |
| <kbd>Esc</kbd> | Quit |

**Mouse:** left click feeds, right click startles, hovering shows details. As a wallpaper the
right click opens Windows' own desktop menu, so there the middle click startles.

In wallpaper mode the window gets no keyboard, so everything is in the menu of **the fish icon
in the notification area**: wallpaper mode, fullscreen, screen, panel, labels, time of day, demo
data, screenshot, language, start with Windows, quit.

<details>
<summary><b>Command line options</b></summary>

<br>

| Option | What it does |
|---|---|
| `--wallpaper` | Start as a live wallpaper |
| `--fullscreen` | Start fullscreen |
| `--monitor N` | Screen to use (1 is the main one); the menu choice by default |
| `--span` | Stretch across all screens: one wide aquarium |
| `--demo` | Use sample data instead of your real programs |
| `--labels big\|all\|off`, `--no-panel` | Labels and panel |
| `--hour 0-24` | Fix the time of day |
| `--fps N` | Frame cap (30 by default as wallpaper), snapped to a divisor of the refresh rate |
| `--scale 0.3-1` | Scene render scale; lower it on slow graphics cards |
| `--lang code` | Interface language: `en`, `tr`, `de`, `fr`, `es`, `it`, `pt` or `ru`; your Windows display language by default |
| `--shot file.png` | Render one frame without opening a window (`--size 1920x1080`, `--warm seconds`) |
| `/s` | Run as a screensaver |

</details>

## Privacy

**Nothing leaves your computer.** PC Aquarium makes no network requests at all.

- It reads the names, memory and CPU use of running processes, and the list of open TCP
  connections. That is the same information Task Manager shows.
- The country of a connection is looked up in a table **built into the exe**, so no address is
  ever sent anywhere to be resolved. Behind content delivery networks the table gives the country
  the address is registered in, not where the server really sits.
- It writes only what you ask for: your settings in `%APPDATA%\PC Aquarium\settings.txt`,
  screenshots when you press <kbd>S</kbd>, and one registry value if you turn on "start with Windows".

## Built with Rust

The whole thing is one Rust binary. There is no engine, and the program ships no image, model or
font file: **every fish, every texture, every rock and every flag is generated by code** when it
starts. The only data it carries is the IP-to-country table.

| | |
|---|---|
| **Language** | Rust, about 13,600 lines, plus about 1,000 lines of WGSL shaders |
| **Rendering** | [`wgpu`](https://wgpu.rs) on Vulkan or DirectX 12: caustics, shadow map, 4× MSAA HDR scene, bloom, light shafts, tone mapping |
| **Fish** | Meshes and scale textures built procedurally per species, animated in the vertex shader |
| **Behaviour** | Schooling (boids), territory lanes, steering with turning inertia, feeding, fleeing the shark |
| **System data** | [`sysinfo`](https://crates.io/crates/sysinfo) for processes, the Windows process list for memory as Task Manager counts it, the Windows TCP table for connections, an embedded binary-search table for countries |
| **Windows integration** | [`windows-sys`](https://crates.io/crates/windows-sys): the desktop wallpaper layer, tray icon, multi-monitor layout, DWM-locked frame pacing |
| **Text and UI** | [`fontdue`](https://crates.io/crates/fontdue) glyphs in a small custom immediate-mode painter |
| **Flags** | 74 flags drawn with a few lines of code each; other countries get a two-letter badge |
| **Languages** | One translation table for eight languages; a test fails if any text is missing in any of them |
| **Tests** | 55 unit tests, from fish behaviour to the tray menu |

Deciding who becomes which fish is a `match` (from `src/sim/mod.rs`, comments translated):

```rust
pub fn species_for(cat: Category, key: &str, mem_mb: f32) -> SpeciesId {
    let h = hash_str(key);
    let ordinary = matches!(cat, Category::Dev | Category::Chat | Category::Media | Category::Office | Category::Other);
    if mem_mb >= WHALE_MB && ordinary {
        return SpeciesId::Whale; // anything that hoards 2 GB is a whale
    }
    match cat {
        Category::Browser => SpeciesId::Whale,
        Category::Security => SpeciesId::Shark,
        Category::SystemHost => SpeciesId::Sardine,
        Category::Dev => SpeciesId::Bonito,
        Category::Chat => SpeciesId::Clown,
        Category::Media => [SpeciesId::BlueTang, SpeciesId::YellowTang, SpeciesId::Idol][(h % 3) as usize],
        Category::Office => SpeciesId::Bream,
        Category::Core => SpeciesId::Grouper,
        Category::Graphics => SpeciesId::Manta,
        Category::Other => OTHERS[(h % 7) as usize], // unknown programs get a stable pick
    }
}
```

<details>
<summary><b>Where things live</b></summary>

<br>

```
src/
├── main.rs          window, wallpaper and screensaver modes, frame pacing, command line
├── app.rs           ties data, simulation, renderer and interface together
├── sim/             the aquarium: fish behaviour, schooling, food, bubbles
├── fish/            species, procedural meshes and textures
├── scene/           camera, light for each hour of the day, rocks, plants and sand
├── gfx/             wgpu renderer, WGSL shaders, text and interface painter
├── hud.rs           panel, info cards, labels, notices
├── flags.rs         the flags, drawn in code
├── lang.rs          the eight interface languages and their translation table
└── sys/             processes, connections, countries, settings, tray icon,
                     wallpaper layer, screens, refresh-locked timing
tools/make_media.py  renders the pictures and clips on this page
tools/release.ps1    builds the exe for publishing, without local paths in it
```

Comments in the source are in Turkish. Error messages and command line output are in English
(and Turkish); everything you see in the aquarium itself comes in all eight languages.

</details>

## Build from source

You need [Rust](https://rustup.rs) with the MSVC toolchain.

```
cargo build --release
cargo test
```

The exe appears in `target\release\pc-aquarium.exe`.

A plain release build carries the paths of your home and project folders inside the exe (they are
part of the libraries' error messages). To build the file you publish without them:

```
powershell -File tools\release.ps1
```

Every picture and clip on this page is rendered by the program itself, with demo data. To make
them again (needs Python with Pillow and NumPy, and ffmpeg):

```
python tools/make_media.py target/release/pc-aquarium.exe media
```

To refresh the country table, download DB-IP's free "IP to Country Lite" CSV and run:

```
cargo run --release --bin geoprep -- dbip-country-lite-YYYY-MM.csv assets/ipcountry.bin
```

## Performance and limits

Measured on an AMD Radeon 780M (integrated graphics) at 1920×1080:

| | |
|---|---|
| Window or fullscreen | 60 frames per second |
| Live wallpaper | 30 frames per second, about 6% of one CPU core, about 440 MB of memory, most of it graphics memory |
| Wallpaper across two screens (3840×1084) | 30 frames per second |
| Desktop fully covered by windows | 2 frames per second |

- Most of that memory is the fish textures and the frames being drawn; with integrated graphics
  it comes out of ordinary RAM. Task Manager's Memory column shows it right after start, then drops
  to about 15 MB once Windows trims the program's working set; the Shared GPU memory column on the
  Details tab still shows it.
- Windows only. Wallpaper mode was tested on Windows 11; Windows 10 uses an older desktop
  layout that the code also handles but that has not been tested.
- The fish and the scenery are generated by code. They look good from the couch, not under a
  microscope.
- Across several monitors the frame timing follows the main display.

## Credits

Country lookup uses the free IP to Country Lite database by [DB-IP](https://db-ip.com),
licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

The Rust crates this program is built with are listed in [THIRD-PARTY.md](THIRD-PARTY.md).

## License

PC Aquarium is released under the [MIT License](LICENSE): use it, change it and share it freely,
as long as the license text stays with it. The country table keeps its own license (CC BY 4.0),
and so do the crates it is built with.
