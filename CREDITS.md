# Credits and provenance

**Ahmet Sahin ([ahmtsahin](https://github.com/ahmtsahin))** created [PC Aquarium](https://github.com/ahmtsahin/pc-aquarium). The original aquarium supplied the process-as-fish idea, Windows wallpaper integration, system sampling, procedural rendering and the foundation for this work. Moonveil branched from [d2e0908](https://github.com/ahmtsahin/pc-aquarium/commit/d2e0908). Thank you, Ahmet.

**[themightyikari](https://github.com/themightyikari)** directs this independent Windows fork. The studio work includes lighting and terrain for seven habitats, new models and movement, the dock, camera and scene memories, pause controls, wallpaper interpolation, optional RTX experiments and this interactive field guide.

## Artwork and recordings

The original project’s material in [media](media) includes the daylight frame in the README. The new [atlas](docs/art) uses images from Moonveil’s own renderer. The field guide uses [the same portrait sheet](assets/portraits.png) as the app. The original demo films cover multiple revisions. Night Watch was recorded in 1.0.4 with the synthetic population. The public trailer combines shots from the development films. The new vector emblem, divider, badges and website typography were composed for this showcase. The clips have no audio tracks.

In-game guide references include the [Monterey Bay Aquarium](https://www.montereybayaquarium.org/animals/animals-a-to-z), [NOAA Fisheries](https://www.fisheries.noaa.gov/species-directory), [Waikīkī Aquarium](https://www.waikikiaquarium.org/), [Oceana](https://oceana.org/marine-life/) and [Natural History Museum](https://www.nhm.ac.uk/). The profiles describe artistic models and their simulated roles. Extinct animal colors, motion and body proportions are interpretations.

## Windows distribution

The combined Moonveil executable and optional setup helper are distributed under [GPL-3.0-or-later](LICENSE-streamline.txt). The [release](https://github.com/themightyikari/moonveil/releases/tag/v1.0.5) includes corresponding source. The installer uses [Inno Setup](https://jrsoftware.org/). The helper includes license text from [NVIDIA Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) for review. NVIDIA runtime binaries are downloaded separately under NVIDIA’s own terms.

## Source and components

- Original aquarium code retains **Copyright (c) 2026 The PC Aquarium authors** and its [MIT notice](LICENSE).
- [Streamline bindings](src/streamline.rs) were adapted from the GTezA vodka-v055-mods larp-gpu work. The changes include local paths, resource tagging, evaluation and diagnostics. The file carries **GPL-3.0-or-later**. See [the full license](LICENSE-streamline.txt). The complete fork includes GPL-covered code. The upstream MIT notice covers the original work.
- [Third-party notices](THIRD-PARTY.md) and [country data](assets/README.md) retain their own terms. **IP to Country Lite** by [DB-IP](https://db-ip.com), December 2026, is converted into the local lookup table under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- The source distribution omits proprietary graphics runtimes, driver components, neural models and compatibility DLLs. Product names identify technologies and controls. The fork is independent of the original author and graphics vendors.
