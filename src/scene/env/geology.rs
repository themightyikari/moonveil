//! Broken bedding planes, jointed ledges and the rubble beneath them.
//! All material variation is baked at tank construction, with no extra draw calls.
use super::*;

// Ray intersection with a ring of uneven fracture planes. Keep the same
// joints from the foot to the crown, then weather the exposed edges.
fn joint_radius(dir: Vec3, planes: &[Vec3]) -> f32 {
    1.0 / planes.iter().fold(0.84_f32, |m, plane| m.max(plane.dot(dir)))
}

fn stratum(mb: &mut Mb, center: Vec3, axes: Vec3, tilt: Quat, seed: u32, sides: u32, layers: usize) {
    let mut rng = Rng::new(u64::from(seed) * 7919 + 47);
    let tone = rng.f32();
    let stone = mix3(hex(0x797264), hex(0x495364), tone);
    let offset = Vec3::new(rng.sym(), rng.sym(), rng.sym()) * 15.;
    let mut planes = [Vec3::ZERO; 8];
    for (i, n) in planes.iter_mut().enumerate() {
        let a = (i as f32 + rng.sym() * 0.28) * TAU / 8.;
        *n = Vec3::new(a.cos(), 0., a.sin()) / rng.range(0.74, 1.06);
    }
    // Local height, width, relative light. Undercuts darken just beneath
    // each shelf. Slabs step slightly in and out as softer layers erode.
    let mut rings = vec![(-1.02, 0.80, 0.57), (-0.50, 1.01, 0.76)];
    let mut width = 1.0_f32;
    for j in 1..layers {
        let k = (j as f32 + 0.2 * rng.sym()) / layers as f32;
        let h = -0.44 + 1.21 * k;
        let next = 1.01 - 0.16 * k + 0.10 * rng.sym();
        let recess = rng.range(0.05, 0.105);
        rings.extend([
            (h - 0.070, width, 0.99),
            (h - 0.023, width - 0.020, 1.09),
            (h, width.min(next) - recess, 0.70),
            (h + 0.042, next - 0.013, 0.84),
        ]);
        width = next;
    }
    rings.extend([
        (0.77, width, 0.98),
        (0.89, width * 0.90, 1.11),
        (0.95, width * 0.75, 1.09),
        (0.99, width * 0.49, 1.01),
        (1.0, width * 0.23, 1.03),
    ]);
    let begin = mb.verts.len() as u32;
    let joints = rng.range(0., TAU);
    let lean = Vec3::new(rng.sym() * 0.16, 0., rng.sym() * 0.12);
    let face = Vec3::new(joints.cos(), 0., joints.sin());
    for (h, w, shade) in rings.iter().copied() {
        for i in 0..sides {
            let a = i as f32 * TAU / sides as f32;
            let dir = Vec3::new(a.cos(), 0., a.sin());
            let p = dir * w;
            let q = p + Vec3::Y * h;
            let coarse = fbm3(q * 1.65 + offset, 2, seed) - 0.5;
            let chip = fbm3(q * 5.2 + offset, 2, seed + 73) - 0.5;
            // Break the silhouette through several beds along oblique joints.
            let split = (a * 2.5 + joints + h * 0.18).sin().abs();
            let seam = 1. - smoothstep(0., 0.28, split);
            let radius = joint_radius(dir, &planes) * (1. + 0.32 * coarse + 0.16 * chip - seam * 0.17);
            let mut local = p * radius + lean * h;
            let crown = smoothstep(0.53, 0.97, h);
            let broken = smoothstep(0.02, 0.62, p.dot(face) + coarse * 0.55);
            local.y = h + 0.11 * coarse + 0.032 * chip - crown * (0.23 * broken + 0.09 * seam * w);
            let color = mul3(stone, shade * (1. + 0.36 * chip + 0.24 * coarse - 0.24 * seam * w));
            mb.v(center + tilt * (local * axes), Vec3::ZERO, color, ROCK, [0.; 4]);
        }
    }
    let top = mb.v(center + tilt * ((Vec3::Y + lean) * axes), tilt * Vec3::Y, stone, ROCK, [0.; 4]);
    let bottom = mb.v(
        center - tilt * Vec3::Y * (1.05 * axes.y),
        tilt * -Vec3::Y,
        mul3(stone, 0.55),
        ROCK,
        [0.; 4],
    );
    let n = rings.len() as u32;
    // Differentiate the actual beveled surfaces, retaining the shadowed
    // underside normal where a ledge turns back against the cliff face.
    for j in 0..n {
        for i in 0..sides {
            let at = begin + j * sides + i;
            let next = begin + j * sides + (i + 1) % sides;
            let prev = begin + j * sides + (i + sides - 1) % sides;
            let above = if j + 1 == n { top } else { at + sides };
            let below = if j == 0 { bottom } else { at - sides };
            let pos = |k: u32| Vec3::from_array(mb.verts[k as usize].pos);
            let normal = (pos(above) - pos(below)).cross(pos(next) - pos(prev)).normalize_or_zero();
            mb.verts[at as usize].nrm = normal.to_array();
            if j == 0 {
                mb.tri(at, next, bottom);
            }
            if j + 1 == n {
                mb.tri(at, top, next);
            } else {
                mb.quad(at, above, next + sides, next);
            }
        }
    }
}

