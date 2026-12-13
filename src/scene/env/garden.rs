//! Reef-specific gardens share only their shelter volumes. All seven ranges
//! are baked once; raster, shadow and ray passes select one of them.
use super::*;
use crate::scene::Reef;
use std::ops::Range;
use Form::*;

const PLATE: f32 = 4.;
const FAN: f32 = 5.;
const POLYP: f32 = 14.;
const VASE: f32 = 15.;
const BRAIN: f32 = 16.;

#[derive(Clone, Copy)]
enum Form {
    Antler,
    Lace,
    Rose,
    Torch,
    Chimney,
    Chalice,
    Table,
    Plume,
    Dome,
}

#[derive(Clone, Copy)]
struct Colony {
    root: Vec3,
    size: f32,
    phase: f32,
    pigment: [f32; 3],
    tip: [f32; 3],
}
fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

impl Colony {
    fn shade(self, light: f32, edge: f32) -> [f32; 3] {
        mix3(mul3(self.pigment, light), self.tip, edge)
    }

    // Plate normals come from the actual folds. Flatten the growth axis and
    // grow upward corallites for Acropora, scroll it up for Montipora.
    fn plate(self, mb: &mut Mb, rng: &mut Rng, table: bool) {
        let (s, p) = (self.size, self.root);
        let h = if table { 1.54 } else { 0.68 };
        tube(
            mb,
            &[
                p - Vec3::Y * 0.18,
                p + Vec3::Y * s * h * 0.4,
                p + Vec3::Y * s * h,
            ],
            &[s * 0.42, s * 0.29, s * 0.14],
            12,
            &|t| self.shade(0.08 + 0.2 * t, 0.),
            PLATE,
            &|_| [0.; 4],
            true,
        );
        let count = match (table, self.size < 0.92) {
            (true, true) => 3,
            (true, false) => 4,
            (false, true) => 6,
            (false, false) => 9,
        };
        for i in 0..count {
            let k = i as f32 / (count - 1) as f32;
            let phase = self.phase + 2.4 * i as f32;
            let out = radial(phase);
            let lift = if table {
                0.44 + 1.10 * k
            } else {
                0.12 + 0.56 * k
            };
            let tilt = if table {
                rng.range(-0.15, 0.15)
            } else {
                rng.range(0.16, 0.71) * (1. - k)
            };
            let q = Quat::from_axis_angle(out.cross(Vec3::Y), tilt) * Quat::from_rotation_x(0.12);
            let base = p + s * (out * 0.16 * (1. - k) + Vec3::Y * lift);
            let r = s * if table {
                rng.range(0.74, 1.12) * (1.08 - k * 0.32)
            } else {
                rng.range(0.79, 1.14) * (1. - k * 0.45)
            };
            let point = |a: f32, t: f32| {
                let lobe = (a * 5. + phase).sin() * 0.11 + (a * 9. - phase).sin() * 0.05;
                let radius = t * (1. + lobe + 0.023 * (17. * a + phase).sin());
                let y = t * (0.44 + 0.23 * t + t * (lobe * 1.2 + 0.042 * (14. * a + 3. * t).sin()));
                base + q * (radial(a) * radius + Vec3::Y * y * if table { 0.21 } else { 1. }) * r
            };
            let n: u32 = if r < 0.58 {
                28
            } else if table {
                44
            } else {
                38
            };
            let start = mb.verts.len() as u32;
            for j in 0..=6 {
                let t = if j == 6 { 1. } else { 0.003 + 0.19 * j as f32 };
                for a in 0..n {
                    let theta = TAU * a as f32 / n as f32;
                    let normal = (point(theta + 0.01, t) - point(theta - 0.01, t))
                        .cross(point(theta, t + 0.004) - point(theta, t - 0.004))
                        .normalize();
                    let tone = (0.16 + 0.84 * t.sqrt())
                        * (0.87 + 0.13 * (t * 18. + 0.9 * (theta * 5.).cos()).cos());
                    let edge = if j == 6 { 1. } else { 0. };
                    mb.v(
                        point(theta, t),
                        normal,
                        self.shade(tone, 0.67 * edge),
                        PLATE,
                        [0., phase, 0., edge],
                    );
                    if j > 0 {
                        let l = start + (j - 1) * n + a;
                        let next = start + (j - 1) * n + (a + 1) % n;
                        mb.quad(l, next, next + n, l + n);
                    }
                }
            }
            if table {
                for j in 0..31 {
                    let a = phase + j as f32 * 2.4;
                    let root = point(a, rng.range(0.53, 0.99));
                    let bud = (Vec3::Y + radial(a) * 0.48) * s * rng.range(0.062, 0.158);
                    tube(
                        mb,
                        &[root - bud * 0.16, root + bud],
                        &[s * 0.046, s * 0.022],
                        4,
                        &|t| self.shade(0.73, t * 0.82),
                        FAN,
                        &|t| [0., phase, 0., t],
                        true,
                    );
                }
            }
        }
    }

