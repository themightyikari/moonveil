# First dive • Windows x64

[Back to the aquarium](README.md) · [Detailed manual](MOONVEIL.md) · [Hardware and timing](ENGINEERING.md)

## Build from source

1. Get the [source ZIP](https://github.com/themightyikari/moonveil/archive/refs/heads/moonveil.zip) or clone this fork. Extract the ZIP before opening PowerShell in the folder containing Cargo.toml.
2. Install [Rust](https://rustup.rs/) for x64 MSVC and [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with Desktop development with C++ and the Windows SDK.
3. Locate the x64 copy of `dxc.exe` in the SDK. Put it on PATH or set `$env:DXC` to that executable in the build shell. The build script compiles the ray shaders even when the native path will run.
4. Build and preview a sample population.

```powershell
cargo build --release --locked --bin pc-aquarium
.\target\release\pc-aquarium.exe --window --native --demo --reef Moonveil --hour 21.5
```

Close the preview before switching to the live desktop.

```powershell
.\target\release\pc-aquarium.exe --wallpaper --controls
```

For a desktop shortcut, target the executable with **--wallpaper --controls** and set **Start in** to its folder. To start quietly at sign-in, use a second shortcut with just **--wallpaper** in the Windows **shell:startup** folder. Use one startup entry. Opening the controls shortcut again contacts the running aquarium. A covered wallpaper can stay asleep until the desktop becomes visible.

## Compatibility

| Path | What it needs | What it can show |
|---|---|---|
| Native | Windows x64 and a working wgpu adapter | All reefs, creature animation, raster lighting, camera, dock and photo tools |
| Experimental RTX | Prepared compatible DirectX 12 runtime, provider components and drivers | Optional reconstruction, display tuning and aquarium wallpaper interpolation |
| Ray queries | RTX path and DXR 1.1 support | Shadows, occlusion and reflections subject to live capability checks |
| Website | Browser with WebP and H.264 support | Local artwork and recordings independent of the renderer |

This is a Windows fork. See the [original PC Aquarium](https://github.com/ahmtsahin/pc-aquarium) for its other platforms. No external runtime DLLs are bundled. Native users do not need to find additional plug-ins.

## Around the dock

Select **Full** to expand from one or two rows. Drag the Move grip to position it. **Hide** collapses the dock. Click to feed a fish, click open water to scatter food, and use the middle button to startle in wallpaper mode. In a focused window use the right button instead.

<details>
<summary><b>1　 Tank</b></summary>

Check CPU, memory and connection totals. Hover a flag to identify the programs behind it. Use the tray to switch to a focused window.

![Tank controls using demo data](docs/art/tab0.webp)

</details>

<details>
<summary><b>2　 Fish</b></summary>

Lower Fish scale for a wider sense of distance. Visible fish controls density separately. Choose Whale class to favor a model, or use Auto for one special giant at a time. A zero Giant scale disables the special pair.

![Fish controls using demo data](docs/art/tab1.webp)

</details>

<details>
<summary><b>3　 Light</b></summary>

Combine Garden, Glow and Reef glow. Reef follows the local animation. Steady, Pulse and Wave override it. The rate remembers 25–200% independently for each habitat.

![Light controls using demo data](docs/art/tab2.webp)

</details>

<details>
<summary><b>4　 GPU</b></summary>

Display sets output and scene sizes. The optional RTX path also offers neural stage, passes, frame pacing and ray controls. An unavailable provider limits the controls you can use. Check live status before assuming an effect is active.

![GPU controls using demo data](docs/art/tab3.webp)

</details>

<details>
<summary><b>5　 Perf</b></summary>

Read the base rate separately from generated output. For a lighter workload use the economy options. For no rendering at all use Pause.

![Perf controls using demo data](docs/art/tab4.webp)

</details>

<details>
<summary><b>6　 Creatures</b></summary>

Pick a portrait and open its information card. Set appearance, size, visibility or a count. The process population still limits the available fish. Selecting a portrait never starts an app.

![Creatures controls using demo data](docs/art/tab5.webp)

</details>

<details>
<summary><b>7　 Camera</b></summary>

Switch among Normal, Dolly, Arc and Tripod. Adjust framing with pan, tilt and zoom. Screen records the displayed effects. Clean and Clean 4K use a separate native render without the dock.

![Camera controls using demo data](docs/art/tab6.webp)

</details>

<details>
<summary><b>8　 Scenes</b></summary>

Select a live habitat preview. Try a scene, undo it, then save a favorite to A, B or C. These memories include camera, clock and tuning. Underwater sound is synthesized locally and starts muted.

![Scenes controls using demo data](docs/art/tab7.webp)

</details>

**Ocean +** places the wreck to the left, right, at the reef default, or out of sight. Use Roaming to bring back the visitor rotation. The prehistoric toggle adds the plesiosaur. The memory-driven megalodon has its own rule.

**Save / Load** keeps six named slots per supported page and six for all tuning. Use a window to type a custom name. Saving a scene captures a broader set of choices. Your live processes and their positions stay independent.

| In a focused window | Result |
|---|---|
| H / R / T | Toggle panel / cycle reef / change time |
| B / C / J | Glow / coral / deep-sea life |
| W / F11 | Wallpaper / fullscreen |
| F12 | Save photo |
| Pause | Pause or resume the tank |

**Ctrl+Alt+Shift+P** works globally when registered. The tray shows its availability.

## Troubleshooting

- **Black or stationary desktop.** Reveal the desktop, check the tray for Resume, then use the controls shortcut. Manual pause persists until resumed or the application closes. A cold start can take several seconds.
- **Shader compiler missing.** Verify the SDK x64 compiler path with `Get-Command dxc.exe` or check the full file selected by DXC.
- **GPU controls unavailable.** Launch the native preview above. The public source does not include the optional proprietary runtime.
- **A new setting disappeared.** A pinned wallpaper neural preset can override its fields on entry. Select Last used or update the pinned slot.
- **Need memory back.** Use Quit in the tray. Pause keeps the scene resident. Remove only your Moonveil startup shortcut if you no longer want automatic launch.

Settings live under `%APPDATA%\PC Aquarium Studio`. Back up settings.txt, presets.json and wallpaper-dlss5.txt before moving an installation. Photographs go to the PC Aquarium Studio folder in Pictures.

## What data is visible?

The live aquarium uses local program names, memory, CPU and network connections. Country hints come from an embedded table. Before posting a screenshot or a bug report, use **--demo** and review the image for anything you want to keep private.
