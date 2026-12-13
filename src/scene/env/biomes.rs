//! Location-specific scenery. One resident mesh lets the dock switch
//! between habitats without a rebuild or touching the simulation.
use super::*;
use crate::scene::Reef;

const CLIFF: f32 = 9.;
const STONE: f32 = 10.;
const SCHOOL: f32 = 11.;
const TIP: f32 = 12.;
const FROND: f32 = 13.;

pub(super) fn build(mb: &mut Mb, seed: u64) {
    for reef in Reef::ALL {
        let first = mb.verts.len();
        let mut rng = Rng::new(seed ^ (0x52ca6 + reef as u64 * 93887));
        match reef {
            Reef::Lagoon => {
                // A tide-cut limestone bridge across the western channel.
                arch(mb, &mut rng, -9.8, -17.7, 5.2, 8.9, 1.27);
                ridge(mb, &mut rng, 1., -19., 9.4, 3.4, 7, 0.61);
                ridge(mb, &mut rng, -1., -32., 15., 4.8, 5, 0.69);
            }
            Reef::Ember => {
                // Split volcanic walls with a narrow opening to the setting sun.
                ridge(mb, &mut rng, -1., -19., 8.1, 3.8, 9, 1.02);
                ridge(mb, &mut rng, 1., -20., 6.6, 4.2, 10, 1.20);
                arch(mb, &mut rng, 5.3, -24.3, 4.2, 7.6, 1.26);
                vents(mb, &mut rng, -11.2, -10.9, true);
                vents(mb, &mut rng, 9.9, -11.9, true);
            }
            Reef::Moonveil => {
                arch(mb, &mut rng, 9.9, -19.6, 5.3, 9.8, 1.44);
                arch(mb, &mut rng, -13.2, -27.4, 4.6, 8.1, 1.5);
                ridge(mb, &mut rng, -1., -17.2, 12.8, 3.7, 6, 0.82);
                ridge(mb, &mut rng, 1., -24.0, 17.2, 5.0, 5, 0.65);
            }
            Reef::Abyss => {
                ridge(mb, &mut rng, -1., -17., 7.2, 3.3, 9, 1.22);
                ridge(mb, &mut rng, 1., -21., 8.1, 3.2, 9, 1.07);
                for (x, z) in [(-9.7, -10.0), (8.5, -11.), (-5.5, -16.), (3.8, -19.), (11.4, -14.3)] {
                    vents(mb, &mut rng, x, z, false);
                }
            }
            Reef::Pacific => {
                // A shallow sandy pass between two flat-topped coral bommies.
                ridge(mb, &mut rng, -1., -18.5, 10.8, 4., 6, 0.47);
                ridge(mb, &mut rng, 1., -20., 13., 4.3, 6, 0.52);
                arch(mb, &mut rng, 12.2, -22.7, 5.2, 7.55, 1.12);
                for (x, z) in [(-8.7, -10.), (-10.4, -12.5), (9.9, -11.), (6.7, -12.)] {
                    tables(mb, &mut rng, x, z);
                }
            }
            Reef::Kelp => {
                ridge(mb, &mut rng, 1., -22., 11., 4.7, 5, 0.68);
                ridge(mb, &mut rng, -1., -25., 15., 4.3, 5, 0.76);
                forest(mb, &mut rng);
            }
            Reef::Ruins => city(mb, &mut rng),
        }
        for v in &mut mb.verts[first..] {
            v.sway[3] = -10.0 - reef as u8 as f32;
        }
    }
    schools(mb, seed);
}

fn block(mb: &mut Mb, x: Vec3, r: Vec3, rng: &mut Rng) {
    let start = mb.verts.len();
    geology::rubble(mb, x, r, rng.range(0., 1_000_000.) as u32, 1);
    for v in &mut mb.verts[start..] {
        v.col[3] = CLIFF;
    }
}