    // Linked forks. Sway is continuous at each junction, measured relative
    // to the foot, so adjacent branches don't separate in a moving current.
    fn fork(self, mb: &mut Mb, rng: &mut Rng, p: Vec3, d: Vec3, len: f32, depth: u32, fan: bool) {
        let lateral = radial(self.phase.sin() * 0.34);
        let bend = if fan {
            lateral * rng.sym() * 0.17
        } else {
            radial(rng.range(0., TAU)) * 0.19
        };
        let end = p + (d + bend).normalize() * len;
        let mid = p + (d + bend * 0.48).normalize() * len * 0.5;
        let r = self.size
            * if fan {
                0.012 + 0.0017 * (depth * depth) as f32
            } else {
                0.027 + 0.019 * depth as f32
            };
        let tip = |t: f32| if depth == 0 { t * t } else { 0. };
        tube(
            mb,
            &[p, mid, end],
            &[r * 1.24, r, r * 0.72],
            5,
            &|t| self.shade((1.1 - 0.16 * depth as f32) + t * 0.13, tip(t) * 0.95),
            FAN,
            &|t| {
                [
                    if fan {
                        0.047 * (lerp(p.y, end.y, t) - self.root.y).max(0.)
                    } else {
                        0.
                    },
                    self.phase,
                    0.65,
                    tip(t),
                ]
            },
            depth == 0,
        );
        if depth == 0 {
            return;
        }
        for j in 0..(2 + (!fan && depth >= 2) as i32) {
            let spread = if fan {
                let side = if j == 0 { -1. } else { 1. };
                let tangent = (lateral * d.y - Vec3::Y * d.dot(lateral)).normalize();
                tangent * side * rng.range(0.34, 0.74) + Vec3::Y * 0.18
            } else {
                radial(j as f32 * 2.21 + rng.sym() * 0.9 + self.phase + depth as f32)
                    * rng.range(0.55, 1.19)
                    + Vec3::Y * 0.32
            };
            let next = (d + bend * 0.6 + spread).normalize();
            let distance = len * rng.range(0.63, 0.84);
            self.fork(mb, rng, end, next, distance, depth - 1, fan);
        }
    }

    fn branches(self, mb: &mut Mb, rng: &mut Rng, fan: bool) {
        let side = radial(self.phase.sin() * 0.34);
        for i in 0..if fan {
            5
        } else if self.size < 0.92 {
            4
        } else {
            6
        } {
            let a = (i as f32 - 2.) * 0.53;
            let d = if fan {
                (side * a.sin() + Vec3::Y * a.cos() + Vec3::Z * 0.12 * (self.phase + a * 4.).sin())
                    .normalize()
            } else {
                (Vec3::Y + radial(self.phase + i as f32 * 2.4) * rng.range(0., 1.29)).normalize()
            };
            let len = self.size * rng.range(0.77, 1.06) * if fan { 1. } else { 0.82 };
            let depth = if !fan {
                3
            } else if self.size < 0.99 {
                4
            } else {
                5
            };
            self.fork(mb, rng, self.root, d, len, depth, fan)
        }
    }

