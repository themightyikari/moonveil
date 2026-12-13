<p align="center"><a href="https://themightyikari.github.io/moonveil/"><img src="docs/art/social.jpg" width="100%" alt="Moonveil · PC Aquarium Studio. An orca passes above a violet reef."></a></p>
<p align="center"><img src="docs/art/plate.svg" width="96%" alt="Studio 1.0.5 · Windows x64 · Seven reefs · 21 portraits · Rust and wgpu"></p>
<p align="center"><strong><a href="https://themightyikari.github.io/moonveil/">Explore the atlas</a>　·　<a href="https://themightyikari.github.io/moonveil/#cinema">Watch the films</a>　·　<a href="https://github.com/themightyikari/moonveil/releases/latest/download/Moonveil-Setup-x64.exe">Download for Windows x64 ↓</a>　·　<a href="MOONVEIL.md">User guide</a></strong></p>

# Moonveil

Open a browser and look for a whale. Start a build and watch the bonito accelerate. Leave a chat app running and a clownfish may take up residence beside the anemone. Moonveil turns the programs on a Windows desktop into a living reef.

**Created from [Ahmet Sahin’s PC Aquarium](https://github.com/ahmtsahin/pc-aquarium).** Ahmet built the original desktop aquarium and the idea of letting system activity animate it. This independent Windows fork by [themightyikari](https://github.com/themightyikari) builds on that work with seven habitats, new models and behaviors, a floating studio dock and an experimental DX12 renderer. [Credits and licensing](CREDITS.md)

<p align="center"><a href="https://themightyikari.github.io/moonveil/#cinema"><img src="docs/art/swim.webp" width="100%" alt="Loop of the orca model swimming above the reef. Open the cinema for the trailer."></a><br><b>▶ <a href="https://themightyikari.github.io/moonveil/#cinema">Watch the 28-second trailer</a></b>　·　<a href="docs/films/trailer.mp4">MP4</a>　·　<a href="docs/art/giants.webp">Still frame</a></p>

<p align="center"><a href="#read-the-water">The simulation</a>　·　<a href="#seven-ways-down">Reef atlas</a>　·　<a href="#meet-the-cast">Bestiary</a>　·　<a href="#motion-notebook">Art breakdowns</a>　·　<a href="#screening-room">Cinema</a>　·　<a href="#inside-the-renderer">Engineering</a></p>

## Read the water

| What you see | What drives it | What to try |
|---|---|---|
| A fish grows | Memory use, species and scale controls | Hover over the fish to identify its program. |
| A tail beats harder | CPU activity and the species’ stroke rhythm | Watch a developer tool during a build. |
| A flag rises in a bubble | Network connections and a local IP range lookup | Compare the bubbles with the fish’s connection list. |
| A giant takes the channel | A qualifying process crosses the memory threshold | Try **Fish → Whale class → Auto**. |
| A squid drifts into view | Ambient visitor rotation | Pick a visitor in **Ocean +**. |

Click a fish to offer a flake. The jaw opens on approach and the fish turns back toward the current. Click empty water to scatter a handful.

<img src="docs/art/current.svg" width="100%" alt="">

## Seven ways down

Select **Full** on the dock, then choose a habitat by name. **Scenes** shows live previews. Each picture opens the corresponding reef study.

| Habitat | Notes from the reef |
|---|---|
| [![Moonveil at 21:30](docs/art/moonveil-after.webp)](https://themightyikari.github.io/moonveil/#reef-moonveil) | **Moonveil · Opal Veil**<br>Torch polyps and folded rosettes. Follow the cyan seams past the amphora. Opal light catches the lips of violet folds, then drifts across the silt. Two worn arches leave a dark lane for the passing giants. |
| [![Lagoon at 11:30](docs/art/lagoon-after.webp)](https://themightyikari.github.io/moonveil/#reef-lagoon) | **Lagoon · Pearl Tide**<br>Antlers and rose cups. A limestone arch catches the light above a field of little shell fragments. The sand is shallow enough to carry a long ripple, with warm highlights on its crest. |
| [![Ember at 17:45](docs/art/ember-after.webp)](https://themightyikari.github.io/moonveil/#reef-ember) | **Ember · Cinder Rise**<br>Lace fans and chimneys. Look through the slit between the volcanic walls. Hot seams cut through a bed of cinders. The fans repeat the branching of the seams on a much larger scale. |
| [![Abyss at 22:00](docs/art/abyss-after.webp)](https://themightyikari.github.io/moonveil/#reef-abyss) | **Abyss · Twin Pulse**<br>Vents and sea pens. The channel drops between cobalt deposits. Light comes in pairs along the pens. Let your eyes settle on the darkest part of the shot and watch the small blue signals cross it. |
| [![Pacific at 09:00](docs/art/pacific-after.webp)](https://themightyikari.github.io/moonveil/#reef-pacific) | **Pacific · Sun Lace**<br>Tiered tables and staghorns. The tables form pink terraces above crushed coral. The opening below the shark gives a long view of the sand banks and made a ray-tracing defect easy to spot. |
| [![Kelp at 14:00](docs/art/kelp-after.webp)](https://themightyikari.github.io/moonveil/#reef-kelp) | **Kelp · Fireflies**<br>Feather plumes and chalices. Fronds divide the water into narrow windows. Look down for arcs of mossy shingle and flecks of ochre leaf litter. The smallest dots of light travel between the plants. |
| [![Ruins at 16:00](docs/art/ruins-after.webp)](https://themightyikari.github.io/moonveil/#reef-ruins) | **Ruins · Gilded Echo**<br>Chalices, fans and low domes. A broken line of paving leads past the jar toward submerged steps. Green patina interrupts the stone. Low domes leave the architecture readable from across the tank. |

The newest floor pass uses a different mesh for each habitat. Raster depth, motion vectors and DXR use the same bed. That change removes the broken rows of shadows once visible under the distant shark in Pacific. [Drag the comparison slider](https://themightyikari.github.io/moonveil/#lab) or read the [rendering notes](ENGINEERING.md).

## Meet the cast

[![The 21 in-engine portraits arranged in the order used by the aquarium](docs/art/portraits.png)](https://themightyikari.github.io/moonveil/#guide)

**[Search the field guide](https://themightyikari.github.io/moonveil/#guide)** · [Read all 21 profiles](BESTIARY.md) · [Compare the sharks](https://themightyikari.github.io/moonveil/#sharks)

Only one special giant can occupy the channel. In Auto, the largest eligible process at or above 2,000 MB gets a turn. The owner keeps its model until it closes or drops below 1,600 MB. That gap keeps the silhouette stable when memory usage fluctuates. Other whales can still appear as humpbacks.

## Motion notebook

Follow a sample from the desktop into the tank. The clips below run at normal speed with 10 preview frames per second. Click a preview for the film or follow the code links to see how the movement works.

```mermaid
flowchart LR
    A[Live programs or demo] --> B[Species and scale]
    B --> C[Swim and feed]
    C --> D[Mesh and pose]
    E[Visitor clock] --> D
    D --> F[Reef lighting]
    F --> G[Desktop]
```

### 01　A mouth that can take a bite

<a href="docs/films/feeding.mp4"><img src="docs/art/motion-feeding.webp" width="34%" alt="Stacked feeding study, comparing the bream’s jaw movement"></a> <a href="docs/films/sharks.mp4"><img src="docs/art/motion-sharks.webp" width="63%" alt="Megalodon turns above purple corals"></a>

*Left • A stacked bream comparison. Right • The rebuilt megalodon in profile.*

Try a click on the fish itself. As the flake arrives, the upper and lower jaw turn around their own pivots. A recessed lining unfolds into the opening. The previous pose is retained so that the moving lip has a useful motion vector. On the megalodon, moving the mouth underneath a projecting snout was as important as changing the angle of the jaw.

[Jaw deformation](src/gfx/shaders/fish.wgsl#L92-L137) · [Large-animal geometry](src/fish/giants.rs) · [Earlier and revised shark profiles](https://themightyikari.github.io/moonveil/#sharks)

### 02　Why the tentacles trail

[![The two long squid feeding clubs follow the shorter arms as the mantle contracts](docs/art/motion-tides.webp)](docs/films/tides.mp4)

*Giant squid • Opening four seconds of Seven Lights.*

Pick **Ocean + → Squid**. Start at the mantle and follow a single arm to the tip. The base turns before the tip. The two long tentacles carry a slower wave to the paddle-shaped clubs. The renderer applies the pose again for the earlier frame when estimating motion.

[Arm and club motion](src/gfx/shaders/visitors.wgsl#L38-L105) · [Anatomy test](src/gfx/visitors.rs#L225-L271) · [Visitor scheduler](src/gfx/visitors.rs#L31-L89)

### 03　An appointment at the reef

![A creature selected in the field guide dock](docs/art/tab5.webp)

Select **Creatures → Ambient** and leave Life on. The cleaner wrasse waits near shelter until it has a suitable client. A client holds station while the cleaner approaches and pecks. A burst or a feeding event can interrupt the visit. The little pause in the school is a useful clue that two animals are responding to each other.

[Visit decisions](src/sim/behavior.rs#L162-L230) · [Cleaner behavior](src/sim/cleaner.rs#L15-L115) · [The memory thresholds for giants](src/sim/mod.rs#L199-L203)

## Screening room

| Film | Length | What to watch |
|---|---:|---|
| [Seven lights](docs/films/tides.mp4) | 0:27 | A moving squid and seven different coral lighting patterns |
| [Passing through](docs/films/visitors.mp4) | 0:30 | Turtle, squid, octopus, hammerhead, whale shark and plesiosaur |
| [The heavyweights](docs/films/giants.mp4) | 0:16 | Orca flukes and a megalodon’s sweeping tail |
| [Under the snout](docs/films/sharks.mp4) | 0:14 | Blacktip and megalodon modeling studies |
| [The last inch](docs/films/feeding.mp4) | 0:30 | Stacked feeding and animation comparisons |
| [Night watch](docs/films/ambient.mp4) | 1:00 | A silent, repeatable aquarium session |

These films document several development builds. The atlas stills show the 1.0.4 terrain. Open the [cinema](https://themightyikari.github.io/moonveil/#cinema) for chapters and playback controls.

<img src="docs/art/current.svg" width="100%" alt="">

## Start a tank

**[Download Moonveil for Windows x64 ↓](https://github.com/themightyikari/moonveil/releases/latest/download/Moonveil-Setup-x64.exe)**　·　[Release notes, source and SHA-256](https://github.com/themightyikari/moonveil/releases/latest)

Run the 7.2 MB installer and choose **Launch Moonveil**. Your aquarium starts behind the desktop icons. Open the shortcut again to bring back the dock. The installer is unsigned, so Windows may show an unknown publisher warning. No compiler, account or network connection is needed after downloading the base installer.

| Choose | What you get |
|---|---|
| **Moonveil Native** | All seven reefs, live process fish, sound and photo tools. Start here for the simplest setup. |
| **Moonveil DX12** | Ray tracing on DXR 1.1 hardware and Moonveil’s wallpaper interpolation. Both work offline. |
| **Moonveil DLSS Setup** | Optional Super Resolution on supported GPUs. Review the terms, then download directly from NVIDIA’s GitHub release. |

To change graphics modes, **quit from the tray first**, then launch the other shortcut from Start. [DLSS walkthrough and removal](START.md#optional-dlss-super-resolution)

<details>
<summary><b>Build from source</b></summary>


**[Download the source ZIP](https://github.com/themightyikari/moonveil/archive/refs/heads/moonveil.zip)** · [Windows setup and controls](START.md) · [Troubleshooting](START.md#troubleshooting)

Install stable Rust for Windows x64 MSVC, Visual Studio C++ Build Tools and the Windows SDK. Make the SDK’s DirectX Shader Compiler available as `dxc.exe` on PATH or set `DXC` to its full path. From the extracted source folder run

```powershell
cargo build --release --locked --bin pc-aquarium
.\target\release\pc-aquarium.exe --wallpaper --controls
```

Use `--dx12` to try the standalone DirectX 12 path. [Build the installer](tools/release/WINDOWS.md) or visit [upstream releases](https://github.com/ahmtsahin/pc-aquarium/releases) for Ahmet’s original edition.

</details>

![Pacific open with the floating aquarium dock](docs/art/controls.webp)

**Want a quieter desktop?** Lower **Fish scale** and **Visible fish** together. **Pause** freezes the scene and suspends sampling, interpolation and sound. The tray offers the same control. A covered wallpaper automatically sleeps. [Camera, sound, presets and shortcuts](MOONVEIL.md)

## Inside the renderer

The native path uses Rust, wgpu and WGSL. The public DX12 edition adds inline DXR 1.1, optional DLSS Super Resolution and aquarium-specific motion interpolation. The following measurements come from an earlier experimental build. Its separate neural provider and NVIDIA Frame Generation are outside the public installer. Moonveil’s interpolator generated the measured intermediate frames.

| RTX 3080 · 1.0.4 | Base FPS | Output FPS | 1% low | 0.1% low | Longest interval |
|---|---:|---:|---:|---:|---:|
| Pacific | 29.95 | 60.00 | 58.66 | 57.95 | 17.27 ms |
| Moonveil | 29.99 | 60.00 | 58.67 | 57.83 | 17.36 ms |

About 49 seconds per sample after warm-up. 720p input, 1440p reconstruction target, 1080p Windows wallpaper surface. These are submission intervals from one system. [Test method and limits](ENGINEERING.md) · [Explore the charts](https://themightyikari.github.io/moonveil/#lab)

## From the first tank to Moonveil

[![A frame from the original PC Aquarium by Ahmet Sahin](media/day.jpg)](https://github.com/ahmtsahin/pc-aquarium)
*The original PC Aquarium by Ahmet Sahin*

![New seafloor, coral gardens and jellyfish in Moonveil at night](docs/art/moonveil-after.webp)
*Moonveil 1.0.4 • Opal Veil at 21:30*

[Project history](HISTORY.md) · [Contribute](CONTRIBUTING.md) · [Report a bug](https://github.com/themightyikari/moonveil/issues/new/choose) · [Original project](https://github.com/ahmtsahin/pc-aquarium)

The upstream MIT notice remains in [LICENSE](LICENSE). The adapted Streamline bindings carry [GPL-3.0-or-later](LICENSE-streamline.txt). See [CREDITS.md](CREDITS.md) for code, data, artwork and runtime provenance.