// A fractured cross-section with a persistent set of joints runs through
// the entire stack. Horizontal faults offset some strata independently.
fn crag(mb: &mut Mb, rng: &mut Rng, x: f32, z: f32, h: f32, r: f32) {
    const N: u32 = 9;
    let y = floor_height(x, z) - 0.6;
    let max_h = h.min(6.62 - y);
    let base = mb.verts.len() as u32;
    let color = mix3(hex(0x35515b), hex(0x968579), rng.f32());
    let tilt = rng.sym() * 0.15;
    let phase = rng.f32() * TAU;
    let bevel = rng.range(0.39, 0.84);
    for (j, f) in [0., 0.20, 0.33, 0.36, 0.59, 0.67, 0.73, 0.86, 0.975, 1.0]
        .into_iter()
        .enumerate()
    {
        let fault = if j == 3 || j == 5 { 0.80 } else { 1. };
        let scale = if j == 9 { 0.015 } else { lerp(1.2, bevel, f) * fault };
        for k in 0..N {
            let a = k as f32 / N as f32 * TAU + phase;
            let dir = Vec3::new(a.cos(), 0., a.sin());
            let w = r * scale * (1. + 0.15 * (a * 3. + phase).sin() + 0.09 * rng.sym());
            let p = Vec3::new(x + tilt * f * max_h, y + f * max_h + 0.19 * rng.sym(), z) + dir * w;
            let slope = match j {
                9 => 10.,
                8 => 0.78,
                2 | 4 | 7 => 0.44,
                3 | 6 => -0.21,
                _ => 0.08,
            };
            let n = (dir + Vec3::Y * (slope + 0.15 * rng.sym())).normalize();
            mb.v(p, n, mul3(color, (0.59 + 0.55 * f) * fault), CLIFF, [0.; 4]);
            if j > 0 {
                let b = base + j as u32 * N;
                let (a, c) = (b + k, b + (k + 1) % N);
                mb.quad(a - N, a, c, c - N);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn ridge(mb: &mut Mb, rng: &mut Rng, side: f32, z: f32, start: f32, step: f32, count: usize, height: f32) {
    for j in 0..count {
        let x = side * (start + step * 0.68 * j as f32 + rng.sym() * 0.7);
        let zz = z - j as f32 * 2.37 + rng.sym() * 1.5;
        let h = (rng.range(7.5, 12.9) * height).min(12.3);
        let radius = rng.range(0.54, 0.97) * step;
        crag(mb, rng, x, zz, h, radius);
        crag(mb, rng, x - side * radius * 0.57, zz + radius * 0.82, h * 0.72, radius * 0.57);
        if j % 3 == 2 {
            crag(mb, rng, x * 0.67, zz - 15., h * 0.86, radius * 0.84);
        }
    }
}

// The bore follows a leaning elliptical arc. Repeated joint directions
// keep the underside concave, with broken slabs standing proud of the lip.
fn arch(mb: &mut Mb, rng: &mut Rng, x: f32, z: f32, width: f32, height: f32, r: f32) {
    let y = floor_height(x, z) - 0.42;
    let crown = height.min(5.1 - y);
    let base = mb.verts.len() as u32;
    let center = |a: f32| {
        Vec3::new(
            x - width * a.cos() + 0.54 * a.sin(),
            y + crown * a.sin() + 0.36 * (3. * a + 0.4).sin(),
            z + 1.41 * a.cos(),
        )
    };
    let mut last = 1.;
    const SIDES: u32 = 11;
    for i in 0..=33 {
        let a = i as f32 / 33. * PI;
        let foot = a.cos().abs().powi(4);
        let arm = Vec3::new(-crown * a.cos(), width * a.sin(), 0.).normalize();
        let bent = center(a);
        let turn = 0.22 * (5. * a).sin();
        let layer = 0.78 + 0.21 * (a * 5.14).cos() + 0.37 * rng.f32();
        let size = r * (layer + 0.69 * foot);
        for k in 0..SIDES {
            let q = TAU * k as f32 / SIDES as f32 + turn;
            let dir = arm * q.cos() + Vec3::Z * q.sin();
            let w = (1.0 + 0.1 * (q * 3. + 0.53).sin() + 0.11 * rng.sym()) * size;
            let p = bent + dir * w;
            let n = (dir + (center(a - 0.05) - center(a + 0.05)) * (size - last) * 0.82).normalize();
            let color = mix3(hex(0x354454), hex(0x88746b), rng.range(0.37, 0.71));
            mb.v(p, n, mul3(color, 0.77 + 0.32 * n.y), CLIFF, [0.; 4]);
            if i > 0 {
                let row = base + i * SIDES;
                let (a, b) = (row + k, row + (k + 1) % SIDES);
                mb.quad(a - SIDES, a, b, b - SIDES);
            }
        }
        last = size;
    }
    for _ in 0..45 {
        let a = rng.range(0.07, PI - 0.07);
        let u = rng.range(0.27, 1.);
        let offset = Vec3::new(-a.cos(), 0.77 * a.sin(), 0.76 + rng.sym() * 0.41) * r;
        block(
            mb,
            center(a) + offset * u,
            Vec3::new(r * 0.83, r * 0.52, r * 0.71) * rng.range(0.4, 1.2),
            rng,
        );
    }
    for side in [-1., 1.] {
        crag(mb, rng, x + side * (width + 1.62 * r), z + 0.4, crown * 0.87, 2.04 * r);
    }
}

fn vents(mb: &mut Mb, rng: &mut Rng, x: f32, z: f32, hot: bool) {
    let glow = hex(if hot { 0xff5621 } else { 0x163c61 });
    for i in 0..10 {
        let center = Vec3::new(x + rng.sym() * 1.93, floor_height(x, z) - 0.42, z + rng.sym() * 0.73);
        let h = if i == 0 { 7.50 } else { rng.range(2.35, 6.86) };
        let r = h * rng.range(0.035, 0.080);
        let slope = Vec3::new(rng.sym() * 0.41, h, rng.sym() * 0.25);
        let path = [
            center,
            center + slope * 0.44,
            center + slope * 0.72,
            center + slope * 0.87,
            center + slope,
        ];
        tube(
            mb,
            &path,
            &[r * 2.51, r * 1.42, r * 0.89, r * 1.21, r * 0.54],
            9,
            &|t| mix3(hex(0x212431), hex(0x626375), t * 0.57),
            CLIFF,
            &|_| [0.; 4],
            true,
        );
        let end = center + slope;
        tube(
            mb,
            &[end - slope * 0.036, end + slope * 0.006, end + slope * 0.009],
            &[r * 0.64, r * 0.55, r * 0.36],
            8,
            &|t| mul3(glow, 0.023 + 0.88 * t * t),
            TIP,
            &|_| [0.; 4],
            false,
        );
        if hot {
            continue;
        }
        for j in 0..8 {
            let a = j as f32 * 0.785;
            let dir = Vec3::new(a.cos(), 0., a.sin());
            let petal = rng.range(0.27, 0.81);
            let base = end + dir * (0.40 * r);
            let points = [
                base,
                base + (Vec3::Y * 0.46 + dir * 0.09) * petal,
                base + (dir * 0.42 + Vec3::Y) * petal,
                base + (dir * 0.76 + Vec3::Y * (1.17 + 0.21 * a.sin())) * petal,
            ];
            tube(
                mb,
                &points,
                &[0.010, 0.018, 0.032, 0.009],
                4,
                &|t| mix3(hex(0x161e51), hex(0x54f0c9), t * t),
                TIP,
                &|t| [0.08 * t, a, 0.43, 0.],
                true,
            );
        }
    }
}

// Flat, scalloped Acropora tables. Tighter ridges at the rim, with a
// separate pedestal so the side silhouette stays flat under the light.
fn tables(mb: &mut Mb, rng: &mut Rng, x: f32, z: f32) {
    const N: u32 = 29;
    for i in 0..11 {
        let a = i as f32 * 2.4;
        let size = rng.range(0.96, 1.90);
        let root = Vec3::new(x + 1.32 * a.cos(), floor_height(x, z) - 0.45, z + 1.24 * a.sin());
        let h = 2.38 + i as f32 * 0.21 + rng.sym() * 0.12;
        let center = root + Vec3::Y * h;
        let color = mix3(hex(0xc74730), hex(0xf1b254), rng.f32());
        tube(
            mb,
            &[root, center - Vec3::Y * 0.47, center],
            &[size * 0.44, size * 0.31, size * 0.19],
            7,
            &|t| mul3(color, 0.19 + 0.28 * t),
            CORAL,
            &|_| [0.; 4],
            false,
        );
        let tilt = Quat::from_rotation_x(0.07 + rng.sym() * 0.20) * Quat::from_rotation_z(rng.sym() * 0.13);
        let start = mb.verts.len() as u32;
        for (j, (r, y)) in [
            (0.12, -0.19),
            (0.76, -0.084),
            (0.954, 0.019),
            (1., 0.083),
            (0.75, 0.040),
            (0.015, 0.),
        ]
        .into_iter()
        .enumerate()
        {
            for k in 0..N {
                let az = k as f32 / N as f32 * TAU;
                let lobes = 0.092 * (az * 5. + a).sin() + 0.061 * (az * 9. - a).sin() + 0.043 * (az * 13. + 1.25 * a).cos();
                let dir = Vec3::new(az.cos(), 0., az.sin());
                let radial = dir * r;
                let p = center + tilt * (radial * (1. + lobes) + Vec3::Y * (y + lobes * 0.31 * r)) * size;
                let n = tilt * (dir * 0.55 + Vec3::Y * (j as f32 - 2.45)).normalize();
                let tint = if j == 3 {
                    mix3(color, hex(0xffdfa7), 0.77)
                } else {
                    mul3(color, 0.31 + 0.14 * j as f32 + 0.13 * rng.f32())
                };
                mb.v(p, n, tint, 4., [0.; 4]);
                if j > 0 {
                    let row = start + j as u32 * N;
                    let (a, b) = (row + k, row + (k + 1) % N);
                    mb.quad(a - N, a, b, b - N);
                }
            }
        }
    }
}

// One branching stipe carries many buoyant ribbon blades. Give each blade
// a different twist, but match the sway and phase at every attachment.
fn forest(mb: &mut Mb, rng: &mut Rng) {
    for k in 0..78 {
        let side = if k % 2 == 0 { 1. } else { -1. };
        let z = if k < 24 {
            rng.range(-11., -2.)
        } else {
            rng.range(-31., -12.5)
        };
        let x =
            side * (if k < 24 {
                rng.range(0.385, 0.62)
            } else {
                rng.range(0.069, 0.66)
            }) * (16. - z);
        let base = Vec3::new(x, floor_height(x, z) - 0.46, z);
        let height = rng.range(8.1, 13.4);
        let phase = rng.range(0., TAU);
        let rate = rng.range(0.26, 0.44);
        let bend = rng.range(-1.1, 1.8);
        let stalk = |t: f32| {
            base + Vec3::new(
                t * t * bend + 0.31 * (phase + 5. * t).sin(),
                t * height,
                0.49 * (phase + 4. * t).cos(),
            )
        };
        let path: Vec<_> = (0..=16).map(|i| stalk(i as f32 / 16.)).collect();
        let sw = |t: f32| [t * t * 1.07, phase, rate, 0.];
        let pigment = mix3(hex(0x547333), hex(0xc4a735), rng.f32());
        tube(
            mb,
            &path,
            &[0.053; 17],
            5,
            &|t| mul3(pigment, 0.45 + t * 0.50),
            FROND,
            &sw,
            false,
        );
        for j in 2..=16 {
            let t = j as f32 / 16.;
            let start = stalk(t);
            let theta = phase + 2.39 * j as f32;
            let dir = Vec3::new(theta.cos(), 0., theta.sin());
            let len = rng.range(0.94, 2.14);
            let width = rng.range(0.19, 0.48);
            let twist = rng.range(-1.6, 1.6);
            let index = mb.verts.len() as u32;
            for m in 0..=6 {
                let f = m as f32 / 6.;
                let sin = (f * PI).sin();
                let point = start + dir * (len * f * (1.16 - 0.42 * f)) + Vec3::Y * (0.43 * f * f + 0.29 * sin) * len;
                let axis = (dir * (1.16 - 0.84 * f) + Vec3::Y * (0.86 * f + 0.91 * (f * PI).cos())).normalize();
                let edge = Quat::from_axis_angle(axis, theta + twist * f) * dir.cross(Vec3::Y);
                let n = axis.cross(edge);
                let radius = (0.06 + sin.max(0.).sqrt()) * width * 0.5;
                for sign in [-1., 1.] {
                    let color = mul3(pigment, 0.53 + 0.31 * t + 0.27 * f + 0.1 * sign);
                    mb.v(
                        point + edge * sign * radius,
                        n,
                        color,
                        FROND,
                        [t * t * 1.07 + 0.29 * f, phase, rate, 0.],
                    );
                }
                if m > 0 {
                    let b = index + m * 2;
                    mb.quad(b - 2, b - 1, b + 1, b);
                }
            }
        }
    }
}

fn course(mb: &mut Mb, xf: Mat4, p: Vec3, half: Vec3, tint: [f32; 3]) {
    for (a, b, n) in [
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::X, Vec3::Y, Vec3::Z),
    ] {
        for sign in [-1., 1.] {
            let start = mb.verts.len() as u32;
            let normal = xf.transform_vector3(n * sign).normalize();
            for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let q = p + half * (n * sign + a * u * sign + b * v);
                mb.v(xf.transform_point3(q), normal, tint, STONE, [0.; 4]);
            }
            mb.quad(start, start + 1, start + 2, start + 3);
        }
    }
}

fn column(mb: &mut Mb, xf: Mat4, h: f32, r: f32, broken: bool) {
    let ivory = hex(0xd0b88a);
    let dark = hex(0xa69979);
    let plinth = Vec3::new(1.58 * r, 0.34 * r, 1.58 * r);
    course(mb, xf, Vec3::Y * plinth.y, plinth, dark);
    let profile = [
        (1.46 * r, 0.57 * r),
        (1.38 * r, 1.07 * r),
        (1.06 * r, 1.22 * r),
        (0.94 * r, 1.55 * r),
        (r, 1.67 * r),
        (0.87 * r, h - 0.78 * r),
        (1.12 * r, h - 0.68 * r),
        (1.43 * r, h - 0.49 * r),
        (1.45 * r, h),
    ];
    let count = if broken { 6 } else { profile.len() };
    let first = mb.verts.len();
    lathe(
        mb,
        &profile[..count],
        xf,
        &|v, u| mul3(ivory, 0.78 + 0.19 * v + 0.14 * (u * 12.).cos()),
        STONE,
    );
    let origin = xf.transform_point3(Vec3::ZERO);
    let axis = xf.transform_vector3(Vec3::Y).normalize();
    for (i, v) in mb.verts[first..].iter_mut().enumerate() {
        let p = Vec3::from_array(v.pos);
        let dx = p - origin;
        let radial = dx - axis * dx.dot(axis);
        let flute = if i % 2 == 0 { -0.085 } else { 0.045 };
        let breakage = if broken && i / 24 == count - 1 {
            (i as f32 * 0.825).sin() * r * 0.75
        } else {
            0.
        };
        v.pos = (p + flute * radial + axis * breakage).to_array();
        let n = Vec3::from_array(v.nrm);
        v.nrm = (n + flute * 2.1 * axis.cross(n)).normalize().to_array();
    }
    if !broken {
        course(mb, xf, Vec3::Y * (h + 0.18 * r), plinth, ivory);
    }
}

fn temple(mb: &mut Mb, xf: Mat4, scale: f32) {
    let xf = xf * Mat4::from_scale(Vec3::splat(scale));
    let stone = hex(0xb4a481);
    let limestone = hex(0xd7c39a);
    let dark = hex(0x775d47);
    for i in 0..4 {
        let t = i as f32;
        course(
            mb,
            xf,
            Vec3::Y * (t * 0.29),
            Vec3::new(7.91 - 0.35 * t, 0.139, 3.8 - 0.33 * t),
            mul3(stone, 0.81 + 0.08 * t),
        );
    }
    for i in 0..7 {
        let x = 2.02 * (i as f32 - 3.);
        let pillar = Mat4::from_translation(Vec3::new(x, 1., 2.0));
        column(mb, xf * pillar, 5.43, 0.40, false);
        if i % 2 == 0 {
            column(mb, xf * Mat4::from_translation(Vec3::new(x, 1., -1.94)), 5.43, 0.40, false);
        }
    }
    for side in [-1., 1.] {
        course(mb, xf, Vec3::new(3.77 * side, 3.7, -1.17), Vec3::new(2.47, 2.75, 0.53), dark);
    }
    for (height, r, w, c) in [
        (6.65, 0.18, 6.82, limestone),
        (7., 0.19, 6.66, stone),
        (7.29, 0.12, 7.06, limestone),
    ] {
        course(mb, xf, Vec3::Y * height, Vec3::new(w, r, 2.77), c);
    }
    for i in -12..=12 {
        course(
            mb,
            xf,
            Vec3::new(i as f32 * 0.51, 6.98, 2.81),
            Vec3::new(0.101, 0.15, 0.098),
            limestone,
        );
    }
    let k = mb.verts.len() as u32;
    for p in [
        Vec3::new(-6.85, 7.34, 2.45),
        Vec3::new(6.85, 7.34, 2.45),
        Vec3::new(0., 9.43, 2.45),
    ] {
        mb.v(
            xf.transform_point3(p),
            xf.transform_vector3(Vec3::Z).normalize(),
            dark,
            STONE,
            [0.; 4],
        );
    }
    mb.tri(k, k + 1, k + 2);
    for side in [-1., 1.] {
        let roof = xf * Mat4::from_translation(Vec3::new(side * 3.49, 8.37, 0.)) * Mat4::from_rotation_z(-side * 0.299);
        course(mb, roof, Vec3::ZERO, Vec3::new(3.78, 0.18, 2.82), limestone);
    }
    // A weathered sun disc survives in the triangular pediment.
    let face = xf * Mat4::from_translation(Vec3::new(0., 8.11, 2.54)) * Mat4::from_rotation_x(PI * 0.5);
    lathe(
        mb,
        &[(0.61, 0.), (0.58, 0.12), (0.45, 0.16), (0.41, 0.08), (0., 0.13)],
        face,
        &|_, _| hex(0xd69442),
        STONE,
    );
}

fn city(mb: &mut Mb, rng: &mut Rng) {
    temple(
        mb,
        Mat4::from_translation(Vec3::new(2.6, -4.0, -22.6)) * Mat4::from_rotation_y(-0.24) * Mat4::from_rotation_z(0.045),
        1.03,
    );
    temple(
        mb,
        Mat4::from_translation(Vec3::new(-12.4, -2.2, -32.)) * Mat4::from_rotation_y(0.28) * Mat4::from_rotation_z(-0.06),
        0.87,
    );
    for (x, z, h, r, angle) in [
        (-11.5, -12., 9.75, 0.68, 0.12),
        (-8.8, -12.6, 7.74, 0.59, -0.04),
        (-6.94, -13.8, 5.3, 0.55, -0.13),
        (11.0, -11., 10.1, 0.77, -0.13),
        (8.6, -11., 6.82, 0.62, 0.26),
        (13.6, -13., 8.52, 0.54, 0.08),
        (-6.7, -6., 4.8, 0.62, -1.43),
        (5.2, -12., 5.7, 0.59, 1.71),
    ] {
        let xf = Mat4::from_translation(Vec3::new(x, floor_height(x, z) + 0.09, z)) * Mat4::from_rotation_z(angle);
        column(mb, xf, h, r, true);
    }
    for _ in 0..29 {
        let x = rng.sym() * 12.8;
        let z = rng.range(-14., -6.6);
        let xf = Mat4::from_translation(Vec3::new(x, floor_height(x, z) + 0.15, z))
            * Mat4::from_rotation_y(rng.sym() * 1.3)
            * Mat4::from_rotation_z(rng.sym() * 0.44);
        course(mb, xf, Vec3::ZERO, Vec3::new(rng.range(0.4, 1.5), 0.37, 0.54), hex(0xa99775));
    }
}

fn schools(mb: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0xa119);
    for group in [0., 1.] {
        for _ in 0..61 {
            let seed = rng.f32();
            let lane = rng.sym() * 6.92;
            let center = Vec3::new(
                lane,
                2.30 + 1.38 * group + rng.sym() * (1.03 - 0.096 * lane.abs()) - lane * 0.11,
                -24.2 - rng.f32() * 6.5,
            );
            let size = rng.range(0.39, 0.98);
            let base = mb.verts.len() as u32;
            for (x, y) in [
                (0.50, 0.),
                (0.04, 0.14),
                (-0.42, 0.),
                (0.04, -0.11),
                (-0.69, 0.17),
                (-0.64, -0.16),
                (-0.51, 0.),
            ] {
                let p = center + Vec3::new(x, y, 0.) * size;
                mb.v(
                    p,
                    Vec3::Z,
                    mul3(hex(0x38515f), 0.68 + y * 2.2),
                    SCHOOL,
                    [seed, group, if x < -0.43 { size } else { 0. }, 0.],
                );
            }
            mb.quad(base, base + 1, base + 2, base + 3);
            mb.tri(base + 2, base + 4, base + 6);
            mb.tri(base + 2, base + 6, base + 5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_reef_has_separate_finite_geometry() {
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        assert!(m.verts.len() < 130_000, "geometry budget: {}", m.verts.len());
        assert!(m
            .verts
            .iter()
            .all(|v| Vec3::from(v.pos).is_finite() && Vec3::from(v.nrm).is_normalized()));
        for reef in Reef::ALL {
            let tag = -10. - reef as u8 as f32;
            assert!(m.verts.iter().filter(|v| v.sway[3] == tag).count() > 250);
            assert_eq!(Reef::parse(reef.name()), Some(reef));
        }
        for tri in m.idx.chunks_exact(3) {
            let first = m.verts[tri[0] as usize].sway[3];
            assert!(tri.iter().all(|&i| m.verts[i as usize].sway[3] == first));
        }
    }
}
