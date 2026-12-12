//! Native aquarium controls. Values are integral percentages unless labeled.
use crate::gfx::ui::{rgba, Painter};
use crate::sys::tray::TrayCmd;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tune(pub [u32; 30]);
pub const FISH: usize = 0;
pub const DENSITY: usize = 1;
pub const SPEED: usize = 2;
pub const JELLY: usize = 3;
pub const FLAGS: usize = 4;
pub const LIGHT: usize = 5;
pub const BLOOM: usize = 6;
pub const RAYS: usize = 7;
pub const SHARP: usize = 8;
pub const SCALE: usize = 9;
pub const CAP: usize = 10;
pub const FG: usize = 11;
pub const NR: usize = 12;
pub const STRUCTURE: usize = 13;
pub const TONE: usize = 14;
pub const HAZE: usize = 15;
pub const GLOW: usize = 16;
pub const ALERTS: usize = 17;
pub const PASSES: usize = 18;
pub const ENABLE: usize = 19;
pub const STAGE: usize = 20;
pub const OUTPUT: usize = 21;
pub const RENDER: usize = 22;
pub const DYNAMIC: usize = 23;
const HEIGHTS: [u32; 9] = [0, 360, 480, 540, 720, 900, 1080, 1440, 2160];
pub const RT_ON: usize = 24;
pub const RT_SHADOW: usize = 25;
pub const RT_AO: usize = 26;
pub const RT_REFLECT: usize = 27;
pub const RT_ROUGH: usize = 28;
pub const RT_SAMPLES: usize = 29;
pub const FIELDS: [(&str, u32, u32, u32); 30] = [
    ("Fish scale", 20, 125, 1),
    ("Visible fish", 10, 100, 5),
    ("Swim speed", 30, 140, 5),
    ("Jelly size", 30, 130, 5),
    ("Flag size", 0, 120, 5),
    ("Exposure", 55, 155, 1),
    ("Bloom", 0, 250, 5),
    ("Sun shafts", 0, 200, 5),
    ("Sharpness", 0, 100, 2),
    ("Render scale", 50, 100, 5),
    ("Base FPS cap", 20, 120, 5),
    ("NVIDIA Frame Gen", 1, 4, 1),
    ("Strength", 5, 100, 5),
    ("Structure", 0, 100, 5),
    ("Tone", 0, 100, 5),
    ("Water haze", 30, 220, 5),
    ("Reef glow", 0, 180, 5),
    ("Activity alerts", 0, 5, 1),
    ("Passes", 1, 4, 1),
    ("DLSS 5", 0, 1, 1),
    ("Stage", 1, 2, 1),
    ("Upscale to", 0, 8, 1),
    ("Render at", 0, 8, 1),
    ("Dynamic FG", 0, 1, 1),
    ("Ray tracing", 0, 1, 1),
    ("Soft shadows", 0, 100, 5),
    ("Ambient occlusion", 0, 100, 5),
    ("Reflections", 0, 100, 5),
    ("Surface roughness", 0, 100, 5),
    ("Samples per effect", 1, 4, 1),
];
impl Default for Tune {
    fn default() -> Self {
        Self([
            54, 80, 75, 80, 55, 104, 115, 110, 24, 100, 30, 2, 35, 60, 35, 115, 90, 0, 1, 1, 1, 0, 0, 0, 1, 45, 45, 60, 35, 2,
        ])
    }
}
impl Tune {
    pub fn indices(tab: usize) -> &'static [usize] {
        match tab {
            4 => &[RT_ON, RT_SHADOW, RT_AO, RT_REFLECT, RT_ROUGH, RT_SAMPLES],
            1 => &[FISH, DENSITY, SPEED, JELLY, FLAGS, ALERTS],
            2 => &[LIGHT, BLOOM, RAYS, SHARP, HAZE, GLOW],
            _ => &[SCALE, CAP, FG, NR, STRUCTURE, TONE, PASSES, ENABLE, STAGE, OUTPUT, RENDER, DYNAMIC],
        }
    }
    pub fn preset(&mut self, tab: usize, choice: usize) {
        // The middle button always restores this page only.
        let values: &[u32] = match (tab, choice) {
            (1, 0) => &[38, 50, 55, 70, 0, 0],
            (1, 2) => &[70, 100, 95, 95, 80, 3],
            (2, 0) => &[96, 65, 70, 18, 65, 70],
            (2, 2) => &[112, 155, 165, 30, 135, 130],
            (4, 0) => &[1, 35, 25, 35, 50, 1],
            (4, 2) => &[1, 75, 70, 90, 20, 4],
            (3, 0) => &[70, 25, 1, 35, 60, 35, 1, 0],
            (3, 2) => &[100, 60, 3, 50, 75, 40],
            _ => &[],
        };
        for (j, &i) in Self::indices(tab).iter().enumerate() {
            self.0[i] = values.get(j).copied().unwrap_or_else(|| Self::default().0[i]);
        }
    }
    pub fn factor(self, i: usize) -> f32 {
        self.0[i] as f32 / 100.
    }
    pub fn parse(s: &str) -> Self {
        let mut t = Self::default();
        for (i, x) in s.split(',').take(FIELDS.len()).enumerate() {
            if let Ok(n) = x.parse::<u32>() {
                let (_, a, b, _) = FIELDS[i];
                if i == NR && n == 0 {
                    t.0[ENABLE] = 0;
                } else {
                    t.0[i] = n.clamp(a, b);
                }
            }
        }
        t
    }
    pub fn save(self) -> String {
        self.0.map(|x| x.to_string()).join(",")
    }
    pub fn neural(self) -> [u32; 7] {
        [ENABLE, NR, STRUCTURE, TONE, PASSES, STAGE, DYNAMIC].map(|i| self.0[i])
    }
    // Fixed heights follow the actual aspect ratio. Limit supersampling on ultra-wide windows.
    pub fn target(self, window: (u32, u32), rtx: bool) -> (u32, u32) {
        let (w, h) = (window.0.max(8), window.1.max(8));
        if !rtx || self.0[OUTPUT] == 0 {
            return (w, h);
        }
        let height = HEIGHTS[self.0[OUTPUT] as usize];
        let k = (height as f64 / h as f64).min(4096. / w as f64);
        let even = |n: u32| ((n as f64 * k).round() as u32 & !1).max(8);
        (even(w), even(h))
    }
    pub fn post(self) -> bool {
        self.0[STAGE] == 2 && self.0[ENABLE] != 0
    }
    fn requested_fraction(self, target: (u32, u32)) -> f32 {
        if self.0[RENDER] == 0 {
            self.factor(SCALE)
        } else {
            (HEIGHTS[self.0[RENDER] as usize] as f32 / target.1.max(1) as f32).clamp(0.5, 1.)
        }
    }
    // This provider accepts post-SR at Quality or below, plus full-size DLAA.
    // In between it accepts the option but never evaluates a frame.
    pub fn fraction(self, target: (u32, u32)) -> f32 {
        let requested = self.requested_fraction(target);
        if self.post() && requested < 1. {
            requested.min(2. / 3.)
        } else {
            requested
        }
    }
    pub fn scene(self, target: (u32, u32)) -> (u32, u32) {
        let k = self.fraction(target);
        let scaled = |n: u32| {
            let x = (n as f32 * k).round() as u32;
            let x = if self.post() && k < 1. { x.min(n * 2 / 3) } else { x };
            (x & !1).max(8)
        };
        (scaled(target.0), scaled(target.1))
    }
    fn step_render(&mut self, target: (u32, u32), up: bool) {
        let now = self.scene(target).1;
        let choices = HEIGHTS
            .iter()
            .enumerate()
            .filter(|(_, h)| **h * 2 >= target.1 && **h < target.1 && (!self.post() || **h * 3 <= target.1 * 2));
        let next = if up {
            choices.filter(|(_, h)| **h > now).next()
        } else {
            choices.filter(|(_, h)| **h < now).next_back()
        };
        if let Some((index, _)) = next {
            self.0[RENDER] = index as u32;
        } else {
            self.0[RENDER] = 0;
            self.0[SCALE] = if up { 100 } else { 50 };
        }
    }
}
/// Raw start-to-start intervals. Excludes startup and sleep, includes runtime stalls.
#[derive(Default)]
pub struct FrameTimes {
    samples: std::collections::VecDeque<f32>,
    scratch: Vec<f32>,
}
impl FrameTimes {
    pub fn clear(&mut self) {
        self.samples.clear();
    }
    pub fn push(&mut self, dt: f32) {
        if self.samples.len() == 1800 {
            self.samples.pop_front();
        }
        self.samples.push_back(dt);
    }
    pub fn lows(&mut self) -> (f32, f32) {
        self.scratch.clear();
        self.scratch.extend(self.samples.iter().copied());
        self.scratch.sort_unstable_by(|a, b| b.total_cmp(a));
        let low = |den: usize| {
            let n = self.scratch.len() / den;
            if n == 0 {
                0.
            } else {
                n as f32 / self.scratch[..n].iter().sum::<f32>()
            }
        };
        (low(100), low(1000))
    }
}
#[derive(Default)]
pub struct Dock {
    pub tab: usize,
    pub page: usize,
    pub window: (u32, u32),
    pub launcher: bool,
    pub wallpaper_rtx: bool,
    pub action: Option<TrayCmd>,
    pub lows: (f32, f32),
    pub automatic: bool,
    pub nr_size: (u32, u32),
    pub live_passes: u32,
    pub live_stage: u32,
    pub tune: Tune,
    pub drag: Option<usize>,
    pub fps: f32,
    pub actual: u32,
    pub measured: f32,
    pub small: bool,
    pub focused: bool,
    pub nr_active: bool,
    pub sr: bool,
    pub rtx: bool,
    pub tracing: bool,
    pub ray_ms: f32,
    pub dxr_failed: bool,
    pub neural_ms: f32,
    pub pending: bool,
    pub dirty: bool,
    pub rendered: (u32, u32),
    hits: Vec<([f32; 4], usize)>,
    track: (f32, f32),
}
fn inside(r: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3]
}
impl Dock {
    fn preset_tab(&self) -> usize {
        if self.tab == 3 && self.page == 3 {
            4
        } else {
            self.tab
        }
    }
    pub fn clear(&mut self) {
        self.hits.clear()
    }
    pub fn press(&mut self, at: (f32, f32)) {
        if let Some(&(_, id)) = self.hits.iter().find(|(r, _)| inside(*r, at)) {
            match id {
                20..=23 => {
                    self.tab = id - 20;
                    self.clear()
                }
                30..=32 => {
                    self.tune.preset(self.preset_tab(), id - 30);
                    self.dirty = true;
                }
                40..=42 | 54 => {
                    self.page = if id == 54 { 3 } else { id - 40 };
                    self.clear();
                }
                55 => {
                    self.tune.0[RT_ON] ^= 1;
                    self.dirty = true;
                }
                43 => {
                    self.tune.0[ENABLE] ^= 1;
                    self.dirty = true;
                }
                44..=45 => {
                    self.tune.0[STAGE] = (id - 43) as u32;
                    self.dirty = true;
                }
                46..=47 => {
                    let mut display = self.tune;
                    if !self.rtx {
                        display.0[ENABLE] = 0;
                    }
                    display.step_render(self.tune.target(self.window, self.rtx), id == 47);
                    self.tune.0[SCALE] = display.0[SCALE];
                    self.tune.0[RENDER] = display.0[RENDER];
                    self.dirty = true;
                }
                48..=49 => {
                    let idx = self.tune.0[OUTPUT];
                    self.tune.0[OUTPUT] = if id == 49 {
                        if idx == 0 {
                            3
                        } else if idx == 8 {
                            0
                        } else {
                            idx + 1
                        }
                    } else if idx == 0 {
                        8
                    } else if idx <= 3 {
                        0
                    } else {
                        idx - 1
                    };
                    self.dirty = true;
                }
                50 => {
                    self.tune.0[DYNAMIC] ^= 1;
                    self.dirty = true;
                }
                53 => {
                    self.tune.0[OUTPUT] = 0;
                    self.dirty = true;
                }
                51 => self.action = Some(TrayCmd::Panel),
                52 => self.action = Some(TrayCmd::ToggleWallpaper),
                60..=67 => {
                    self.action = Some(
                        [
                            TrayCmd::Reef,
                            TrayCmd::TimeOfDay,
                            TrayCmd::Life,
                            TrayCmd::Glow,
                            TrayCmd::Garden,
                            TrayCmd::Labels,
                            TrayCmd::Panel,
                            TrayCmd::ToggleWallpaper,
                        ][id - 60],
                    )
                }
                0..=18 | RT_SHADOW..=RT_SAMPLES => {
                    self.drag = Some(id);
                    self.slide(at.0)
                }
                _ => {}
            }
        }
    }
    pub fn slide(&mut self, x: f32) {
        if let Some(i) = self.drag {
            let (_, lo, hi, step) = FIELDS[i];
            let f = ((x - self.track.0) / self.track.1.max(1.)).clamp(0., 1.);
            let value = lo + ((hi - lo) as f32 * f / step as f32).round() as u32 * step;
            if i == SCALE {
                self.tune.0[RENDER] = 0;
            }
            self.tune.0[i] = if i == SCALE && self.rtx && self.tune.post() {
                [50, 55, 60, 65, 67, 100][(f * 5.).round() as usize]
            } else {
                value.min(hi)
            };
            self.dirty = true;
        }
    }
    pub fn hit(&mut self, r: [f32; 4], id: usize) {
        self.hits.push((r, id))
    }
    pub fn button(&mut self, p: &mut Painter, r: [f32; 4], s: f32, label: &str, id: usize, active: bool, mouse: Option<(f32, f32)>) {
        let hover = mouse.is_some_and(|at| inside(r, at));
        let [x, y, w, h] = r;
        p.rect(
            x,
            y,
            w,
            h,
            6. * s,
            rgba(
                if active {
                    0x20586c
                } else if hover {
                    0x2c495f
                } else {
                    0x192e46
                },
                0.98,
            ),
        );
        let f = 11.8 * s;
        let tw = p.measure(f, true, label);
        p.text(
            x + (w - tw) * 0.5,
            y + 4. * s,
            f,
            true,
            rgba(if active { 0x91fce9 } else { 0xd0e3f2 }, 1.),
            label,
        );
        self.hits.push((r, id));
    }
    fn toggle(&mut self, p: &mut Painter, r: [f32; 4], s: f32, label: &str, id: usize, on: bool, mouse: Option<(f32, f32)>) {
        let [x, y, w, h] = r;
        let c = rgba(if on { 0x74efdb } else { 0xadbed1 }, 1.);
        p.rect(
            x,
            y,
            w,
            h,
            6. * s,
            rgba(if mouse.is_some_and(|a| inside(r, a)) { 0x284c60 } else { 0x172f47 }, 1.),
        );
        p.rect(x + 7. * s, y + 6. * s, 14. * s, 14. * s, 3. * s, c);
        if on {
            for i in 0..=9 {
                let dy = if i < 4 { i } else { 6 - i };
                p.rect(
                    x + (9 + i) as f32 * s,
                    y + (12 + dy) as f32 * s,
                    2. * s,
                    2.2 * s,
                    s,
                    rgba(0x0c2036, 1.),
                );
            }
        } else {
            p.rect(x + 8.5 * s, y + 7.5 * s, 11. * s, 11. * s, 2. * s, rgba(0x172f47, 1.));
        }
        p.text(x + 29. * s, y + 4. * s, 12. * s, true, c, label);
        let state = if on { "On" } else { "Off" };
        let tw = p.measure(12. * s, true, state);
        p.text(x + w - tw - 9. * s, y + 4. * s, 12. * s, true, c, state);
        self.hit(r, id);
    }
    pub fn tabs(&mut self, p: &mut Painter, r: [f32; 4], s: f32, mouse: Option<(f32, f32)>) {
        let w = (r[2] - 34. * s) / 4.;
        for (i, label) in ["Tank", "Fish", "Light", "GPU"].iter().enumerate() {
            self.button(
                p,
                [r[0] + 11. * s + (w + 4. * s) * i as f32, r[1], w, 25. * s],
                s,
                label,
                20 + i,
                self.tab == i,
                mouse,
            )
        }
    }
    pub fn draw(&mut self, p: &mut Painter, r: [f32; 4], s: f32, mouse: Option<(f32, f32)>, visible: usize, total: usize, reef: &str) {
        let [x, y, w, h] = r;
        p.rect(x, y, w, h, 14. * s, rgba(0x06142a, 0.95));
        p.rect(x + s, y + s, w - 2. * s, h - 2. * s, 13. * s, rgba(0x0c2036, 0.89));
        let l = x + 16. * s;
        let width = w - 32. * s;
        let white = rgba(0xebf6ff, 1.);
        let teal = rgba(0x74efdb, 1.);
        let dim = rgba(0xa8c5db, 1.);
        self.button(p, [l, y + 8. * s, 103. * s, 24. * s], s, &format!("{}  −", reef), 51, false, mouse);
        let fps = if self.fps > 0. {
            if self.actual > 1 && self.measured > 0. {
                format!("{:.0} base  ·  {:.0} FPS", self.fps, self.measured)
            } else if self.actual > 1 {
                format!("{:.0} base  ·  ~{:.0} FPS", self.fps, self.fps * self.actual as f32)
            } else {
                format!("{:.0} FPS", self.fps)
            }
        } else {
            "Studio".into()
        };
        let tw = p.measure(12. * s, true, &fps);
        p.text(l + width - tw, y + 12. * s, 12. * s, true, teal, &fps);
        self.tabs(p, [x, y + 39. * s, w, 0.], s, mouse);
        let mut cy = y + 76. * s;
        let target = self.tune.target(self.window, self.rtx);
        let mut display = self.tune;
        if !self.rtx {
            display.0[ENABLE] = 0;
        }
        let scene = display.scene(target);
        let mut ids = Tune::indices(self.tab);
        let mut gap = 40.;
        if self.tab == 3 {
            let bw = (width - 12. * s) / 4.;
            for (j, name) in ["Display", "DLSS 5", "Pacing", "Rays"].iter().enumerate() {
                self.button(
                    p,
                    [l + (bw + 4. * s) * j as f32, y + 71. * s, bw, 25. * s],
                    s,
                    name,
                    if j == 3 { 54 } else { 40 + j },
                    self.page == j,
                    mouse,
                );
            }
            cy = y + 105. * s;
            if self.page == 3 && (!self.rtx || self.dxr_failed) {
                p.text(l, cy + 20. * s, 13. * s, true, white, "Ray tracing unavailable");
                p.text(
                    l,
                    cy + 47. * s,
                    12. * s,
                    false,
                    dim,
                    if self.rtx {
                        "DXR 1.1 could not start."
                    } else {
                        "Use the Moonveil RTX edition."
                    },
                );
                return;
            }
            if !self.rtx && self.page == 1 {
                p.text(
                    l,
                    cy + 16. * s,
                    13. * s,
                    true,
                    white,
                    if self.wallpaper_rtx {
                        "Wallpaper uses native graphics."
                    } else {
                        "Native graphics"
                    },
                );
                if self.wallpaper_rtx {
                    p.text(l, cy + 42. * s, 12. * s, false, dim, "Switch to a window for DLSS and FG.");
                    self.button(p, [l, cy + 78. * s, width, 27. * s], s, "Open RTX window", 52, true, mouse);
                } else {
                    p.text(l, cy + 42. * s, 12. * s, false, dim, "Open Moonveil RTX for DLSS and FG.");
                }
                return;
            }
            match self.page {
                3 => {
                    self.toggle(
                        p,
                        [l, cy, width, 26. * s],
                        s,
                        "Ray tracing  ·  DXR",
                        55,
                        self.tune.0[RT_ON] != 0,
                        mouse,
                    );
                    cy += 33. * s;
                    gap = 34.;
                    ids = &Tune::indices(4)[1..];
                }
                1 => {
                    self.toggle(p, [l, cy, width, 26. * s], s, "DLSS 5", 43, self.tune.0[ENABLE] == 1, mouse);
                    let bw = (width - 6. * s) / 2.;
                    for (j, label) in ["Pre-upscale", "Post-upscale"].iter().enumerate() {
                        self.button(
                            p,
                            [l + (bw + 6. * s) * j as f32, cy + 32. * s, bw, 24. * s],
                            s,
                            label,
                            44 + j,
                            self.tune.0[STAGE] == 1 + j as u32,
                            mouse,
                        );
                    }
                    cy += 63. * s;
                    ids = &[PASSES, NR, STRUCTURE, TONE];
                    gap = 36.;
                }
                2 => {
                    if self.rtx {
                        self.toggle(
                            p,
                            [l, cy, width, 26. * s],
                            s,
                            "Dynamic FG  ·  60 FPS",
                            50,
                            self.tune.0[DYNAMIC] != 0,
                            mouse,
                        );
                        cy += 37. * s;
                    }
                    ids = if !self.rtx || self.tune.0[DYNAMIC] != 0 {
                        &[CAP]
                    } else {
                        &[CAP, FG]
                    };
                    let row = y + 238. * s;
                    p.text(l, row, 12. * s, true, dim, "BASE FRAME LOWS");
                    for (j, (label, v)) in [("1%", self.lows.0), ("0.1%", self.lows.1)].iter().enumerate() {
                        let x = l + j as f32 * (width + 6. * s) * 0.5;
                        p.rect(x, row + 23. * s, (width - 6. * s) * 0.5, 32. * s, 6. * s, rgba(0x162e46, 1.));
                        p.text(x + 8. * s, row + 30. * s, 12. * s, false, dim, label);
                        let rate = if *v > 0. { format!("{v:.1} fps") } else { "Sampling".into() };
                        p.text(x + 46. * s, row + 30. * s, 11.5 * s, true, teal, &rate);
                    }
                    if self.rtx && self.tune.0[DYNAMIC] != 0 {
                        p.text(
                            l,
                            y + 190. * s,
                            12. * s,
                            true,
                            teal,
                            if self.automatic {
                                "Dynamic 60  ·  applied"
                            } else {
                                "Dynamic 60  ·  requested"
                            },
                        );
                        p.text(l, y + 208. * s, 11.5 * s, false, dim, "Plugin adjusts the multiplier.");
                    }
                }
                _ => {
                    for (j, (label, (w, h))) in [("Render at", scene), ("Upscale to", target)].into_iter().enumerate() {
                        p.text(l, cy + 5. * s, 12.5 * s, false, white, label);
                        let tx = l + width - 154. * s;
                        if j == 0 || self.rtx {
                            for k in 0..2 {
                                self.button(
                                    p,
                                    [tx + 128. * s * k as f32, cy, 26. * s, 26. * s],
                                    s,
                                    ["−", "+"][k],
                                    46 + 2 * j + k,
                                    false,
                                    mouse,
                                );
                            }
                        }
                        let size = format!("{w} × {h}");
                        let tw = p.measure(12. * s, true, &size);
                        p.text(tx + 77. * s - tw * 0.5, cy + 5. * s, 12. * s, true, teal, &size);
                        cy += 35. * s;
                    }
                    cy += 6. * s;
                    ids = &[SCALE];
                    let fit = if self.tune.0[OUTPUT] == 0 || !self.rtx {
                        "Matches window".to_string()
                    } else {
                        format!("Fits {} × {} window", self.window.0, self.window.1)
                    };
                    p.text(l, y + 221. * s, 12. * s, false, dim, &fit);
                    if self.rtx && self.tune.post() {
                        p.text(l, y + 240. * s, 11.5 * s, false, teal, "Post-upscale uses 50–67% or 100%.");
                    }
                    if self.rtx {
                        self.button(
                            p,
                            [l, y + 263. * s, width, 26. * s],
                            s,
                            "Match window size",
                            53,
                            self.tune.0[OUTPUT] == 0,
                            mouse,
                        );
                    } else if self.wallpaper_rtx {
                        self.button(p, [l, y + 263. * s, width, 26. * s], s, "Open RTX window", 52, true, mouse);
                    }
                }
            }
        }
        let mut hint = None;
        self.track = (l, width);
        for &i in ids {
            let (name, a, b, _) = FIELDS[i];
            let val = if i == SCALE {
                (display.fraction(target) * 100.).round() as u32
            } else {
                self.tune.0[i]
            };
            let disabled = (FG..=TONE).contains(&i) && !self.rtx;
            let text = if disabled {
                "Unavailable".into()
            } else if i == ALERTS || i == PASSES || i == RT_SAMPLES {
                if val == 0 {
                    "Off".into()
                } else {
                    val.to_string()
                }
            } else if i == CAP {
                format!("{} fps", val)
            } else if i == FG {
                if val == 1 {
                    "Off".into()
                } else {
                    format!("{}×", val)
                }
            } else if i == NR && val == 0 {
                "Off".into()
            } else {
                format!("{}%", val)
            };
            let hot = self.drag == Some(i);
            let hit = [l - 7. * s, cy - 2. * s, width + 14. * s, (gap - 3.) * s];
            let hover = mouse.is_some_and(|at| inside(hit, at));
            if hot || hover {
                hint = Some(if i >= RT_SHADOW {
                    [
                        "Trace light past fish and reef edges.",
                        "Darken crevices and points of contact.",
                        "Reflect the reef and fish in the water.",
                        "Scatter reflected rays more widely.",
                        "More samples increase GPU time.",
                    ][i - RT_SHADOW]
                } else {
                    [
                        "All species keep their size ratios.",
                        "Monitoring still covers every program.",
                        "Slows the fish and drifting flakes.",
                        "Adjusts all four moon jellies.",
                        "Set to zero to hide flag bubbles.",
                        "Changes brightness before tone mapping.",
                        "Softens highlights around bright fins.",
                        "Scatters surface light into the depths.",
                        "Brings out scales and fin detail.",
                        "Lower this to reduce GPU load.",
                        "Caps rendered frames before FG.",
                        "Extra frames need window focus.",
                        "The checkbox preserves your settings.",
                        "Adjusts neural detail and edges.",
                        "Adjusts neural lighting and color.",
                        "More haze softens distant fish.",
                        "Use B to switch glow on or off.",
                        "Limit messages as apps open or close.",
                        "Extra passes cost more GPU time.",
                    ][i]
                });
            }
            let col = if disabled {
                rgba(0x647d93, 1.)
            } else if hot || hover {
                rgba(0xffffff, 1.)
            } else {
                teal
            };
            p.text(l, cy, 12.5 * s, false, if disabled { dim } else { white }, name);
            let tw = p.measure(12.5 * s, true, &text);
            p.text(l + width - tw, cy, 12.5 * s, true, col, &text);
            let k = if i == SCALE && self.rtx && self.tune.post() {
                width
                    * match val {
                        100 => 1.,
                        67 => 0.8,
                        _ => val.saturating_sub(50) as f32 / 25.,
                    }
            } else {
                width * val.saturating_sub(a) as f32 / (b - a) as f32
            };
            p.rect(l, cy + 23. * s, width, 4. * s, 2. * s, rgba(0x314b63, 1.));
            if !disabled {
                if k > 0. {
                    p.rect(l, cy + 23. * s, k, 4. * s, 2. * s, col)
                }
                let rad = if hot || hover { 7. * s } else { 5. * s };
                p.rect(l + k - rad, cy + 25. * s - rad, 2. * rad, 2. * rad, rad, col);
                self.hits.push((hit, i))
            }
            cy += gap * s;
        }
        cy = y + 314. * s;
        let mut lines = match self.tab {
            1 => [
                format!("{visible} of {total} program fish visible"),
                "Size ratios stay the same.".into(),
                "Hidden fish still count in Tank.".into(),
            ],
            2 => [
                "Adjust the light across the whole reef.".into(),
                "Bloom softens bright highlights.".into(),
                "Try T to change the time of day.".into(),
            ],
            _ => [
                format!(
                    "{} × {}  ·  {}",
                    self.rendered.0,
                    self.rendered.1,
                    if self.sr {
                        if self.rendered.0.abs_diff(target.0) <= 1 && self.rendered.1.abs_diff(target.1) <= 1 {
                            "DLAA"
                        } else {
                            "DLSS SR"
                        }
                    } else {
                        "Spatial"
                    }
                ),
                if !self.rtx {
                    "Native renderer".into()
                } else {
                    format!(
                        "DLSS 5 {}   ·   FG {}",
                        if self.nr_active {
                            "active"
                        } else if self.tune.0[ENABLE] == 0 {
                            "off"
                        } else {
                            "idle"
                        },
                        if self.actual > 1 {
                            format!("{}× active", self.actual)
                        } else if self.tune.0[FG] == 1 && self.tune.0[DYNAMIC] == 0 {
                            "off".into()
                        } else {
                            "idle".into()
                        }
                    )
                },
                if self.pending {
                    "Updating the RTX plugin...".into()
                } else if self.rtx && self.small && (self.tune.0[FG] > 1 || self.tune.0[DYNAMIC] != 0) {
                    "FG needs at least 540 px per side.".into()
                } else if self.rtx && !self.focused && (self.tune.0[FG] > 1 || self.tune.0[DYNAMIC] != 0) && self.actual < 2 {
                    if self.wallpaper_rtx && self.page == 1 && self.nr_active {
                        format!("Wallpaper  ·  {:.1} ms neural", self.neural_ms.max(0.))
                    } else if self.wallpaper_rtx {
                        "Open a window for focused FG.".into()
                    } else {
                        "Focus the window to resume FG.".into()
                    }
                } else if self.nr_active && self.neural_ms > 0. {
                    format!("Neural pass  ·  {:.1} ms", self.neural_ms)
                } else if self.rtx {
                    "RTX compatibility plugin".into()
                } else {
                    "Launch the RTX edition for DLSS.".into()
                },
            ],
        };
        if self.tab == 3 && self.rtx {
            if self.page == 3 {
                lines[0] = if self.tracing {
                    format!("DXR 1.1  ·  {} × {}", self.rendered.0, self.rendered.1)
                } else {
                    "Ray tracing off".into()
                };
                lines[2] = if self.tracing && self.ray_ms > 0. {
                    format!("Ray tracing  ·  {:.2} ms GPU", self.ray_ms)
                } else if self.tracing {
                    "Tracing before DLSS".into()
                } else {
                    "Adjust settings, then switch it on.".into()
                };
            } else if self.page == 1 && self.nr_active && !self.pending {
                lines[0] = format!(
                    "{}× {}  ·  {} × {}",
                    self.live_passes,
                    if self.live_stage == 1 { "pre" } else { "post" },
                    self.nr_size.0,
                    self.nr_size.1
                );
            } else if self.page == 0 {
                lines[0] = format!("{} → {} × {}", lines[0], target.0, target.1);
            }
        }
        if let Some(help) = hint {
            lines[2] = help.into();
        }
        for (i, line) in lines.iter().enumerate() {
            p.text(l, cy + i as f32 * 17. * s, 11.6 * s, i == 0, if i == 0 { teal } else { dim }, line);
        }
        let presets = match self.preset_tab() {
            4 => ["Light", "Reset", "Ultra"],
            1 => ["Sparse", "Reset", "Full"],
            2 => ["Clear", "Reset", "Radiant"],
            _ => ["Eco", "Reset", "Boost"],
        };
        let pw = (width - 12. * s) / 3.;
        for (j, name) in presets.iter().enumerate() {
            let mut t = self.tune;
            t.preset(self.preset_tab(), j);
            self.button(
                p,
                [l + (pw + 6. * s) * j as f32, y + h - 38. * s, pw, 25. * s],
                s,
                name,
                30 + j,
                self.tune == t,
                mouse,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_round_trip() {
        let t = Tune::parse("0,888,foo,55");
        assert_eq!(t.0[..4], [20, 100, 75, 55]);
        assert_eq!(t, Tune::parse(&t.save()))
    }
    #[test]
    fn painted_tabs_and_click_targets_agree() {
        let mut p = Painter::new();
        let mut dock = Dock {
            rtx: true,
            ..Dock::default()
        };
        for s in [0.75, 1.0, 1.5, 2.0] {
            dock.clear();
            p.begin();
            dock.tabs(&mut p, [0., 0., 278. * s, 0.], s, None);
            dock.press((115. * s, 10. * s));
            assert_eq!(dock.tab, 1);
            dock.draw(&mut p, [0., 0., 278. * s, 420. * s], s, None, 80, 100, "Moonveil");
            dock.press((16. * s, 100. * s));
            assert_eq!(dock.tune.0[FISH], 20);
            dock.slide(262. * s);
            dock.drag = None;
            assert_eq!(dock.tune.0[FISH], 125);
            dock.press((138. * s, 395. * s));
            assert_eq!(dock.tune.0[FISH], 54);
            dock.press((230. * s, 52. * s));
            assert_eq!(dock.tab, 3);
            dock.draw(&mut p, [0., 0., 278. * s, 420. * s], s, None, 80, 100, "Moonveil");
            dock.press((169. * s, 83. * s));
            dock.draw(&mut p, [0., 0., 278. * s, 420. * s], s, None, 80, 100, "Moonveil");
            dock.press((262. * s, 204. * s));
            dock.drag = None;
            assert_eq!(dock.tune.0[FG], 4);
            dock.press((108. * s, 83. * s));
            dock.draw(&mut p, [0., 0., 278. * s, 420. * s], s, None, 80, 100, "Moonveil");
            dock.press((30. * s, 117. * s));
            assert_eq!(dock.tune.0[ENABLE], 0);
            dock.press((250. * s, 148. * s));
            assert_eq!(dock.tune.0[STAGE], 2);
            dock.press((262. * s, 191. * s));
            dock.drag = None;
            assert_eq!(dock.tune.0[PASSES], 4);
            dock.press((16. * s, 395. * s));
            assert_eq!(dock.tune.0[SCALE], 70);
            dock.press((142. * s, 395. * s));
            assert_eq!(dock.tune, Tune::default());
        }
    }
    #[test]
    fn rays_tab_has_independent_presets_and_persists() {
        let mut p = Painter::new();
        let mut d = Dock {
            rtx: true,
            tab: 3,
            window: (1280, 720),
            ..Default::default()
        };
        let draw = |d: &mut Dock, p: &mut Painter| {
            p.begin();
            d.clear();
            d.draw(p, [0., 0., 278., 420.], 1., None, 10, 10, "Moonveil");
        };
        draw(&mut d, &mut p);
        d.press((230., 82.));
        assert_eq!(d.page, 3);
        draw(&mut d, &mut p);
        d.press((31., 115.));
        assert_eq!(d.tune.0[RT_ON], 0);
        d.press((260., 297.));
        assert_eq!(d.tune.0[RT_SAMPLES], 4);
        d.drag = None;
        let off = d.tune;
        assert_eq!(Tune::parse(&off.save()), off);
        d.press((33., 394.));
        assert_eq!(d.tune.0[RT_SAMPLES], 1);
        d.press((231., 394.));
        assert_eq!(d.tune.0[RT_SAMPLES], 4);
        assert_eq!(d.tune.0[RT_ON], 1);
        assert_eq!(d.tune.neural(), off.neural());
        assert_eq!(d.tune.0[FG], off.0[FG]);
        d.press((134., 394.));
        assert_eq!(d.tune, Tune::default());
    }
    #[test]
    fn presets_are_local() {
        let mut t = Tune::default();
        t.preset(1, 0);
        let fish = t;
        t.preset(3, 2);
        assert_eq!(t.0[FISH], 38);
        assert_eq!(t.0[FG], 3);
        t.preset(3, 1);
        assert_eq!(t, fish);
        t.preset(1, 1);
        assert_eq!(t, Tune::default());
    }
    #[test]
    fn paused_effect_retains_strength_and_old_settings_migrate() {
        let mut t = Tune::parse("54,80,75,80,55,104,115,110,24,100,30,2,0,65,40,115,90,0");
        assert_eq!(t.0[ENABLE], 0);
        assert_eq!(t.0[NR], 35);
        t.0[PASSES] = 4;
        t.0[DYNAMIC] = 1;
        t.0[STAGE] = 2;
        t.0[NR] = 80;
        assert_eq!(Tune::parse(&t.save()).neural(), [0, 80, 65, 40, 4, 2, 1]);
    }
    #[test]
    fn resolution_steps_follow_aspect_and_restrict_input() {
        let mut t = Tune::default();
        t.0[OUTPUT] = 6;
        let target = t.target((1280, 720), true);
        assert_eq!(target, (1920, 1080));
        assert_eq!(t.target((1280, 720), false), (1280, 720));
        for height in [900, 720, 540, 540] {
            t.step_render(target, false);
            assert_eq!(t.scene(target).1, height);
        }
        t.step_render(target, true);
        assert_eq!(t.scene(target), (1280, 720));
        assert_eq!(t.scene((3840, 2160)), (1920, 1080));
        assert!(t.target((3840, 320), true).0 <= 4096);
    }
    #[test]
    fn post_scale_avoids_inactive_subrect_and_restores_selection() {
        let mut t = Tune::default();
        t.0[SCALE] = 75;
        t.0[STAGE] = 2;
        assert_eq!(t.scene((1280, 720)), (852, 480));
        t.0[STAGE] = 1;
        assert_eq!(t.scene((1280, 720)), (960, 540));
        t.0[STAGE] = 2;
        t.0[SCALE] = 100;
        assert_eq!(t.scene((1280, 720)), (1280, 720));
    }
    #[test]
    fn lows_use_slowest_base_intervals() {
        let mut times = FrameTimes::default();
        times.push(0.1);
        for _ in 0..999 {
            times.push(0.02);
        }
        let (one, point) = times.lows();
        assert!((one - 10. / 0.28).abs() < 0.01);
        assert!((point - 10.).abs() < 0.01);
        for _ in 0..1800 {
            times.push(0.025);
        }
        assert!((times.lows().1 - 40.).abs() < 0.01);
        times.clear();
        assert_eq!(times.lows(), (0., 0.));
    }
    #[test]
    fn dynamic_toggle_preserves_manual_multiplier() {
        let mut p = Painter::new();
        let mut d = Dock {
            rtx: true,
            tab: 3,
            page: 2,
            window: (1280, 720),
            ..Default::default()
        };
        d.tune.0[FG] = 3;
        for enabled in [1, 0] {
            p.begin();
            d.clear();
            d.draw(&mut p, [0., 0., 278., 420.], 1., None, 1, 2, "Moonveil");
            d.press((32., 117.));
            assert_eq!(d.tune.0[DYNAMIC], enabled);
            assert_eq!(d.tune.0[FG], 3);
        }
        d.press((40., 18.));
        assert_eq!(d.action, Some(TrayCmd::Panel));
    }
    #[test]
    fn slider_capture() {
        let mut d = Dock::default();
        d.hits.push(([10., 0., 120., 30.], 0));
        d.track = (20., 100.);
        d.press((70., 10.));
        assert_eq!(d.tune.0[0], 73);
        d.slide(-5.);
        assert_eq!(d.tune.0[0], 20);
        d.slide(500.);
        assert_eq!(d.tune.0[0], 125);
        d.drag = None;
        d.slide(20.);
        assert_eq!(d.tune.0[0], 125)
    }
}
