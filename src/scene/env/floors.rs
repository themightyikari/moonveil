//! The same indexed triangles feed color, motion, previews and ray queries.
//! Relief stays close to the shared root heights by the garden and diverges
//! across the open shelf. Switching reefs selects an existing index range.
use super::*;
use crate::scene::Reef;
use std::ops::Range;

const COLS: usize = 171;
const ROWS: usize = 151;
pub const SURFACE: u32 = ((COLS - 1) * (ROWS - 1) * 6) as u32;

// Resolve the actual triangle under a prop, including the jitter and coarse
// distant triangulation. Paint soft occlusion into this reef only at load.
#[derive(Clone, Copy)]
pub(super) struct Bed {
    vertex: usize,
    index: usize,
}
impl Bed {
    pub(super) fn anchor(self, mb: &mut Mb, x: f32, z: f32, r: f32) -> (Vec3, Vec3) {
        let grid = &mut mb.verts[self.vertex..self.vertex + COLS * ROWS];
        let j = (0..ROWS)
            .find(|&j| grid[j * COLS].pos[2] >= z)
            .unwrap_or(ROWS - 1);
        let i = grid[j * COLS..(j + 1) * COLS].partition_point(|v| v.pos[0] < x);
        let mut hit = None;
        // A row or column can move by up to 15% of the nominal stride.
        for row in j.saturating_sub(2)..=(j + 1).min(ROWS - 2) {
            for col in i.saturating_sub(2)..=(i + 1).min(COLS - 2) {
                let k = self.index + 6 * (row * (COLS - 1) + col);
                for tri in mb.idx[k..k + 6].chunks_exact(3) {
                    let point = |a: usize| Vec3::from(grid[tri[a] as usize - self.vertex].pos);
                    let a = point(0);
                    let b = point(1) - a;
                    let c = point(2) - a;
                    let d = Vec3::new(x, 0., z) - a;
                    let n = b.cross(c);
                    let u = d.cross(c).y / n.y;
                    let v = b.cross(d).y / n.y;
                    if u.min(v) >= -0.00001 && u + v <= 1.00001 {
                        hit = Some((a + b * u + c * v, n.normalize()));
                    }
                }
            }
        }
        if r > 0.065 {
            let kernel = 0.06 + 1.6 * r;
            let extent = (kernel / 0.27).ceil() as usize + 1;
            for row in j.saturating_sub(extent)..=(j + extent).min(ROWS - 1) {
                for col in i.saturating_sub(extent)..=(i + extent).min(COLS - 1) {
                    let p = &mut grid[row * COLS + col];
                    let d2 = (p.pos[0] - x).powi(2) + (p.pos[2] - z).powi(2);
                    if d2 < kernel * kernel {
                        let occlusion =
                            0.67 * (r * 5.).min(1.) * (1. - d2 / (kernel * kernel)).powi(2);
                        p.sway[1] = p.sway[1].max(occlusion);
                    }
                }
            }
        }
        hit.expect("scatter must remain within the bed")
    }
}

fn profile(reef: Reef, x: f32, z: f32, base: f32) -> f32 {
    let seed = 703 + 71 * reef as u32;
    let shelf = smoothstep(12., 29., -z);
    let a = fbm2(x * 0.091 + z * 0.039, z * 0.105 - x * 0.042, 3, seed) - 0.5;
    let b = fbm2(x * 0.19 - z * 0.075, z * 0.155 + x * 0.08, 3, seed + 71) - 0.5;
    let valley = (x + 1.4 * (z * 0.21).sin() + 1.8 * a).abs();
    let channel = smoothstep(12., 4., valley) * smoothstep(7., 21., -z);
    let swell = match reef {
        Reef::Lagoon => 1.14 * a + 0.48 * (z * 0.78 + x * 0.23 + 3.8 * a).sin() + 0.14 * b,
        Reef::Ember => 1.7 * a + 0.92 * b + 0.57 * (x * 0.62 + z * 0.24 + 3.6 * b).cos().abs(),
        Reef::Moonveil => 1.26 * a + 0.51 * (z * 0.59 - x * 0.37 + 3.1 * a).cos() - 0.45 * b,
        Reef::Abyss => 2.6 * a + 0.93 * b + 0.8 * smoothstep(0.1, 0.4, b),
        Reef::Pacific => 0.82 * a + 0.25 * b + 0.42 * (x * 0.47 + z * 0.42 + 2.3 * a).sin(),
        Reef::Kelp => 1.34 * a + 0.74 * b + 0.34 * (x * 0.94 - z * 0.23 + 3.4 * b).sin(),
        Reef::Ruins => 1.25 * a + 0.62 * b + 0.36 * (z * 0.94 + x * 0.31 + 2.1 * a).sin(),
    };
    let cut = match reef {
        Reef::Abyss => 4.75,
        Reef::Ember => 1.14,
        Reef::Kelp => 0.5,
        Reef::Moonveil => 0.65,
        _ => 0.0,
    };
    base + swell * (0.042 + 1.18 * shelf) - cut * channel
}

