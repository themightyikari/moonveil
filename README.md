<h1 align="center">Moonveil</h1>
<p align="center"><strong>A living Windows aquarium where your running programs become fish.</strong><br>
Built by <a href="https://github.com/themightyikari">themightyikari</a> on <a href="https://github.com/ahmtsahin/pc-aquarium">Ahmet Şahin’s PC Aquarium</a>.</p>

<p align="center"><strong><a href="https://github.com/themightyikari/moonveil/releases/download/v1.1.1/Moonveil-Cove-Setup-x64.exe">↓ Download Moonveil Cove 1.1.1 for Windows x64</a></strong><br>
All seven reefs in one 3D aquarium · <a href="https://github.com/themightyikari/moonveil/releases/tag/v1.1.1">Release notes and SHA-256</a> · <a href="COVE.md">Setup and controls</a></p>

<p align="center"><a href="https://themightyikari.github.io/moonveil/cove/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/cove/abyss.webp"><img src="docs/cove/seven.webp" width="100%" alt="A moving tour of Moonveil, the marble court, a kelp forest, a submerged plane, a tropical lagoon, Ember and a whale fall in the Abyss."></picture></a></p>

<p align="center"><strong><a href="https://themightyikari.github.io/moonveil/cove/#tour">▶ Watch the 2:36 swim</a>　·　<a href="https://themightyikari.github.io/moonveil/cove/#atlas">Explore 42 places</a>　·　<a href="https://themightyikari.github.io/moonveil/cove/#night">Compare the light</a>　·　<a href="cove/">Cove source</a></strong></p>

## Seven reefs, one swim

Open enough tabs and your browser might become a whale. **Moonveil Cove** lets you follow it. Swim under the arch in the pearl garden, turn between the marble columns and come up into a forest of gold. Six passages connect all seven reefs in both directions.

