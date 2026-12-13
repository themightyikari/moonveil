# Contributing to Moonveil

Start with the [Windows build](START.md) and a demo tank. Describe the user-visible change, where to look, and one way a reviewer can reproduce it. Keep submissions focused. Prefer original artwork with a clear license and source files.

## Artists

- **Species.** Begin in [mesh generation](src/fish/meshgen.rs), [texture generation](src/fish/texgen.rs) or [ocean visitors](src/gfx/visitors.rs). Photograph both sides, a turn, an idle pose and a feeding pose when applicable. Keep checking the silhouette at small desktop sizes.
- **Reefs.** Review [garden geometry](src/scene/env/garden.rs), [floors](src/scene/env/floors.rs) and [materials](src/gfx/shaders/env.wgsl). Include close and distant views at morning, noon, sunset and night. Check garden visibility, glow overrides and shadows.
- **Evidence.** Use sample programs, a fixed seed and a fixed time. Include the original resolution and any reconstruction settings. Avoid live app names, desktop icons and identifying information.

## Engineers

Run `cargo test --release --locked --bin pc-aquarium`. For the longer local checks use `cargo test --release --locked --bin pc-aquarium -- --include-ignored --test-threads=1`. Keep unrelated formatting out of the change. Update pose history along with visible animation. Test pause, resize, switching habitats and returning from a covered desktop when changing the renderer. Report base rate, presented rate, lows and actual display dimensions.

## Website

Open [docs/index.html](docs/index.html) locally. There is no build dependency for viewing the site. Test desktop and phone widths, keyboard focus, reduced motion, modal close, all media and the comparison slider. Compress originals for delivery. Do not commit personal captures, generated logs, backup folders, runtime models, license-restricted libraries, credential files or executables.

Use the [issue forms](https://github.com/themightyikari/moonveil/issues/new/choose) for problems and proposals. Include provenance for any new asset and preserve applicable notices.