fn palette(reef: Reef) -> [u32; 4] {
    match reef {
        Reef::Lagoon => [0xf4d59e, 0xb5b893, 0xe7b375, 0xffefd0],
        Reef::Ember => [0x633936, 0x33292e, 0x372633, 0xbd6440],
        Reef::Moonveil => [0x8691bc, 0x51477a, 0x584583, 0x8accdb],
        Reef::Abyss => [0x293b58, 0x192039, 0x1a1b32, 0x4c7087],
        Reef::Pacific => [0xf2ded2, 0xcaa499, 0xbb7668, 0xffebd8],
        Reef::Kelp => [0x8a773d, 0x455237, 0x373932, 0xb8a55f],
        Reef::Ruins => [0xb6a479, 0x779787, 0x526963, 0xdbbc86],
    }
}

fn grid(mb: &mut Mb, reef: Reef, points: &[[f32; 3]], cols: usize) {
    let [p, q, _, _] = palette(reef);
    let start = mb.verts.len() as u32;
    for &[x, y, z] in points {
        let m = fbm2(
            0.17 * x + z * 0.056,
            0.16 * z - x * 0.058,
            3,
            927 + reef as u32,
        );
        let tint = mix3(hex(p), hex(q), smoothstep(0.20, 0.77, m));
        mb.v(
            Vec3::new(x, profile(reef, x, z, y), z),
            Vec3::ZERO,
            tint,
            SAND,
            [0.; 4],
        );
    }
    // Offset the samples, vary the diagonals and accumulate area-weighted
    // normals to prevent regular facets at shallow angles.
    for j in 1..points.len() / cols {
        for i in 1..cols {
            let c = start + (j * cols + i) as u32;
            let a = c - cols as u32 - 1;
            let b = a + 1;
            let d = c - 1;
            let tris = if hash2(i as i32, j as i32, 944) < 0.5 {
                [[a, d, c], [a, c, b]]
            } else {
                [[a, d, b], [b, d, c]]
            };
            for [u, v, w] in tris {
                let pos = |idx: u32| Vec3::from(mb.verts[idx as usize].pos);
                let n = (pos(v) - pos(u)).cross(pos(w) - pos(u));
                for id in [u, v, w] {
                    let r = &mut mb.verts[id as usize].nrm;
                    *r = (Vec3::from(*r) + n).to_array();
                }
                mb.tri(u, v, w);
            }
        }
    }
    for vertex in &mut mb.verts[start as usize..] {
        vertex.nrm = Vec3::from(vertex.nrm).normalize().to_array();
    }
}

// Tilted, partly buried shingle. Narrow blades of shale, lava clasts,
// broken limestone and wave-rounded cobbles share a low-cost ring mesh.
fn clast(bed: Bed, mb: &mut Mb, rng: &mut Rng, reef: Reef, x: f32, z: f32, r: f32, theta: f32) {
    let [_, _, dark, light] = palette(reef);
    let (sides, rise, depth, cap) = match reef {
        Reef::Lagoon => (8, 0.43, 0.72, 0.51),
        Reef::Ember => (6, 0.85, 0.83, 0.73),
        Reef::Moonveil => (7, 0.49, 0.38, 0.43),
        Reef::Abyss => (5, 1.07, 0.76, 0.67),
        Reef::Pacific => (9, 0.26, 0.61, 0.68),
        Reef::Kelp => (9, 0.54, 0.82, 0.49),
        Reef::Ruins => (4, 0.31, 0.71, 0.88),
    };
    let (anchor, up) = bed.anchor(mb, x, z, r);
    let origin = anchor - up * r * 0.066;
    let h = r * rise * rng.range(0.52, 1.17);
    let tint = mix3(hex(dark), hex(light), rng.f32().powf(1.7));
    let tilt = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Y, up))
        * Mat3::from_rotation_y(theta)
        * Mat3::from_rotation_x(rng.sym() * 0.16)
        * Mat3::from_rotation_z(rng.sym() * 0.14);
    let start = mb.verts.len() as u32;
    let top = mb.v(
        origin + tilt * Vec3::Y * h,
        tilt * Vec3::Y,
        tint,
        17.,
        [0.; 4],
    );
    for i in 0..sides {
        let a = (i as f32 + 0.5) * TAU / sides as f32;
        let dir = Vec3::new(a.cos(), 0., depth * a.sin());
        let reach = r * rng.range(0.74, 1.17);
        for (width, level, lit, up) in [
            (0.89, -1.28, 0.13, 0.08),
            (1., 0.21, 0.36, 0.34),
            (cap, 0.78, 0.85, 1.29),
        ] {
            let pos = dir * (width * reach) + Vec3::Y * (h * level + r * rng.sym() * 0.044);
            let n = (dir + Vec3::Y * up).normalize();
            mb.v(
                origin + tilt * pos,
                tilt * n,
                mul3(tint, lit * rng.range(0.84, 1.09)),
                17.,
                [0.; 4],
            );
        }
    }
    for i in 0..sides {
        let a = start + 1 + i * 3;
        let b = start + 1 + ((i + 1) % sides) * 3;
        mb.quad(a, a + 1, b + 1, b);
        mb.quad(a + 1, a + 2, b + 2, b + 1);
        mb.tri(a + 2, top, b + 2);
    }
}