    // A plume grows from one flexible whip. Paired pinnules follow its
    // curvature and catch the light at alternating angles.
    fn plumes(self, mb: &mut Mb, rng: &mut Rng) {
        let s = self.size;
        for j in 0..if s < 0.92 { 4 } else { 6 } {
            let out = radial(self.phase + j as f32 * 2.4);
            let h = rng.range(1.3, 2.9) * s;
            let side = radial(self.phase.cos() * 0.65 + 0.42 * j as f32);
            let path = |t: f32| {
                self.root
                    + h * (Vec3::Y * t + out * (0.47 * t - 0.17 * t * t) + Vec3::X * 0.12 * t * t)
            };
            let sway = |t: f32| [0.18 * t, self.phase, 0.73, t.powi(8)];
            let points: [Vec3; 13] = std::array::from_fn(|i| path(i as f32 / 12.));
            let radii: [f32; 13] = std::array::from_fn(|i| s * (0.06 - i as f32 * 0.0037));
            tube(
                mb,
                &points,
                &radii,
                6,
                &|t| self.shade(0.22 + t * 0.79, t.powi(8)),
                FAN,
                &sway,
                true,
            );
            for i in 2..12 {
                for sign in [-1., 1.] {
                    let t = i as f32 / 12.;
                    let p = path(t);
                    let v = (side * sign + Vec3::Y * (0.3 + t))
                        * h
                        * (0.045 + 0.14 * (PI * t).sin())
                        * rng.range(0.68, 1.07);
                    tube(
                        mb,
                        &[p, p + v * 0.64, p + v + Vec3::Y * 0.056 * s],
                        &[s * 0.02, s * 0.043, s * 0.017],
                        5,
                        &|u| self.shade(0.43 + t * 0.57, u * u * 0.71),
                        POLYP,
                        &|u| [sway(t)[0] + 0.029 * u, self.phase, 0.73, u * u],
                        true,
                    );
                }
            }
        }
    }

    // Hollow calices with a rolled rim, radial ribs and recessed throat.
    // The same growth surface carries the tentacle crown in Moonveil.
    fn polyps(self, mb: &mut Mb, rng: &mut Rng, form: Form) {
        let s = self.size;
        let (count, width, height, flare) = match form {
            Torch => (if s < 0.95 { 5 } else { 7 }, 0.23, 1.42, 1.03),
            Chalice => (5, 0.36, 1.68, 1.42),
            _ => (if s < 0.92 { 7 } else { 11 }, 0.178, 2.16, 0.85),
        };
        for j in 0..count {
            let angle = self.phase + j as f32 * 2.4;
            let k = (j as f32 / count as f32).sqrt();
            let out = radial(angle);
            let h = s * height * (1. - k * 0.46) * rng.range(0.79, 1.24);
            let r = s * width * rng.range(0.8, 1.21);
            let foot = self.root + out * s * 0.28 * k;
            let tilt = Quat::from_axis_angle(Vec3::Y.cross(out), k * rng.range(0.3, 0.66))
                * Quat::from_rotation_x(0.16);
            let pos = |a: f32, v: f32, d: f32| {
                let ribs = (5. * a + angle + 0.67 * v).sin();
                let corrugation = (3. * a + angle * 0.6).sin();
                let ring = radial(a) * r * d * (1. + 0.097 * ribs + 0.034 * corrugation);
                let irregularity = r * v * v * (0.12 * ribs + 0.22 * corrugation);
                foot + tilt * (ring + Vec3::Y * (h * v + irregularity) + out * s * 0.13 * k * v * v)
            };
            let profile = [
                (-0.13, 0.58, 0.084, 0.),
                (0.24, 0.68, 0.24, 0.),
                (0.58, 0.81, 0.49, 0.),
                (0.84, 0.91 * flare, 0.78, 0.08),
                (0.96, 1.09 * flare, 1., 0.27),
                (1., 1.04 * flare, 1., 1.),
                (0.99, 0.86 * flare, 0.72, 0.46),
                (0.91, 0.73 * flare, 0.37, 0.05),
                (0.75, 0.25, 0.05, 0.),
                (0.72, 0.01, 0.01, 0.),
            ];
            let n = if matches!(form, Chalice) { 24 } else { 14 };
            let first = mb.verts.len() as u32;
            for (i, &(v, d, tone, edge)) in profile.iter().enumerate() {
                let prev = profile[i.saturating_sub(1)];
                let next = profile[(i + 1).min(profile.len() - 1)];
                for a in 0..n {
                    let theta = TAU * a as f32 / n as f32;
                    let tangent = pos(theta + 0.01, v, d) - pos(theta - 0.01, v, d);
                    let normal = (pos(theta, next.0, next.1) - pos(theta, prev.0, prev.1))
                        .cross(tangent)
                        .normalize();
                    mb.v(
                        pos(theta, v, d),
                        normal,
                        self.shade(tone, 0.73 * edge),
                        VASE,
                        [0., angle, 0., edge],
                    );
                    if i != 0 {
                        let l = first + (i as u32 - 1) * n + a;
                        let r = first + (i as u32 - 1) * n + (a + 1) % n;
                        mb.quad(l, l + n, r + n, r);
                    }
                }
            }
            if matches!(form, Torch) {
                let arms = if s < 0.95 { 9 } else { 12 };
                for i in 0..arms {
                    let a = angle + TAU * i as f32 / arms as f32;
                    let p = pos(a, 0.97, 0.94);
                    let limb = tilt
                        * (Vec3::Y * rng.range(0.72, 1.52) + radial(a) * rng.range(0.79, 1.34))
                        * r;
                    let curl = tilt * (radial(a + 0.55) * r * 0.48 - Vec3::Y * r * 0.33);
                    let path = |t: f32| p + limb * t + curl * t * t;
                    tube(
                        mb,
                        &[path(0.), path(0.37), path(0.73), path(0.91), path(1.)],
                        &[r * 0.122, r * 0.137, r * 0.086, r * 0.168, r * 0.112],
                        5,
                        &|t| self.shade(0.63 + 0.54 * t, smoothstep(0.55, 1., t)),
                        POLYP,
                        &|t| {
                            [
                                0.38 * t * t * s,
                                angle + a * 0.25,
                                1.22,
                                smoothstep(0.54, 0.91, t),
                            ]
                        },
                        true,
                    )
                }
            }
        }
    }

