# Moonveil Cove · The diver’s field guide

[Watch the seven-reef swim](https://themightyikari.github.io/moonveil/cove/) · [Crossing chart](#crossing-chart) · [Your PC in the water](#your-pc-in-the-water) · [Controls](#controls) · [Frame times](#frame-times) · [Back to Moonveil](README.md)

The best seat in this aquarium is a striped beach chair at the bottom of Tropical Lagoon. There’s a hat, a coconut and a small red crab who has been saving the seat for herself. Swim past her, turn left behind the outrigger and you can follow the sand all the way to a volcanic vent field.

**[Download Moonveil Cove 1.1.1 for Windows x64](https://github.com/themightyikari/moonveil/releases/download/v1.1.1/Moonveil-Cove-Setup-x64.exe)** · [Release notes, SHA-256 and source](https://github.com/themightyikari/moonveil/releases/tag/v1.1.1)

The seven reefs share one stretch of water. You can leave the camera drifting, steer through a passage or keep a particular view as your wallpaper. The fish still follow the fortunes of the programs on your PC. The [Studio 1.0.6 installer](START.md) contains the earlier desktop aquarium.

## Install on Windows

1. Download **Moonveil-Cove-Setup-x64.exe** from the release above. The installer is unsigned, so Windows may show an unknown publisher warning. Check the file’s SHA-256 against the release before running it. You do not need Rust or a compiler.
2. Run the per-user installer. It installs into `%LOCALAPPDATA%\Programs\Moonveil Cove` by default. A desktop shortcut and sign-in startup are optional. The startup task stays hidden if an existing Studio or PC Aquarium sign-in command would conflict.
3. Open **Moonveil Cove** for a window with local process fish or **Moonveil Cove Demo** for a simulated school.
4. For desktop mode, exit other aquarium wallpapers and open **Moonveil Cove Wallpaper** in Start. Use **Swim in Moonveil Cove** to take control. When switching renderers, exit the active wallpaper from the tray first. Try **Moonveil Cove Native Wallpaper** for the raster fallback.

**Optional DLSS Super Resolution.** All seven reefs work without downloading NVIDIA files. On supported hardware, exit Cove and open **Moonveil Cove DLSS Setup** in Start. Review the terms before choosing the separate 276 MB download. The helper checks the SHA-256 of the official archive. Reopen Cove and use **F4** to check the active features. Run the helper again to remove the optional files.

**Settings and removal.** On first launch Cove can import previous Studio tuning, then saves independently in `%LOCALAPPDATA%\Moonveil Cove`. Uninstall from Windows Settings under Apps. Personal settings stay in place. The shipped build omits the optional experimental Vivid Pre provider used for some of the footage.

## Startup

[Watch the loading screen](https://themightyikari.github.io/moonveil/cove/loading.mp4) replay the timing from the window test.

In a window or as wallpaper, Cove shows an animated progress bar while it prepares the seven reefs. Each stage advances the bar when it finishes. The light keeps moving while a longer task runs. Click **×** to cancel, or press **Esc** with the loading screen in focus.

Cove 1.1.1 prepares fish, scenery and shaders in parallel and includes Microsoft’s DirectX Shader Compiler (DXC). On one Windows PC, DX12 renderer setup took **8.3 seconds**, down from **167.7 seconds** in 1.1.0. The installed build drew its first frame in **9.25 seconds** in a window with simulated fish and **9.55 seconds** in wallpaper mode with live process fish. Both used ray tracing, 1280×720 input, 2560×1440 output and DLSS off. Launch time depends on hardware and drivers.

## First dive

1. **Take the controls.** Choose **Swim** above the taskbar. In Moonveil, press <kbd>3</kbd> for Moon Arch and hold <kbd>W</kbd>. Once through, turn around with a mouse drag. The wreck has a very different silhouette from here.
2. **Pick a frame.** Press <kbd>Space</kbd> to rise or <kbd>C</kbd> to dive. Try lining up a school of fish between the arch and the ship.
3. **Keep the view.** In wallpaper mode, press <kbd>Esc</kbd> or click **Keep**. The camera stays where you left it while the fish swim behind your icons. **Home** restores the opening drift of the current reef.

> **First destination** · Choose Abyss beside Home, enter Swim and press **4** to visit the whale fall.

## Crossing chart

Press <kbd>M</kbd> for **Places**. Pick the departure point in either column, then hold <kbd>W</kbd>. Each crossing works both ways. Watch the seabed and the shafts of light change over 22–34 metres.

| From the shallows toward Abyss | Back toward Moonveil |
| --- | --- |
| **Moonveil** · 3 Moon Arch → Ruins | **Ruins** · 7 To Cove → Moonveil |
| **Ruins** · 5 Jade Passage → Kelp | **Kelp** · 1 Lantern Run → Ruins |
| **Kelp** · 7 To Pacific → Mid-Pacific | **Mid-Pacific** · 1 Kelp Channel → Kelp |
| **Mid-Pacific** · 7 To Lagoon → Tropical Lagoon | **Tropical Lagoon** · 1 Pacific Pass → Mid-Pacific |
| **Tropical Lagoon** · 7 To Ember → Ember | **Ember** · 1 Lagoon Pass → Tropical Lagoon |
| **Ember** · 7 To Abyss → Abyss | **Abyss** · 1 Ember Gate → Ember |

For a shortcut, choose a reef beside **Home** or press <kbd>N</kbd> while swimming. The view fades across in about a second and a half. The shoals keep their territories.

## Seven reefs, 42 places

The numbers below match the top row of your keyboard. Each reef has six stops. **4** always takes you to a wreck or, in the deepest water, a whale fall.

### 01 · Moonveil

![A lavender lobster stands beside a pearl in brass rings. Jellyfish float above violet sea fans.](docs/cove/moonveil.webp)

**1** Pearl Court · **2** Violet Garden · **3** Moon Arch · **4** The Wreck · **5** Far Side · **6** Nacre Garden

Lyra, a lavender squat lobster, guards the pearl inside the brass rings. For a look at the *Drowned Crescent*, swim along the break in the deck until you can see daylight between the ribs. At Far Side, look back through the arch. Then visit Nacre Garden to find the striped shell hidden behind the opening camera.

### 02 · Ruins

![David’s head rises above a turquoise mosaic. A blue lobster patrols beneath the broken lintel on the right.](docs/cove/ruins.webp)

**1** Threshold · **2** Marble Court · **3** Regent’s Step · **4** The Oar Bed · **5** Jade Passage · **6** High Steps

Start at the arch of *David’s* brow and follow the curls down into shadow. The model comes from [a museum scan of a plaster cast](https://open.smk.dk/en/artwork/image/KAS2232). Down by the cracked slab, a pair of antennae gives away Regent the blue-clawed lobster. If you still feel eyes on you as you leave, check the painted bow of the merchant galley.

### 03 · Kelp

![A brass diving bell glows beside a stone arch framing the sunken tug. Golden kelp rises on both sides.](docs/cove/kelp.webp)

**1** Lantern Run · **2** Diving Bell · **3** Moss’s Pool · **4** Steam Tug · **5** Needle Arch · **6** Sun Canopy

At the edge of the pool, wait for a piece of seaweed to grow legs. That’s Moss, the decorator crab. Swim past the amber glass of the diving bell and through Needle Arch to find the tug leaning on its side. Rise into the canopy and look across the blades to catch the thin gold edges.

### 04 · Mid-Pacific

![A silver flying boat rests on pale sand, with a broken yellow wingtip lying beside its exposed engine.](docs/cove/pacific.webp)

**1** Kelp Channel · **2** Weather Buoy · **3** Skipper’s Shelf · **4** Flying Boat · **5** Clam Garden · **6** Blue Drop

Three little wind cups sit on the buoy. Skipper, the spiny lobster on the opposite terrace, has a much better idea of the current. Trace the red stripe beneath the flying boat’s seven windows, then circle the engines. One propeller tip has snapped clean off. After dark, switch on **Glow** over the clams and follow the turquoise folds.

### 05 · Tropical Lagoon

![A spotted red crab faces a striped chair under a parasol. Beyond them, an outrigger sits beside a limestone arch.](docs/cove/lagoon.webp)

**1** Pacific Pass · **2** Beach Chair · **3** Poppy’s Pool · **4** Outrigger · **5** Sunburst Garden · **6** Tide Arch

Poppy, the spotted swimming crab, has paddles on her back legs. Look down from just above her shell to see them. Across the sand, a second sun rises on the sail of the outrigger. Find the tear in the painted border, then dive between the two hulls for a look at the lashings under the deck.

### 06 · Ember

![A glowing stone lantern and orange fans light the volcanic floor. A red submarine rests in the distance.](docs/cove/ember.webp)

**1** Lagoon Pass · **2** Stone Lantern · **3** Cinder’s Shelf · **4** Research Sub · **5** Firelace Garden · **6** Black Smokers

The little bells under the lantern roof mark the start of Cinder’s watch. The amber crab patrols the shelf while the research sub sits empty. Look through the broken dome for the pilot’s seat, then follow the lines down to the basket of sample tubes. Set the light to night and watch a pulse travel through the Firelace fans.

### 07 · Abyss

![A blue clock with a brass rim and a pale yeti crab flank the path to a whale skeleton.](docs/cove/abyss.webp)

**1** Ember Gate · **2** Tide Clock · **3** Tuft’s Bank · **4** Whale Fall · **5** Midnight Choir · **6** Crystal Spires

Turn right beyond the gate. The brass clock keeps aquarium time. Slip behind the crescent dial to see the gears, then look down for Tuft the yeti crab combing the sediment with fuzzy arms. Across the canyon, brittle stars and shell colonies have moved into the whale’s ribs. At Midnight Choir, follow a pulse of light down a chain of bells.

## Your PC in the water

Try this at **Whale Fall**. Click open water just above the ribs, then back away. The food stays where you put it. Up to ten nearby process fish can gather there. Hover over one to read the program name, RAM, CPU and GPU activity where Windows supplies it. Click a particular fish to offer it the first flake. Press the mouse wheel to disperse the gathering and clear leftover food.

The sampler groups related processes and keeps updating their fish even when they’re outside the view. Memory changes can move a fish into a different size class. Whales stay on their own routes. The background schools, jellyfish and seven shore residents belong to the scenery.

**Try a live comparison.** Press <kbd>F3</kbd> for **CPU + GPU** and watch a program’s history as you give it some work. In **Studio → Perf**, check the aquarium’s own rendering cost. Press <kbd>L</kbd> to switch to simulated readings before showing someone around.

## Controls

Keyboard shortcuts work in Swim and the standalone window.

| Action | Input |
| --- | --- |
| Swim, rise, dive, accelerate | **W A S D** · **Space** up · **C** down · hold **Shift** |
| Look around | Drag or use the arrow keys |
| Tour Moonveil, open Places, cycle reefs | **G** · **M** · **N** |
| Keep the wallpaper view, resume local drift | **Esc** or **Keep** · **Home** or **R** |
| Change the time of day, toggle Glow | **T** · **B** |
| Open controls, Studio, activity graphs, GPU settings | **F1** · **F2** · **F3** · **F4** |
| Hide the interface, save a photo | **H** · **F12** saves to `Pictures\Moonveil Cove` |
| Pause or resume | **P**, the tray menu or **Ctrl + Alt + Shift + P** when available |

Cove saves your camera separately from your graphics settings. **Home** leaves your tuning intact. Use **Save / Load** to keep alternate looks. Rendering and sampling rest when another window covers the wallpaper.

## Frame times

Two runs of the same swim on one Windows PC, measured after warm-up on 14 December 2026. Each covered all seven reefs and six passages with simulated PC activity. The test used 1280 × 720 upscaled to 2560 × 1440, one Vivid Pre pass, ray tracing and dynamic frame generation.

| Run | Rendered FPS | Generated FPS | Output FPS | 1% low | 0.1% low | Slowest frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 29.69 | 30.31 | 60.00 | 58.25 | 55.89 | 18.42 ms |
| 2 | 30.00 | 30.00 | 60.00 | 58.68 | 57.18 | 18.10 ms |

The lows include generated frames. Each run measured 4,680 presentations, so the 0.1% figure covers only four frame intervals. The [156-second film](https://themightyikari.github.io/moonveil/cove/#tour) plays the route at half speed using the native renderer.

**What ran during the test?** Cove uses its own depth and motion interpolation for dynamic frame generation. Ray tracing and interpolation depend on your GPU and driver. The test machine also had a local experimental provider for Vivid Pre. The installer includes neither the test machine’s personal settings nor its experimental graphics runtime. Check the activity indicators under **F4** to see what’s running on your machine.

In a separate 21-minute simulation, all 131,029 sampled fish centres were in open water. Fins and tails can still brush scenery. At half population density, the whale fall feeding test brought five process fish close enough to inspect. Two caught a flake. [See every stop and feeding result](docs/cove/measurements.txt) or [replay the chart](https://themightyikari.github.io/moonveil/cove/#soundings).

---

Moonveil is [themightyikari’s](https://github.com/themightyikari) fork of [Ahmet Şahin’s PC Aquarium](https://github.com/ahmtsahin/pc-aquarium). The idea of letting live processes populate an aquarium began there. The head of *David* uses the public-domain scan of cast KAS2232 from Statens Museum for Kunst.

[Return to the project](README.md) · [Explore the seven reefs](https://themightyikari.github.io/moonveil/cove/) · [Credits](CREDITS.md)