fn scatter(bed: Bed, mb: &mut Mb, reef: Reef, seed: u64) {
    let mut rng = Rng::new(seed ^ (0x89a4 + reef as u64 * 179));
    let density = [27, 52, 34, 47, 23, 52, 38][reef as usize];
    // Leave a path through the middle. Strand lines collect in trailing
    // arcs along the two sides, with a few fragments crossing the path.
    for i in 0..density {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let cx = side * rng.range(1.1, 10.2);
        let cz = rng.range(-9.8, 2.6);
        let yaw = rng.range(-0.65, 0.65);
        let size = rng.range(0.07, 0.30);
        for j in 0..11 {
            let u = rng.sym();
            let x = cx + u * 1.42;
            let z = cz + u * yaw + 0.32 * u * u + rng.sym() * 0.28;
            let r = if j == 0 {
                size
            } else {
                size * rng.range(0.12, 0.66)
            };
            let angle = yaw + rng.sym() * 0.57;
            clast(bed, mb, &mut rng, reef, x, z, r, angle);
        }
    }
    // Receding gravel bars break up old rock intersections and provide scale.
    for _ in 0..36 {
        let cx = rng.range(-19., 19.);
        let cz = rng.range(-44., -16.);
        for j in 0..9 {
            let x = cx + rng.sym() * 2.85;
            let z = cz + rng.sym() * 1.32;
            let r = rng.range(0.19, 1.05) / (1. + 0.24 * j as f32);
            let yaw = rng.range(-0.74, 0.74);
            clast(bed, mb, &mut rng, reef, x, z, r, yaw);
        }
    }
    if reef == Reef::Ruins {
        // A discontinuous line of fallen paving stones, mostly under silt.
        for i in 0..19 {
            let x = -3.8 + 0.43 * i as f32 + rng.sym() * 0.33;
            let z = -1.2 - 0.31 * i as f32 + rng.sym() * 0.23;
            let r = rng.range(0.28, 0.71);
            let yaw = 1.24 + rng.sym() * 0.32;
            clast(bed, mb, &mut rng, reef, x, z, r, yaw);
        }
    }
}

pub(super) fn build(mb: &mut Mb, seed: u64) -> [Range<u32>; 7] {
    // A denser near field keeps the contact edge of small objects intact.
    let mut points = Vec::new();
    for j in 0..ROWS as i32 {
        for i in 0..COLS {
            let u = i as f32 - 85. + 0.15 * (hash2(i as i32, j, 73) * 2. - 1.);
            let v = j as f32 - 105. + 0.15 * (hash2(i as i32, j, 97) * 2. - 1.);
            let x = u * 0.274 + u.signum() * (u.abs() - 45.).max(0.).powi(2) * 0.021;
            let z = v * 0.285 + v.signum() * (v.abs() - 43.).max(0.).powi(2) * 0.011;
            points.push([x, floor_height(x, z), z]);
        }
    }
    Reef::ALL.map(|reef| {
        let start = mb.idx.len() as u32;
        let bed = Bed {
            vertex: mb.verts.len(),
            index: mb.idx.len(),
        };
        grid(mb, reef, &points, COLS);
        debug_assert_eq!(mb.idx.len() as u32 - start, SURFACE);
        scatter(bed, mb, reef, seed);
        for v in &mut mb.verts[bed.vertex..bed.vertex + COLS * ROWS] {
            // The second sway component is temporary storage during scatter.
            let shade = 1. - v.sway[1];
            for c in &mut v.col[..3] {
                *c *= shade;
            }
            v.sway[1] = 0.;
        }
        if matches!(
            reef,
            Reef::Lagoon | Reef::Pacific | Reef::Moonveil | Reef::Ruins
        ) {
            bed::shells(bed, mb, seed + reef as u64 * 73);
        }
        start..mb.idx.len() as u32
    })
}

#[test]
fn every_reef_has_a_closed_finite_draw_range() {
    let mut mb = Mb {
        verts: Vec::new(),
        idx: Vec::new(),
    };
    let beds = build(&mut mb, 7);
    let mut last = 0;
    let mut prev_end = 0;
    let mut signatures = std::collections::HashSet::new();
    for range in beds {
        assert_eq!(range.start, last);
        last = range.end;
        assert!(range.len() < 330_000 && range.len() % 3 == 0);
        let ids = &mb.idx[range.start as usize..range.end as usize];
        let first = *ids.iter().min().unwrap() as usize;
        let end = *ids.iter().max().unwrap() as usize + 1;
        assert_eq!(first, prev_end);
        prev_end = end;
        assert!(ids[..SURFACE as usize]
            .iter()
            .all(|&i| mb.verts[i as usize].col[3] == SAND));
        let vertices = &mb.verts[first..end];
        assert!(vertices
            .iter()
            .all(|v| Vec3::from(v.pos).is_finite() && Vec3::from(v.nrm).is_normalized()));
        let v = &vertices[171 * 39 + 85];
        assert!(signatures.insert((v.pos[1].to_bits(), v.col[0].to_bits())));
    }
    assert_eq!(last as usize, mb.idx.len());
}