// Blocks detached at joints have planar shear faces. Intersect the radial
// mesh with oblique half spaces, then break the crest along one deep split.
fn fractured(mb: &mut Mb, center: Vec3, axes: Vec3, tilt: Quat, seed: u32, level: u32) {
    let mut rng = Rng::new(u64::from(seed) * 37 + 911);
    let (directions, faces) = icosphere(level);
    let stone = mix3(hex(0x817264), hex(0x414c58), rng.f32());
    let mut cuts = [Vec3::ZERO; 11];
    for (i, n) in cuts[..7].iter_mut().enumerate() {
        let a = (i as f32 + rng.sym() * 0.34) * TAU / 7.;
        *n = Vec3::new(a.cos(), rng.range(-0.27, 0.58), a.sin()) / rng.range(0.68, 1.02);
    }
    let drift = rng.sym() * 0.60;
    cuts[7] = Vec3::new(drift, 1., rng.sym() * 0.48) / rng.range(0.77, 0.99);
    cuts[8] = Vec3::new(-drift * 1.7, 0.93, rng.range(0.4, 0.92)) / rng.range(0.84, 1.13);
    cuts[9] = Vec3::new(-0.2, -1.15, 0.04);
    cuts[10] = Vec3::new(rng.sym(), 0.63, -0.76);
    let slit = Vec3::new(1., rng.sym() * 0.62, rng.sym() * 0.7).normalize();
    let fault = rng.sym() * 0.48;
    let origin = Vec3::new(rng.sym(), rng.sym(), rng.sym()) * 27.;
    let first = mb.verts.len() as u32;
    let points: Vec<_> = directions
        .into_iter()
        .map(|d| {
            let rock = fbm3(d * 1.74 + origin, 3, seed) - 0.5;
            let grain = fbm3(d * 5.9 + origin, 2, seed + 166) - 0.5;
            let line = (d.dot(slit) + fault + rock * 0.21).abs();
            let split = smoothstep(0.18, 0., line) * smoothstep(-0.5, 0.44, d.z + d.y);
            let radial = joint_radius(d, &cuts) * (1. + rock * 0.29 + grain * 0.13 - split * 0.27);
            let pos = center + tilt * (d * axes * radial);
            let light = (0.90 + 0.22 * d.y + 0.41 * grain + 0.19 * rock) * (1. - 0.47 * split);
            mb.v(pos, Vec3::ZERO, mul3(stone, light), ROCK, [0.; 4]);
            pos
        })
        .collect();
    for (i, n) in smooth_normals(&points, &faces, center).into_iter().enumerate() {
        mb.verts[first as usize + i].nrm = n.to_array();
    }
    for [a, b, c] in faces {
        mb.tri(first + a, first + b, first + c);
    }
}

pub(super) fn outcrop(mb: &mut Mb, center: Vec3, axes: Vec3, seed: u32) {
    let mut rng = Rng::new(u64::from(seed) * 163 + 7);
    let tilt = Quat::from_rotation_y(rng.range(-0.57, 0.57))
        * Quat::from_rotation_z(rng.range(0.07, 0.29) * if center.x < 0. { 1. } else { -1. })
        * Quat::from_rotation_x(rng.range(-0.16, 0.13));
    let far = center.z < -24.;
    let foreground = center.z > 0.;
    let axes = if center.x.abs() < 3. {
        axes * Vec3::new(0.83, 0.65, 0.88)
    } else {
        axes
    };
    if matches!(seed, 100 | 202 | 287 | 3471 | 3897) {
        stratum(mb, center, axes, tilt, seed, if far { 18 } else { 32 }, 3 + rng.below(2));
    } else {
        let fall = tilt * Quat::from_rotation_z(rng.sym() * if foreground { 0.16 } else { 0.40 });
        fractured(mb, center, axes, fall, seed, if far { 2 } else { 3 });
    }
    // Slipped adjoining fragments throw a broken shadow at the base of
    // the parent block instead of reading as a single rounded boulder.
    for side in [-1., 1.] {
        let p = center + tilt * (axes * Vec3::new(side * rng.range(0.40, 0.68), 0., rng.range(0.32, 0.68)));
        let size = axes * Vec3::new(rng.range(0.27, 0.60), rng.range(0.27, 0.83), rng.range(0.31, 0.56));
        let foot = Vec3::new(p.x, floor_height(p.x, p.z) + size.y * 0.26, p.z);
        let fall = tilt * Quat::from_rotation_z(side * rng.range(-0.61, 0.35)) * Quat::from_rotation_x(rng.sym() * 0.38);
        fractured(
            mb,
            foot,
            size,
            fall,
            seed + if side < 0. { 301 } else { 641 },
            if far { 1 } else { 2 },
        );
    }
}

