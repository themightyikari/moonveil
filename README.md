<p align="center"><a href="https://themightyikari.github.io/moonveil/"><img src="docs/art/motion/banner.webp" width="100%" alt="Moonveil · PC Aquarium Studio. An orca passes above a violet reef."></a></p>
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

## Look closer

[![A moving divider reveals the original aquarium and Moonveil side by side](docs/art/motion/crossing.webp)](https://themightyikari.github.io/moonveil/#lab/original)

**[Drag the divider in the render lab](https://themightyikari.github.io/moonveil/#lab/original)** · [Two passes](https://themightyikari.github.io/moonveil/#lab/two-pass) · [Vivid pre](https://themightyikari.github.io/moonveil/#lab/vivid) · [Ray tracing](https://themightyikari.github.io/moonveil/#lab/rays) · [Render scale](https://themightyikari.github.io/moonveil/#lab/scale)

At 21:30, Ahmet’s aquarium goes deep blue. At the same hour in Moonveil, a pink jellyfish hangs over a bank of violet lights. Slide from one edition to the other, zoom into the polyps or let the divider sweep across the frame.

The **DLSS 5 · Two passes** study uses a frozen demo scene from our experimental build. Compare two post-upscale passes with one pass or the effect switched off. The public Windows download offers optional DLSS Super Resolution. The experimental provider stays separate.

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
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-12"><img src="docs/art/motion/cast-11.webp" width="304" alt="Orca in motion"></a><br><b>Orca</b> · <a href="docs/art/motion/cast-11.mp4">▶ Film</a></td><td><b>Captain Cache</b>　<i>Heavyweight shift A</i><br><br>The captain arrives when a single app has packed enough memory for an expedition. He promises to put everything back where he found it. This is awkward because he packed the pier.<br><br><i>He only takes the east passage. Under the west arch he once heard something enormous whisper “restore previous session?”</i></td></tr>
</table>

### 05　Special delivery

<table>
<tr><td width="35%"><a href="https://themightyikari.github.io/moonveil/#fish-13"><img src="docs/art/motion/cast-12.webp" width="304" alt="Megalodon in motion"></a><br><b>Megalodon</b> · <a href="docs/art/motion/cast-12.mp4">▶ Film</a></td><td><b>Megabyte</b>　<i>Heavyweight shift B</i><br><br>Meg has been extinct for several million years and is still waiting for a progress bar to reach 100%. She shares the channel with Captain Cache on alternate shifts. Management only budgeted for one enormous chair.<br><br><i>Meg remembers the ship before it sank. She carried its last message under her tongue until the paper dissolved. She still knows the words.</i></td></tr>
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

About 49 seconds per sample after warm-up. 720p input, 1440p reconstruction target, 1080p Windows wallpaper surface. These are submission intervals from one system. [Test method and limits](ENGINEERING.md) · [Explore the charts](https://themightyikari.github.io/moonveil/#engineering)

## From the first tank to Moonveil

[![A frame from the original PC Aquarium by Ahmet Sahin](media/day.jpg)](https://github.com/ahmtsahin/pc-aquarium)
*The original PC Aquarium by Ahmet Sahin*

[![New seafloor, coral gardens and jellyfish in Moonveil at night](docs/art/motion/moonveil.webp)](https://themightyikari.github.io/moonveil/#lab/original)
*Moonveil • Opal Veil at 22:00*

[Project history](HISTORY.md) · [Contribute](CONTRIBUTING.md) · [Report a bug](https://github.com/themightyikari/moonveil/issues/new/choose) · [Original project](https://github.com/ahmtsahin/pc-aquarium)

The upstream MIT notice remains in [LICENSE](LICENSE). The adapted Streamline bindings carry [GPL-3.0-or-later](LICENSE-streamline.txt). See [CREDITS.md](CREDITS.md) for code, data, artwork and runtime provenance.