    // Broad, encrusting foot where a colony meets the sand. Follow the
    // local sediment slope instead of cutting the attachment off flat.
    fn holdfast(self, mb: &mut Mb, wide: bool) {
        let up = floor_normal(self.root.x, self.root.z);
        let base = self.root + Vec3::Y * 0.069;
        let width = self.size * if wide { 0.64 } else { 0.45 };
        let start = mb.verts.len() as u32;
        let n = 16;
        for (i, (r, y)) in [(1., -0.12), (0.84, 0.11), (0.54, 0.2), (0.04, 0.29)]
            .into_iter()
            .enumerate()
        {
            for j in 0..n {
                let a = j as f32 * TAU / n as f32;
                let out = radial(a);
                let fold =
                    0.77 + 0.18 * (3. * a + self.phase).cos() + 0.16 * (5. * a - self.phase).sin();
                let dir = out - Vec3::Y * (out.dot(up) / up.y);
                let p = base + (dir * r + Vec3::Y * y) * fold * width;
                let normal = (out * (r * r) + up * (1. - r * r)).normalize();
                mb.v(
                    p,
                    normal,
                    self.shade(0.025 + i as f32 * 0.073 * fold, 0.),
                    BRAIN,
                    [0., self.phase, 0., 0.],
                );
                if i > 0 {
                    let l = start + (i as u32 - 1) * n + j;
                    let r = start + (i as u32 - 1) * n + (j + 1) % n;
                    mb.quad(l, l + n, r + n, r);
                }
            }
        }
    }