pub(super) fn rubble(mb: &mut Mb, center: Vec3, axes: Vec3, seed: u32, level: u32) {
    let (dirs, faces) = icosphere(level);
    let mut rng = Rng::new(u64::from(seed) * 7163 + 41);
    let rot = Quat::from_rotation_y(rng.range(0., TAU)) * Quat::from_rotation_z(rng.sym() * 0.18);
    let stone = mix3(hex(0x524e45), hex(0x958979), rng.f32());
    let start = mb.verts.len() as u32;
    let cut = Vec3::new(rng.sym(), 0.56, rng.sym()).normalize();
    let pos: Vec<_> = dirs
        .iter()
        .map(|&d| {
            let edge = d.abs().max_element().max(0.80 * d.length()).max(1.26 * cut.dot(d));
            center + rot * (d * (rng.range(0.76, 0.93) / edge) * axes)
        })
        .collect();
    for (p, normal) in pos.iter().zip(smooth_normals(&pos, &faces, center)) {
        mb.v(*p, normal, mul3(stone, 0.84 + 0.19 * normal.y), ROCK, [0.; 4]);
    }
    for [a, b, c] in faces {
        mb.tri(start + a, start + b, start + c);
    }
}

pub(super) fn shelves(mb: &mut Mb, seed: u64) {
    // A broken, receding horseshoe. The centre stays open, with tall shoulders
    // behind the existing reef and progressively lower ledges towards the pass.
    let ridge = [
        (-26.0, -25.4, 5.8, 4.4, 3.8),
        (-20.6, -27.7, 5.4, 5.8, 3.9),
        (-14.2, -28.5, 4.7, 3.8, 3.0),
        (-11.1, -35.0, 5.0, 2.3, 3.7),
        (-19.5, -40.2, 5.1, 2.9, 3.8),
        (13.5, -34.5, 5.9, 2.6, 3.3),
        (19.0, -32.0, 6.6, 4.4, 3.8),
        (24.0, -26.8, 5.7, 4.8, 4.3),
        (28.7, -25.9, 4.3, 3.2, 3.2),
        (15.4, -25.2, 4.7, 3.1, 3.7),
        // Low foreground shelves stop short of the Montipora cups.
        (-9.60, 1.35, 2.26, 1.18, 1.04),
        (9.36, 1.53, 1.87, 1.06, 0.89),
        (-7.23, 1.23, 0.89, 0.54, 0.64),
        (7.22, 1.02, 1.00, 0.51, 0.57),
        (-7.8, -38., 3.7, 2.3, 2.7),
        (-3.9, -43., 2.45, 1.38, 2.),
        (7.4, -41.2, 4.8, 3.4, 3.1),
        (4.7, -38., 2.5, 2.5, 1.9),
        (2.9, -31., 2.8, 1.27, 1.5),
    ];
    for (i, (x, z, w, h, d)) in ridge.into_iter().enumerate() {
        let foot = Vec3::new(x, floor_height(x, z) + h * 0.27, z);
        outcrop(mb, foot, Vec3::new(w, h, d), 3400 + 71 * i as u32);
    }

    // Gravity sorts fragments at the toes of the ridges. A private seed
    // leaves all plant, sponge and coral placement in the tank unchanged.
    let mut rng = Rng::new(seed ^ 0x703f_9981);
    for (i, (x, z, spread)) in [
        (-7.8, -5.2, 1.7),
        (-10.8, -2.1, 1.6),
        (-6.8, 0.96, 1.72),
        (-9.0, -12.3, 2.4),
        (8.6, -6.1, 1.8),
        (9.8, -2.8, 1.42),
        (6.95, 0.83, 1.75),
        (8.4, -14.2, 2.4),
        (-3.4, -16.3, 2.0),
        (3.3, -14.0, 1.8),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..19 {
            let a = rng.range(0., TAU);
            let reach = rng.f32().sqrt();
            let x = x + spread * reach * a.cos();
            let z = z + spread * reach * a.sin() * 0.72;
            let r = rng.range(0.055, 0.38) * (1.2 - reach * 0.7);
            let shape = Vec3::new(rng.range(0.95, 1.7), rng.range(0.38, 0.79), 1.) * r;
            let center = Vec3::new(x, floor_height(x, z) + shape.y * 0.24, z);
            rubble(mb, center, shape, 7100 + 103 * i as u32 + j, u32::from(r > 0.21));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geology_budget_and_normals() {
        let scene = super::super::build(7);
        let stone: Vec<_> = scene.verts.iter().filter(|v| v.col[3] == ROCK).collect();
        let height = stone.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max);
        println!("Visible geology: {} vertices, tallest point {:.2}", stone.len(), height);
        assert!(stone.len() < 42_000);
        assert!(height < crate::scene::SURFACE_Y);
        for v in stone {
            assert!(Vec3::from_array(v.pos).is_finite());
            assert!(Vec3::from_array(v.nrm).is_normalized());
        }
    }
}
