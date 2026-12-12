//! Native aquarium controls. Values are integral percentages unless labeled.
use crate::gfx::ui::{rgba, Painter};
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tune(pub [u32; 18]);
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
pub const FIELDS: [(&str, u32, u32, u32); 18] = [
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
    ("DLSS 5 strength", 0, 100, 5),
    ("Structure", 0, 100, 5),
    ("Tone", 0, 100, 5),
    ("Water haze", 30, 220, 5),
    ("Reef glow", 0, 180, 5),
    ("Activity alerts", 0, 5, 1),
];
impl Default for Tune {
    fn default() -> Self {
        Self([54, 80, 75, 80, 55, 104, 115, 110, 24, 100, 30, 2, 35, 60, 35, 115, 90, 0])
    }
}
impl Tune {
    pub fn indices(tab: usize) -> &'static [usize] {
        match tab {
            1 => &[FISH, DENSITY, SPEED, JELLY, FLAGS, ALERTS],
            2 => &[LIGHT, BLOOM, RAYS, SHARP, HAZE, GLOW],
            _ => &[SCALE, CAP, FG, NR, STRUCTURE, TONE],
        }
    }
    pub fn preset(&mut self, tab: usize, choice: usize) {
        // The middle button always restores this page only.
        let values: &[u32] = match (tab, choice) {
            (1, 0) => &[38, 50, 55, 70, 0, 0],
            (1, 2) => &[70, 100, 95, 95, 80, 3],
            (2, 0) => &[96, 65, 70, 18, 65, 70],
            (2, 2) => &[112, 155, 165, 30, 135, 130],
            (3, 0) => &[70, 25, 1, 0, 60, 35],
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
                t.0[i] = n.clamp(a, b)
            }
        }
        t
    }
    pub fn save(self) -> String {
        self.0.map(|x| x.to_string()).join(",")
    }
    pub fn neural(self) -> [u32; 3] {
        [self.0[NR], self.0[STRUCTURE], self.0[TONE]]
    }
}
#[derive(Default)]
pub struct Dock {
    pub tab: usize,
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
                    self.tune.preset(self.tab, id - 30);
                    self.dirty = true;
                }
                0..=17 => {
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
            self.tune.0[i] = value.min(hi);
            self.dirty = true;
        }
    }
    fn button(&mut self, p: &mut Painter, r: [f32; 4], s: f32, label: &str, id: usize, active: bool, mouse: Option<(f32, f32)>) {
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
        p.text(l, y + 11. * s, 13. * s, true, rgba(0xbfb7ff, 1.), &reef.to_uppercase());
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
        let ids = Tune::indices(self.tab);
        let mut hint = None;
        self.track = (l, width);
        for &i in ids {
            let (name, a, b, _) = FIELDS[i];
            let val = self.tune.0[i];
            let disabled = (FG..=TONE).contains(&i) && !self.rtx;
            let text = if disabled {
                "Unavailable".into()
            } else if i == ALERTS {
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
            let hit = [l - 7. * s, cy - 2. * s, width + 14. * s, 37. * s];
            let hover = mouse.is_some_and(|at| inside(hit, at));
            if hot || hover {
                hint = Some(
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
                        "Set to zero to turn DLSS 5 off.",
                        "Adjusts neural detail and edges.",
                        "Adjusts neural lighting and color.",
                        "More haze softens distant fish.",
                        "Use B to switch glow on or off.",
                        "Limit messages as apps open or close.",
                    ][i],
                );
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
            let k = width * (val - a) as f32 / (b - a) as f32;
            p.rect(l, cy + 23. * s, width, 4. * s, 2. * s, rgba(0x314b63, 1.));
            if !disabled {
                if k > 0. {
                    p.rect(l, cy + 23. * s, k, 4. * s, 2. * s, col)
                }
                let rad = if hot || hover { 7. * s } else { 5. * s };
                p.rect(l + k - rad, cy + 25. * s - rad, 2. * rad, 2. * rad, rad, col);
                self.hits.push((hit, i))
            }
            cy += 40. * s;
        }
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
                        if self.rendered.0 > 0 && self.tune.0[SCALE] == 100 {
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
                        } else if self.tune.0[NR] == 0 {
                            "off"
                        } else {
                            "idle"
                        },
                        if self.actual > 1 {
                            format!("{}× active", self.actual)
                        } else if self.tune.0[FG] == 1 {
                            "off".into()
                        } else {
                            "idle".into()
                        }
                    )
                },
                if self.pending {
                    "Updating the RTX plugin...".into()
                } else if self.rtx && self.small && self.tune.0[FG] > 1 {
                    "FG needs at least 540 px per side.".into()
                } else if self.rtx && !self.focused && self.tune.0[FG] > 1 && self.actual < 2 {
                    "Focus the window to resume FG.".into()
                } else if self.nr_active && self.neural_ms > 0. {
                    format!("Neural pass  ·  {:.1} ms", self.neural_ms)
                } else if self.rtx {
                    "RTX compatibility plugin".into()
                } else {
                    "Launch the RTX edition for DLSS.".into()
                },
            ],
        };
        if let Some(help) = hint {
            lines[2] = help.into();
        }
        for (i, line) in lines.iter().enumerate() {
            p.text(l, cy + i as f32 * 17. * s, 11.6 * s, i == 0, if i == 0 { teal } else { dim }, line);
        }
        let presets = match self.tab {
            1 => ["Sparse", "Reset", "Full"],
            2 => ["Clear", "Reset", "Radiant"],
            _ => ["Eco", "Reset", "Boost"],
        };
        let pw = (width - 12. * s) / 3.;
        for (j, name) in presets.iter().enumerate() {
            let mut t = self.tune;
            t.preset(self.tab, j);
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
            dock.press((262. * s, 180. * s));
            dock.drag = None;
            assert_eq!(dock.tune.0[FG], 4);
            dock.press((16. * s, 220. * s));
            dock.drag = None;
            assert_eq!(dock.tune.0[NR], 0);
            dock.press((16. * s, 395. * s));
            assert_eq!(dock.tune.0[SCALE], 70);
            dock.press((142. * s, 395. * s));
            assert_eq!(dock.tune, Tune::default());
        }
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