    // The brain coral mesh follows winding valleys, so the darker grooves
    // stay sharp under the changing light even at a low triangle count.
    fn mound(self, mb: &mut Mb, rng: &mut Rng) {
        for j in 0..if self.size < 0.86 { 2 } else { 3 } {
            let (radius, offset) = if j == 0 {
                (1., Vec3::ZERO)
            } else {
                (
                    rng.range(0.31, 0.58),
                    radial(self.phase + j as f32 * 2.3) * 0.86,
                )
            };
            let center = self.root + self.size * (offset + Vec3::Y * 0.16);
            let phase = rng.range(0., TAU);
            let (rings, n) = if j == 0 { (17, 60) } else { (9, 32) };
            let point = |x: f32, y: f32| {
                let theta = x * TAU / n as f32;
                let bend = (theta * 3. + phase).cos();
                let wave = 0.44 * (theta * 5. + phase).sin() + 0.65 * bend;
                let t = y / rings as f32;
                let lat = lerp(-0.58, PI * 0.5 - 0.003, t) + 0.14 * wave * (PI * t).sin();
                let a = theta + 0.18 * (lat * 6. + phase + 0.58 * wave).sin();
                let d = radial(a) * lat.cos() + Vec3::Y * lat.sin();
                let seam = (x * PI * 0.5).sin().abs();
                let ridge = lerp(
                    0.24 + 0.76 * seam + 0.21 * bend,
                    0.65,
                    smoothstep(0.84, 1., t),
                );
                let p = center
                    + d * Vec3::new(1., 0.74, 0.89) * radius * self.size * (0.97 + 0.072 * ridge);
                (p, ridge)
            };
            let start = mb.verts.len() as u32;
            for i in 0..=rings {
                for b in 0..n {
                    let (x, y) = (b as f32, i as f32);
                    let (p, ridge) = point(x, y);
                    let normal = if i == rings {
                        Vec3::Y
                    } else {
                        (point(x, y + 0.05).0 - point(x, y - 0.05).0)
                            .cross(point(x + 0.1, y).0 - point(x - 0.1, y).0)
                            .normalize()
                    };
                    let color = self.shade(0.12 + 0.81 * ridge, 0.19 * ridge);
                    mb.v(p, normal, color, BRAIN, [0., phase, 0., ridge * 0.44]);
                    if i > 0 {
                        let l = start + (i - 1) * n + b;
                        let r = start + (i - 1) * n + (b + 1) % n;
                        mb.quad(l, l + n, r + n, r);
                    }
                }
            }
        }
    }

    fn grow(self, mb: &mut Mb, rng: &mut Rng, form: Form) {
        if !matches!(form, Dome) {
            self.holdfast(mb, !matches!(form, Antler | Lace | Plume));
        }
        match form {
            Antler | Lace => self.branches(mb, rng, matches!(form, Lace)),
            Table | Rose => self.plate(mb, rng, matches!(form, Table)),
            Torch | Chimney | Chalice => self.polyps(mb, rng, form),
            Plume => self.plumes(mb, rng),
            Dome => self.mound(mb, rng),
        }
    }
}

// First five colonies are full-height shelters, the next three are low
// shelters and the final pair are the old sponge collision volumes. These
// are also used by the cleaner and fish hiding AI, independently of color.
const REFUGES: [(f32, f32, f32); 10] = [
    (-6.9, -4.3, 0.85),
    (5.6, -8.2, 0.7),
    (11., -4.4, 0.75),
    (-11.5, -3.6, 0.65),
    (-1.2, -11.5, 0.8),
    (6.6, -5.4, 0.95),
    (-4.3, -9.8, 0.75),
    (13.5, -3.6, 0.6),
    (9.9, -5.2, 1.),
    (-9.3, -8.8, 1.),
];

pub(super) fn refuges(obstacles: &mut Vec<Obstacle>) {
    for (i, (x, z, s)) in REFUGES.into_iter().enumerate() {
        let (h, r) = match i {
            0..=4 => (1.2 * s - 0.1, 1.5 * s),
            5..=7 => (s * 0.1, 1.05 * s),
            _ => (0.9, 1.1),
        };
        obstacles.push(Obstacle {
            pos: Vec3::new(x, floor_height(x, z) + h, z),
            r,
            coral: i < 8,
        });
    }
}

struct Bed {
    forms: [Form; 10],
    colors: [u32; 5],
    tip: u32,
    // The terraces behind the foreground and the front edge alternate
    // distinct silhouettes. Each reef has its own negative space.
    sides: [Form; 4],
    front: [Form; 5],
    drift: f32,
}