[![The seven reef chapters start at 0:00, 0:24, 0:48, 1:12, 1:36, 2:00 and 2:24. Open the interactive route.](docs/cove/route.svg)](https://themightyikari.github.io/moonveil/cove/#tour)

### Install the 3D aquarium

1. [Download the Cove installer](https://github.com/themightyikari/moonveil/releases/download/v1.1.1/Moonveil-Cove-Setup-x64.exe) and run **Moonveil-Cove-Setup-x64.exe**. The installer is unsigned, so Windows may show an unknown publisher warning. [Check the release and SHA-256](https://github.com/themightyikari/moonveil/releases/tag/v1.1.1).
2. Open **Moonveil Cove** from Start for a window, or **Moonveil Cove Wallpaper** to swim behind the desktop icons. Close any other aquarium wallpaper first.
3. Choose **Swim** and press **M** for all six places in your current reef. Choose **Moonveil Cove Demo** from Start to explore with simulated activity.

**Faster first dive.** The [animated loading screen](https://themightyikari.github.io/moonveil/cove/loading.mp4) shows which job is running and advances as work finishes. Click **×** to cancel. On our [DX12 test PC](COVE.md#startup), renderer setup fell from 167.7 to 8.3 seconds. The first frame appeared after 9.25 seconds in a window and 9.55 seconds as wallpaper. Your timing will vary.

You don’t need to install a compiler. For the native renderer, exit the wallpaper and open **Moonveil Cove Native Wallpaper**. The earlier [Studio 1.0.6](#start-a-tank) is a separate fixed-camera edition.

**Optional DLSS Super Resolution** runs on supported GPUs. The installer includes no NVIDIA DLLs. Open **Moonveil Cove DLSS Setup** from Start to review NVIDIA’s terms and choose whether to download the 276 MB package.

<table>
<tr>
<td width="33%" valign="top"><a href="https://themightyikari.github.io/moonveil/cove/#reef/ruins/2"><img width="100%" src="docs/cove/ruins-motion.webp" alt="The camera circles the submerged head of David."></a><br><strong>01 · The marble court</strong><br>Swim around an 1890 plaster cast of David. Regent, the lobster, has claimed the best shade under the fallen stone.<br><br><a href="https://themightyikari.github.io/moonveil/cove/#film/24">Ruins · 0:24 ↗</a></td>
<td width="33%" valign="top"><a href="https://themightyikari.github.io/moonveil/cove/#reef/ember/4"><img width="100%" src="docs/cove/ember-motion.webp" alt="An orange research sub rests beyond the glowing firelace fans."></a><br><strong>02 · The empty seat</strong><br>Look through the bow of the research sub. Beyond it, orange fans give way to violet chains of light.<br><br><a href="https://themightyikari.github.io/moonveil/cove/#film/132">Ember Gate · 2:12 ↗</a></td>
<td width="33%" valign="top"><a href="https://themightyikari.github.io/moonveil/cove/#reef/abyss/4"><img width="100%" src="docs/cove/abyss-motion.webp" alt="A school glides over the exposed ribs of the whale fall."></a><br><strong>03 · The whale fall</strong><br>Follow the jaw to the ribs. Look for tiny colonies on the bones, then turn back to see a brass clock keeping aquarium time.<br><br><a href="https://themightyikari.github.io/moonveil/cove/#film/144">Abyss · 2:24 ↗</a></td>
</tr>
</table>

### Take the camera

Choose **Swim**, use **WASD** and drag to look around. **Esc** keeps the view behind the desktop icons. **Home** restores the local drift. A reef button fades to the next view, or you can swim every metre yourself. [Find both ends of every passage](COVE.md#crossing-chart).

| Try the interactive study | Watch for |
|---|---|
| [Gather the process fish](https://themightyikari.github.io/moonveil/cove/#life) | Leave a flake hanging in open water. Nearby fish swim in for inspection. Press the mouse wheel in Cove to send them away. |
| [Drag the light across the reef](https://themightyikari.github.io/moonveil/cove/#night) | Look for gold points on the kelp, electric blue clam mantles and the glowing bell chains of the Midnight Choir. |
| [Replay a frame-time peak](https://themightyikari.github.io/moonveil/cove/#soundings) | Choose any of 13 sections to watch the same stretch of the journey. Both measured runs include generated frames. |

<details><summary><strong>Under the hood · 9,360 measured frames and a 21-minute fish survey</strong></summary>

Two wallpaper runs on one Windows PC used simulated activity, 720p upscaled to 1440p, one Vivid Pre pass, DXR and dynamic GPU interpolation. Each averaged 60.00 presented FPS, with about 30 rendered frames per second. The 1% lows were 58.25 and 58.68 FPS. The 0.1% lows were 55.89 and 57.18 FPS, based on four intervals per run. Optional graphics libraries were present on the test system. Results vary by computer.

A separate simulation sampled 131,029 fish positions across 42 viewpoints. Every sampled body centre was in open water. Fins and tails may still brush scenery. [View the measurements](docs/cove/measurements.txt) · [Explore the graphs and download the CSV](https://themightyikari.github.io/moonveil/cove/#soundings)

</details>

## PC Aquarium Studio · Windows x64

<p align="center"><img src="docs/art/plate.svg" width="96%" alt="Studio 1.0.6 · Windows x64 · Seven reefs · 21 portraits · Rust and wgpu"></p>

**[Install Studio](START.md)** · [User guide](MOONVEIL.md) · [Interactive atlas](https://themightyikari.github.io/moonveil/) · [Studio 1.0.6 release](https://github.com/themightyikari/moonveil/releases/tag/v1.0.6)

Start a build and watch the bonito accelerate. Leave a chat app running and a clownfish may take up residence beside the anemone.

**Thank you to [Ahmet Şahin](https://github.com/ahmtsahin/pc-aquarium)** for the original aquarium and the idea of letting system activity animate it. This independent fork adds new models and behaviors, reef lighting, a floating Studio dock and an experimental DX12 renderer. [Credits and licensing](CREDITS.md)

<p align="center"><a href="https://themightyikari.github.io/moonveil/#cinema"><img src="docs/art/swim.webp" width="100%" alt="Loop of the orca model swimming above the reef. Open the cinema for the trailer."></a><br><b>▶ <a href="https://themightyikari.github.io/moonveil/#cinema">Watch the 28-second trailer</a></b>　·　<a href="docs/films/trailer.mp4">MP4</a>　·　<a href="docs/art/giants.webp">Still frame</a></p>

<p align="center"><a href="https://themightyikari.github.io/moonveil/#perf">CPU + GPU lab</a>　·　<a href="https://themightyikari.github.io/moonveil/#dock">Interactive dock</a>　·　<a href="#read-the-water">The simulation</a>　·　<a href="#seven-ways-down">Reef atlas</a>　·　<a href="#meet-the-cast">Bestiary</a>　·　<a href="#motion-notebook">Art breakdowns</a>　·　<a href="#screening-room">Cinema</a>　·　<a href="#inside-the-renderer">Engineering</a></p>

## Read the water

| What you see | What drives it | What to try |
|---|---|---|
| Captain Cache, the resident orca | Moonveil’s own RAM, isolated by process ID | **Full → Tank** shows the exact MB reading and CPU share. |
| A fish grows | Memory use, species and scale controls | Hover over the fish to identify its program. |
| A tail beats harder | CPU activity and the species’ stroke rhythm | Watch a developer tool during a build. |
| A flag rises in a bubble | Network connections and a local IP range lookup | Compare the bubbles with the fish’s connection list. |
| A giant takes the channel | A qualifying process crosses the memory threshold | Try **Fish → Whale class → Auto**. |
| A squid drifts into view | Ambient visitor rotation | Pick a visitor in **Ocean +**. |

Click a fish to offer a flake. The jaw opens on approach and the fish turns back toward the current. Click empty water to scatter a handful.

<img src="docs/art/current.svg" width="100%" alt="">

## Look closer

[![A moving divider reveals the original aquarium and Moonveil side by side](docs/art/motion/crossing.webp)](https://themightyikari.github.io/moonveil/#lab/original)

**[Drag the divider in the render lab](https://themightyikari.github.io/moonveil/#lab/original)** · [Two passes](https://themightyikari.github.io/moonveil/#lab/two-pass) · [Vivid pre](https://themightyikari.github.io/moonveil/#lab/vivid) · [Ray tracing](https://themightyikari.github.io/moonveil/#lab/rays) · [Render scale](https://themightyikari.github.io/moonveil/#lab/scale)

**40 seconds. Two renderers. The same 24 fictional programs.** We fed both builds an identical sequence of memory, CPU and connection readings. On the left is [Ahmet’s original](https://github.com/ahmtsahin/pc-aquarium/tree/d2e0908d538d6994d29203015434783214c0d679). The right dives from Moonveil to Ember, Pacific and Abyss at ten-second intervals. One video clock keeps all 960 frame pairs together. [Workload CSV](docs/workload.csv) · [Render method and verification](tools/showcase/README.md)

| Time | Follow the editor | Watch Discord |
|---|---|---|
| 0:00 · Moonveil | A 40 MB bonito settles in | A 65 MB clownfish |
| 0:12 · Ember | At 2,100 MB, Megabyte takes over | Still a clownfish |
| 0:21 · Pacific | Holding the guest slot | At 2,200 MB, a humpback |
| 0:28 · Pacific | The editor drops to 1,480 MB and sheds its teeth | Discord takes the vacated megalodon slot |
| 0:32 · Abyss | The bonito keeps shrinking | Back to clownfish size as memory drains away |

**Pick Aquarium, Editor or Discord in the lab** to follow a swimmer. At home, Captain Cache follows the memory of the running aquarium, even if you rename the executable. In this replay he carries the fictional Aquarium readings.

Eligible apps evolve at **2,000 MB** and revert below **1,600 MB**. The gap keeps a busy app from flipping back and forth. The fish keeps its position and identity as its body eases toward the new length. Even a program that started in a sardine school can grow up. Browsers are born whales. Security software keeps its fins.

The **DLSS 5 · Two passes** study uses a frozen demo scene from our experimental build. Compare two post-upscale passes with one pass or the effect switched off. Studio’s Windows installer offers optional DLSS Super Resolution. The experimental provider stays separate.

## The frame under the frame

[![Moonveil’s recorded CPU and GPU timings, base and output cadence, and rolling lows](docs/art/dock/trace.webp)](https://themightyikari.github.io/moonveil/#perf)

**[Scrub the timing capture](https://themightyikari.github.io/moonveil/#perf)** · [Inspect every recorded reading](docs/timings.csv) · [See the older seven-reef study](#inside-the-renderer)

Try **Jump to GPU peak**. At base frame 519 the GPU took **12.43 ms** while the CPU reading was **1.18 ms**. Set the lab to a 60 FPS base and a 70% GPU budget. That frame crosses the 11.67 ms line. Swap to a 30 FPS base and the same reading fits inside 23.33 ms. This is what the budget controls in the wallpaper.

| Where to look | What the instrument tells you |
|---|---|
| **Tank → CPU and Memory** | Machine-wide demand. Look below the bars for Moonveil’s own CPU percentage and RAM. Hover a fish for its program’s share. |
| **Perf → CPU** | The cyan history tracks Moonveil’s CPU work per frame in milliseconds. Your compiler can be very busy while this line stays flat. |
| **Perf → GPU** | The amber history measures Moonveil’s graphics queue. Watch it change as you increase ray samples. CPU and GPU work can overlap. |
| **GPU → Pacing** | Real scene cadence, requested and applied interpolation, base 1% and 0.1% lows. |
| **Perf → Lows** | Output cadence including generated images. At least 100 samples are needed for 1% and 1,000 for 0.1%. |

The last dock sample in this **1.0.6** recording read **30.00 base → 60.00 output**, **57.79 FPS** at 1% and **53.83 FPS** at 0.1%. This was one RTX 3080 running the DX12 wallpaper with a demo population, 960 × 540 → 1920 × 1080 raster scaling, DXR ×2 and Dynamic FG. It’s separate from the fictional comparison film. Your reef, resolution and other programs affect the result.

### Tune the tank in three passes

1. **Start in Full → GPU → Pacing.** Turn on Dynamic FG in the DX12 wallpaper. Check the applied rate and give the lows time to fill. A 30 FPS base can feed 60 FPS output with one intermediate image between fresh scenes.
2. **Open Perf.** Full detail starts at 100%. Balanced enables both adaptive switches and sets a 70% GPU target. Eco starts at 45% and limits the base to 20. Increase or decrease the budget in five-point steps. This percentage describes the time available for one base frame.
3. **Try Auto calibrate.** It collects 60 valid GPU measurements. Under sustained pressure the controller can reduce ray samples, trim resolution, then lower the base cap. With room to spare it recovers in reverse order. The effective settings and your saved preset remain separate.

## Take the dock for a spin

[![All twelve pages of the Moonveil floating dock in demo mode](docs/art/motion/screens.webp)](https://themightyikari.github.io/moonveil/#dock)

**[Explore all 12 views with the interactive manual](https://themightyikari.github.io/moonveil/#dock)** · [Desktop controls and shortcuts](MOONVEIL.md)

| Open a real panel | First experiment |
|---|---|
| [Tank](docs/art/dock/00.webp) | Check the orca row, compare fish with processes and hover a flag. |
| [Fish](docs/art/dock/01.webp) | Change scale, density, speed, jelly size, flags, alerts and the visiting giant. |
| [Light](docs/art/dock/02.webp) | Start at dusk, turn on Garden and Glow, then tune exposure, bloom, shafts, haze, sharpness and rhythm. |
| [GPU · Display](docs/art/dock/03.webp) | Compare 720p into 1440p against matching the window. |
| [GPU · DLSS SR](docs/art/dock/04.webp) | Check runtime availability and the active reconstruction path. |
| [GPU · Pacing](docs/art/dock/05.webp) | Watch the base lows while you change the frame cap. |
| [GPU · Rays](docs/art/dock/06.webp) | Compare shadows, occlusion, reflections, roughness and samples per effect. |
| [Perf](docs/art/dock/07.webp) | Calibrate under the heaviest light you plan to use. |
| [Ocean +](docs/art/dock/08.webp) | Put a wreck on the horizon and invite a giant squid. |
| [Creatures](docs/art/dock/09.webp) | Open a portrait to change size, palette or visibility. |
| [Camera](docs/art/dock/10.webp) | Set an arc, frame the shot with thirds and save a clean PNG. |
| [Scenes](docs/art/dock/11.webp) | Try an animated habitat preview and save a favorite with sound. |

## Light the reef

[![Jellyfish and lanternfish passing through glowing coral in Moonveil](docs/art/motion/answer.webp)](https://themightyikari.github.io/moonveil/#lab/glow/moonveil)

Press <kbd>B</kbd> or click **Glow**. A thin violet line draws itself around the folds of the garden. Jellyfish catch the light overhead. Seven lanternfish are on the payroll, and one of them is about to invoice the moon.

**[Turn the lights on in a moving split view →](https://themightyikari.github.io/moonveil/#lab/glow/moonveil)**　The two sides share the same instant. Stop a fish halfway across the divider, turn Glow on and off, then switch to [Twin Pulse in Abyss](https://themightyikari.github.io/moonveil/#lab/glow/abyss) or [Cinder Rise in Ember](https://themightyikari.github.io/moonveil/#lab/glow/ember). In the wallpaper, use **Light → Reef glow** to dial in the intensity. Select **Reef** for the local pattern, **Steady** for a constant glow, **Pulse** for breathing colonies or **Wave** for bands of traveling light.

## Seven ways down

Select **Full** on the dock, then choose a habitat by name. **Scenes** shows live previews. Each five-second loop opens a moving glow comparison. All seven were filmed at 22:00.

| Habitat | Notes from the reef |
|---|---|
| <a href="https://themightyikari.github.io/moonveil/#lab/glow/moonveil"><img src="docs/art/motion/moonveil.webp" width="400" alt="Moonveil at 22:00"></a> | **Moonveil · Opal Veil**<br>Torch polyps and folded rosettes. Follow the cyan seams past the amphora. Opal light catches the lips of violet folds, then drifts across the silt. Two worn arches leave a dark lane for the passing giants. |
| <a href="https://themightyikari.github.io/moonveil/#lab/glow/lagoon"><img src="docs/art/motion/lagoon.webp" width="400" alt="Lagoon at 22:00"></a> | **Lagoon · Pearl Tide**<br>Antlers and rose cups. A limestone arch catches the light above a field of little shell fragments. The sand is shallow enough to carry a long ripple, with warm highlights on its crest. |
| <a href="https://themightyikari.github.io/moonveil/#lab/glow/ember"><img src="docs/art/motion/ember.webp" width="400" alt="Ember at 22:00"></a> | **Ember · Cinder Rise**<br>Lace fans and chimneys. Look through the slit between the volcanic walls. Hot seams cut through a bed of cinders. The fans repeat the branching of the seams on a much larger scale. |
| <a href="https://themightyikari.github.io/moonveil/#lab/glow/abyss"><img src="docs/art/motion/abyss.webp" width="400" alt="Abyss at 22:00"></a> | **Abyss · Twin Pulse**<br>Vents and sea pens. The channel drops between cobalt deposits. Light comes in pairs along the pens. Let your eyes settle on the darkest part of the shot and watch the small blue signals cross it. |
| <a href="https://themightyikari.github.io/moonveil/#lab/glow/pacific"><img src="docs/art/motion/pacific.webp" width="400" alt="Pacific at 22:00"></a> | **Pacific · Sun Lace**<br>Tiered tables and staghorns. The tables form pink terraces above crushed coral. The opening below the shark gives a long view of the sand banks and made a ray-tracing defect easy to spot. |
| <a href="https://themightyikari.github.io/moonveil/#lab/glow/kelp"><img src="docs/art/motion/kelp.webp" width="400" alt="Kelp at 22:00"></a> | **Kelp · Fireflies**<br>Feather plumes and chalices. Fronds divide the water into narrow windows. Look down for arcs of mossy shingle and flecks of ochre leaf litter. The smallest dots of light travel between the plants. |
| <a href="https://themightyikari.github.io/moonveil/#lab/glow/ruins"><img src="docs/art/motion/ruins.webp" width="400" alt="Ruins at 22:00"></a> | **Ruins · Gilded Echo**<br>Chalices, fans and low domes. A broken line of paving leads past the jar toward submerged steps. Green patina interrupts the stone. Low domes leave the architecture readable from across the tank. |

The newest floor pass uses a different mesh for each habitat. Raster depth, motion vectors and DXR use the same bed. That change removes the broken rows of shadows once visible under the distant shark in Pacific. [Drag the comparison slider](https://themightyikari.github.io/moonveil/#lab/floors/pacific) or read the [rendering notes](ENGINEERING.md).

## Meet the cast

**The unread tide**　·　[Search the cast](https://themightyikari.github.io/moonveil/#guide) · [Field notes and art breakdowns](BESTIARY.md) · [Compare the sharks](https://themightyikari.github.io/moonveil/#sharks)

At 21:30 a red dot appears on the bell of a sunken ship. Nobody remembers installing a bell. All seven reefs light up anyway. Here are the 21 witnesses, in the order Inspector Finn wishes he’d interviewed them.

The stories are fiction. The species notes in the field guide explain the actual process mappings and the independent visitors.

### 01　The first ping

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-1"><img src="docs/art/motion/cast-0.webp" width="304" alt="Sardine in motion"></a><br><b>Sardine</b> · <a href="docs/art/motion/cast-0.mp4">▶ Film</a></td><td><b>Pip &amp; the Other Pips</b>　<i>Background services</i><br><br>One Pip remembers the printer. Another knows what time it is in Prague. The remaining forty-six insist that if even one of them goes home, the whole reef will stop working. Nobody has risked a head count.<br><br><i>Pip No. 17 found the first red light inside a clam. He filed a ticket. Pip No. 18 marked it a duplicate.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-2"><img src="docs/art/motion/cast-1.webp" width="304" alt="Gilthead bream in motion"></a><br><b>Gilthead bream</b> · <a href="docs/art/motion/cast-1.mp4">▶ Film</a></td><td><b>Bea Ledger</b>　<i>Office apps</i><br><br>Bea has put every grain of Lagoon sand into a spreadsheet. The beach is now a pivot table. She takes her lunch break at the bottom, trying to figure out which shell made the totals go pink.<br><br><i>Her books show one extra notification entering the harbor every night at 21:30. There is no corresponding column for replies.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-3"><img src="docs/art/motion/cast-2.webp" width="304" alt="Clownfish in motion"></a><br><b>Clownfish</b> · <a href="docs/art/motion/cast-2.mp4">▶ Film</a></td><td><b>Dot</b>　<i>Chat apps</i><br><br>Dot lives in the only anemone with a doorbell. She swims out, says “hey”, then retreats for eleven minutes while the entire reef watches three little bubbles appear and disappear.<br><br><i>Dot admits she rang the bell on the night of the first glow. She was trying to send Bea a picture of a shrimp.</i></td></tr>
</table>

### 02　A song under the floor

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-4"><img src="docs/art/motion/cast-3.webp" width="304" alt="Blue tang in motion"></a><br><b>Blue tang</b> · <a href="docs/art/motion/cast-3.mp4">▶ Film</a></td><td><b>Rewind</b>　<i>Music and video</i><br><br>Rewind runs the record shop in the blue district. He has played the first eight seconds of the same song all week because someone keeps adjusting the volume to hear it better.<br><br><i>He isolated a noise underneath Dot’s voice message. Seven notes. The last one was coming from under the shop.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-5"><img src="docs/art/motion/cast-4.webp" width="304" alt="Yellow tang in motion"></a><br><b>Yellow tang</b> · <a href="docs/art/motion/cast-4.mp4">▶ Film</a></td><td><b>Sunny Side B</b>　<i>Music and video</i><br><br>Sunny can identify any song from a single cymbal hit. She also knows who put a four-hour recording of rain in the party queue. She has chosen to let them live.<br><br><i>Sunny played the seven notes backward. Every little cup of pearl coral in Lagoon lit up at once.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-6"><img src="docs/art/motion/cast-5.webp" width="304" alt="Moorish idol in motion"></a><br><b>Moorish idol</b> · <a href="docs/art/motion/cast-5.mp4">▶ Film</a></td><td><b>The Maestro</b>　<i>Music and video</i><br><br>The Maestro projects films onto a limestone arch. That white ribbon is his own personal buffering indicator. He holds it perfectly still during the exciting parts.<br><br><i>On the night the screen went dark, his audience kept applauding. They had seen a giant shadow conduct the coral.</i></td></tr>
</table>

### 03　Someone laid a wire

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-7"><img src="docs/art/motion/cast-6.webp" width="304" alt="Bonito in motion"></a><br><b>Bonito</b> · <a href="docs/art/motion/cast-6.mp4">▶ Film</a></td><td><b>Dash</b>　<i>Developer tools</i><br><br>Dash has been compiling a bridge from Kelp to Ember for six tides. When the build finally turns green he sprints its entire length, discovers he left his lunch on the other side and immediately starts another build.<br><br><i>His bridge carried a spark all the way to Ember. The lava chimneys have been humming in seven-part harmony ever since.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-8"><img src="docs/art/motion/cast-7.webp" width="304" alt="Grouper in motion"></a><br><b>Grouper</b> · <a href="docs/art/motion/cast-7.mp4">▶ Film</a></td><td><b>Gus Root</b>　<i>Core system programs</i><br><br>Gus has held up the same rock since the first boot. Curious little fish sometimes ask what would happen if he moved. Gus lifts one eyebrow. The taskbar disappears.<br><br><i>Under Gus’s rock is a copper wire. He swears it was there when he took the job.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-9"><img src="docs/art/motion/cast-8.webp" width="304" alt="Blacktip reef shark in motion"></a><br><b>Blacktip reef shark</b> · <a href="docs/art/motion/cast-8.mp4">▶ Film</a></td><td><b>Inspector Finn</b>　<i>Security software</i><br><br>Finn patrols the reef in a very serious little circle. Yesterday he quarantined a shrimp for having too many legs. He released it this morning after discovering the rest of the shrimp.<br><br><i>The wire is clean. The jar beside it is suspicious. The jar has appealed.</i></td></tr>
</table>

### 04　The shadow in the arch

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-10"><img src="docs/art/motion/cast-9.webp" width="304" alt="Humpback whale in motion"></a><br><b>Humpback whale</b> · <a href="docs/art/motion/cast-9.mp4">▶ Film</a></td><td><b>Tabitha</b>　<i>Browsers and big apps</i><br><br>Tabitha carries an entire library in her mouth and remembers exactly which page you were reading in 2019. Somewhere inside her, a tiny advertisement is playing music. Even Inspector Finn cannot find it.<br><br><i>Her oldest tab contains the deck plan of a ship that went down in Ruins. There is a bell marked READ on the stern.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-11"><img src="docs/art/motion/cast-10.webp" width="304" alt="Manta ray in motion"></a><br><b>Manta ray</b> · <a href="docs/art/motion/cast-10.mp4">▶ Film</a></td><td><b>Vera Canvas</b>　<i>Graphics programs</i><br><br>Vera paints the sunset in layers. There are 412 of them, all called “final”, and she can tell them apart by smell. Please stop asking her to flatten the ocean.<br><br><i>She traced the copper wire on a transparent layer. From above, the seven reefs form the outline of an envelope.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-12"><img src="docs/art/motion/cast-11.webp" width="304" alt="Orca in motion"></a><br><b>Orca</b> · <a href="docs/art/motion/cast-11.mp4">▶ Film</a></td><td><b>Captain Cache</b>　<i>Resident accountant</i><br><br>Captain Cache audits every byte in Moonveil. He spent three days tracking down a suspiciously large allocation before realizing it was him. His expense report lists one pier, two icebergs and a little something for the kelp.<br><br><i>He only takes the east passage. Under the west arch he once heard something enormous whisper “restore previous session?”</i></td></tr>
</table>

### 05　Special delivery

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-13"><img src="docs/art/motion/cast-12.webp" width="304" alt="Megalodon in motion"></a><br><b>Megalodon</b> · <a href="docs/art/motion/cast-12.mp4">▶ Film</a></td><td><b>Megabyte</b>　<i>Visiting memory inspector</i><br><br>Meg has been extinct for several million years and is still waiting for a progress bar to reach 100%. Captain Cache hired her to investigate memory leaks. So far she’s bitten through two cables and a very nervous spreadsheet.<br><br><i>Meg remembers the ship before it sank. She carried its last message under her tongue until the paper dissolved. She still knows the words.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-14"><img src="docs/art/motion/cast-13.webp" width="304" alt="Sea turtle in motion"></a><br><b>Sea turtle</b> · <a href="docs/art/motion/cast-13.mp4">▶ Film</a></td><td><b>Postmaster Moss</b>　<i>Visiting courier</i><br><br>Moss delivers the post on a strict schedule of eventually. There is a tiny forwarding address on his shell for a lighthouse that closed three centuries ago.<br><br><i>Moss found the envelope Vera drew in a bag of undelivered birthday cards. It was addressed to Everyone Who Is Still Awake.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-15"><img src="docs/art/motion/cast-14.webp" width="304" alt="Giant squid in motion"></a><br><b>Giant squid</b> · <a href="docs/art/motion/cast-14.mp4">▶ Film</a></td><td><b>Inky</b>　<i>Visiting switchboard operator</i><br><br>Inky has eight arms for local calls and two very long ones for long distance. He put the moon on hold in April. On clear nights you can hear it listening to the little jazz tune.<br><br><i>Inky admits the copper wire ends at his switchboard. He patched the bell through to all seven lines so nobody would miss the call.</i></td></tr>
</table>

### 06　The eighth socket

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-16"><img src="docs/art/motion/cast-15.webp" width="304" alt="Octopus in motion"></a><br><b>Octopus</b> · <a href="docs/art/motion/cast-15.mp4">▶ Film</a></td><td><b>Kit</b>　<i>Visiting stagehand</i><br><br>Kit changes color to match the floor, then charges the theater for a full set change. Six of her arms belong to the stagehands’ union. Two are management. Rehearsals take ages.<br><br><i>Kit lifted the painted floor at the theater and found an eighth socket. Someone had written DESKTOP over it in chalk.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-17"><img src="docs/art/motion/cast-16.webp" width="304" alt="Hammerhead in motion"></a><br><b>Hammerhead</b> · <a href="docs/art/motion/cast-16.mp4">▶ Film</a></td><td><b>Surveyor T</b>　<i>Visiting navigator</i><br><br>T can see both ends of a meeting at once and knows, with unusual precision, that it could have been an email. He uses the wide end of his head to check whether shelves are level.<br><br><i>He measured the delay between the seven lights. The signal was coming from somewhere just beyond the glass.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-18"><img src="docs/art/motion/cast-17.webp" width="304" alt="Whale shark in motion"></a><br><b>Whale shark</b> · <a href="docs/art/motion/cast-17.mp4">▶ Film</a></td><td><b>Constellation</b>　<i>Visiting archivist</i><br><br>Constellation swallows a mouthful of sea, keeps the plankton and files the rest under Water. Her spots are a star chart. She lets lost sardines borrow the southern hemisphere.<br><br><i>The dots on her back match the lights in Abyss. Follow them from tail to nose and they spell a single letter. B.</i></td></tr>
</table>

### 07　The reef answers

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-19"><img src="docs/art/motion/cast-18.webp" width="304" alt="Plesiosaur in motion"></a><br><b>Plesiosaur</b> · <a href="docs/art/motion/cast-18.mp4">▶ Film</a></td><td><b>Auntie Ness</b>　<i>Prehistoric visitor</i><br><br>Ness remembers when saving meant carving a file into limestone. She still has the first version. It is the size of a house and opens faster than the revision.<br><br><i>She carved two words into the bell before the wreck sank. Megabyte finally read them aloud at the midnight hearing. “You there?”</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-20"><img src="docs/art/motion/cast-19.webp" width="304" alt="Lanternfish in motion"></a><br><b>Lanternfish</b> · <a href="docs/art/motion/cast-19.mp4">▶ Film</a></td><td><b>Lux</b>　<i>Night watch</i><br><br>Lux and six cousins are the whole municipal lighting department. They invoice the moon by the blink. On foggy nights they stand in a row and pretend to be a very small runway.<br><br><i>At 21:30 Lux blinks once for each reef. If the gardens light up in reply, she knows someone on the other side of the glass is awake.</i></td></tr>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-21"><img src="docs/art/motion/cast-20.webp" width="304" alt="Cleaner wrasse in motion"></a><br><b>Cleaner wrasse</b> · <a href="docs/art/motion/cast-20.mp4">▶ Film</a></td><td><b>Dr. Floss</b>　<i>Reef cleaning station</i><br><br>Dr. Floss has cleaned an orca’s teeth, a grouper’s gums and one very embarrassed rock. Clients who dart away halfway through an appointment get a reminder in six months.<br><br><i>Floss finally scraped the red dot off the bell. Underneath was a second dot. She left it there. By now the whole reef likes saying goodnight.</i></td></tr>
</table>

**[Send the reef a goodnight signal →](https://themightyikari.github.io/moonveil/#lab/reply)**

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

[![Dr. Floss, the cleaner wrasse](docs/art/motion/cast-20.webp)](https://themightyikari.github.io/moonveil/#fish-21)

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

For free swimming, [install Moonveil Cove 1.1.1](#install-the-3d-aquarium). The instructions below cover the earlier fixed-camera edition.

**[Download Studio 1.0.6 for Windows x64 ↓](https://github.com/themightyikari/moonveil/releases/download/v1.0.6/Moonveil-Setup-x64.exe)**　·　[Studio release notes, source and SHA-256](https://github.com/themightyikari/moonveil/releases/tag/v1.0.6)

Run the 7.2 MB installer and choose **Launch Moonveil**. Your aquarium starts behind the desktop icons. Open the shortcut again to bring back the dock. The installer is unsigned, so Windows may show an unknown publisher warning. No compiler, account or network connection is needed after downloading the base installer.

| Choose | What you get |
|---|---|
| **Moonveil Native** | All seven reefs, live process fish, sound and photo tools. Start here for the simplest setup. |
| **Moonveil DX12** | Ray tracing on DXR 1.1 hardware and Moonveil’s wallpaper interpolation. Both work offline. |
| **Moonveil DLSS Setup** | Optional Super Resolution on supported GPUs. Review the terms, then download directly from NVIDIA’s GitHub release. |

To change graphics modes, **quit from the tray first**, then launch the other shortcut from Start. [DLSS walkthrough and removal](START.md#optional-dlss-super-resolution)

<details>
<summary><b>Build Studio from source</b></summary>


**[Download Studio’s source ZIP](https://github.com/themightyikari/moonveil/releases/download/v1.0.6/Moonveil-1.0.6-source.zip)** · [Windows setup and controls](START.md) · [Troubleshooting](START.md#troubleshooting)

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

About 49 seconds per sample after warm-up. 720p input, 1440p reconstruction target, 1080p Windows wallpaper surface. These are submission intervals from one system. [Test method and limits](ENGINEERING.md) · [Explore the charts](https://themightyikari.github.io/moonveil/#engineering)

## From the first tank to Moonveil

[![A frame from the original PC Aquarium by Ahmet Şahin](media/day.jpg)](https://github.com/ahmtsahin/pc-aquarium)
*The original PC Aquarium by Ahmet Şahin*

[![New seafloor, coral gardens and jellyfish in Moonveil at night](docs/art/motion/moonveil.webp)](https://themightyikari.github.io/moonveil/#lab/original)
*Moonveil • Opal Veil at 22:00*

[Project history](HISTORY.md) · [Contribute](CONTRIBUTING.md) · [Report a bug](https://github.com/themightyikari/moonveil/issues/new/choose) · [Original project](https://github.com/ahmtsahin/pc-aquarium)

The upstream MIT notice remains in [LICENSE](LICENSE). The adapted Streamline bindings carry [GPL-3.0-or-later](LICENSE-streamline.txt). See [CREDITS.md](CREDITS.md) for code, data, artwork and runtime provenance.