fn habitat(reef: Reef) -> Bed {
    match reef {
        Reef::Lagoon => Bed {
            forms: [
                Antler, Antler, Antler, Lace, Antler, Dome, Rose, Dome, Chalice, Antler,
            ],
            colors: [0xff7057, 0xffb449, 0xf15581, 0x37ceb1, 0xf99f75],
            tip: 0xffefb6,
            sides: [Antler, Lace, Antler, Rose],
            front: [Rose, Dome, Antler, Rose, Chalice],
            drift: -0.34,
        },
        Reef::Ember => Bed {
            forms: [
                Lace, Chimney, Antler, Lace, Antler, Rose, Dome, Rose, Chimney, Chimney,
            ],
            colors: [0xe83329, 0xff7830, 0xd12b51, 0xfda52c, 0xb8262f],
            tip: 0xffd47a,
            sides: [Lace, Lace, Antler, Chimney],
            front: [Chimney, Rose, Chimney, Antler, Dome],
            drift: 0.51,
        },
        Reef::Moonveil => Bed {
            forms: [
                Torch, Lace, Torch, Lace, Torch, Rose, Rose, Dome, Plume, Torch,
            ],
            colors: [0x7893ff, 0xb966eb, 0x28c5e1, 0xe767be, 0x7362cd],
            tip: 0x84fffb,
            sides: [Lace, Torch, Lace, Plume],
            front: [Rose, Torch, Rose, Torch, Chalice],
            drift: -0.08,
        },
        Reef::Abyss => Bed {
            forms: [
                Plume, Chimney, Chimney, Plume, Chimney, Torch, Dome, Torch, Chimney, Plume,
            ],
            colors: [0x206ba9, 0x24889b, 0x4d54cc, 0x713cc9, 0x129ccb],
            tip: 0x5dfff9,
            sides: [Chimney, Plume, Chimney, Plume],
            front: [Plume, Chimney, Torch, Chimney, Dome],
            drift: 0.64,
        },
        Reef::Pacific => Bed {
            forms: [
                Table, Antler, Table, Antler, Table, Dome, Rose, Dome, Antler, Table,
            ],
            colors: [0xef8473, 0xefa24b, 0xf35682, 0xf4a9ad, 0xe67846],
            tip: 0xffefe0,
            sides: [Table, Antler, Table, Table],
            front: [Table, Dome, Antler, Rose, Antler],
            drift: -0.42,
        },
        Reef::Kelp => Bed {
            forms: [
                Plume, Plume, Chalice, Plume, Plume, Dome, Dome, Dome, Chalice, Plume,
            ],
            colors: [0xebb64a, 0xf4d191, 0xb6bc4c, 0xff7f47, 0x989b37],
            tip: 0xffefbf,
            sides: [Plume, Chalice, Plume, Dome],
            front: [Dome, Plume, Chalice, Dome, Plume],
            drift: 0.21,
        },
        Reef::Ruins => Bed {
            forms: [
                Chalice, Antler, Lace, Chalice, Chalice, Rose, Dome, Dome, Lace, Chalice,
            ],
            colors: [0xeb7551, 0xc55743, 0x70c6a4, 0xd29758, 0x4ba993],
            tip: 0xffdc9c,
            sides: [Lace, Chalice, Lace, Chalice],
            front: [Chalice, Dome, Chalice, Rose, Lace],
            drift: -0.26,
        },
    }
}

pub(super) fn populate(mb: &mut Mb, seed: u64) -> [Range<u32>; 7] {
    // Baked occlusion belongs only to the common footprints, never to
    // the offset colonies whose silhouettes differ between gardens.
    for v in mb.verts.iter_mut().filter(|v| v.col[3] == SAND) {
        for (x, z, s) in REFUGES {
            let d2 = (x - v.pos[0]).powi(2) + (z - v.pos[2]).powi(2);
            if d2 < 5. * s * s {
                v.sway[3] = v.sway[3].max((-d2 / (0.79 * s * s)).exp());
            }
        }
    }
    Reef::ALL.map(|reef| {
        let bed = habitat(reef);
        let mut rng = Rng::new(seed ^ (0x539de8 + reef as u64 * 77551));
        let start = mb.idx.len() as u32;
        let mut plant = |x: f32, z: f32, s: f32, form: Form, i: usize| {
            let phase = rng.range(0., TAU);
            let root = Vec3::new(x, floor_height(x, z) - 0.075, z);
            let c = bed.colors[(i + reef as usize) % bed.colors.len()];
            let pigment = mul3(hex(c), rng.range(0.79, 1.14));
            Colony {
                root,
                size: s,
                phase,
                pigment,
                tip: hex(bed.tip),
            }
            .grow(mb, &mut rng, form);
        };
        for (i, (x, z, s)) in REFUGES.into_iter().enumerate() {
            plant(x, z, s * if i < 5 { 1.18 } else { 1. }, bed.forms[i], i);
        }
        for (i, (x, z, s)) in [
            (-9.2, -3.7, 1.52),
            (8.1, -4.5, 1.24),
            (11.88, -5.42, 1.28),
            (-12.68, -5.48, 1.26),
            (-5.38, -9.1, 0.84),
            (4.83, -11.24, 0.83),
        ]
        .into_iter()
        .enumerate()
        {
            plant(
                x + bed.drift,
                z + bed.drift * x.signum(),
                s,
                bed.sides[i % 4],
                2 * i + 3,
            );
        }
        for (i, (x, z, s)) in [
            (-8.42, -0.98, 1.26),
            (-6.94, -0.36, 0.65),
            (-6.02, -1.85, 0.75),
            (-9.87, -2.49, 0.97),
            (-4.92, -5.97, 0.65),
            (6.55, -1.14, 0.87),
            (8.68, -0.93, 1.33),
            (5.24, -1.71, 0.53),
            (10.02, -2.65, 1.03),
            (2.75, -7.43, 0.54),
            (-1.91, -8.48, 0.47),
        ]
        .into_iter()
        .enumerate()
        {
            let d = bed.drift * (i as f32 * 1.91).cos();
            let form = bed.front[(i + (i / 5) * 3) % 5];
            plant(x + d, z - d * 0.72, s, form, 3 * i + 1);
        }
        start..mb.idx.len() as u32
    })
}

#[test]
fn garden_geometry_is_bounded_and_finite() {
    let scene = super::build(7);
    assert!(
        scene.floor_indices < scene.static_indices && scene.static_indices < scene.bare_indices
    );
    let mut next = scene.bare_indices;
    let mut counts = std::collections::HashSet::new();
    let mut first_vertex = scene.idx[..next as usize].iter().max().copied().unwrap() + 1;
    let start = first_vertex;
    for (reef, range) in Reef::ALL.into_iter().zip(&scene.gardens) {
        assert_eq!(range.start, next);
        let ids = &scene.idx[range.start as usize..range.end as usize];
        assert_eq!(ids.len() % 3, 0);
        assert!(counts.insert(ids.len()));
        assert_eq!(ids.iter().min().copied(), Some(first_vertex));
        let end = ids.iter().max().unwrap() + 1;
        let vertices = &scene.verts[first_vertex as usize..end as usize];
        eprintln!(
            "{reef:?}: {} vertices / {} triangles",
            vertices.len(),
            ids.len() / 3
        );
        assert!(vertices.len() < 86_000 && ids.len() / 3 < 140_000);
        for v in vertices {
            assert!(matches!(v.col[3], PLATE | FAN | POLYP | VASE | BRAIN));
            assert!(Vec3::from(v.pos).is_finite() && Vec3::from(v.nrm).is_normalized());
            assert!((0.0..=1.0).contains(&v.sway[3]));
        }
        for (x, z, s) in REFUGES {
            assert!(vertices
                .iter()
                .any(|v| (v.pos[0] - x).abs() < s && (v.pos[2] - z).abs() < s));
        }
        next = range.end;
        first_vertex = end;
    }
    assert_eq!(next as usize, scene.idx.len());
    assert_eq!(first_vertex as usize, scene.verts.len());
    let bytes = (first_vertex - start) as usize * std::mem::size_of::<SceneVertex>()
        + (next - scene.bare_indices) as usize * 4;
    eprintln!("All gardens: {} KiB", bytes / 1024);
    assert!(bytes < 36 * 1024 * 1024);
}
