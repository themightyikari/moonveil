//! Reef colonies share the scenery buffers. The extra index range can be
//! skipped in both render passes without rebuilding the tank or moving fish.
use super::*;

#[test]
fn garden_geometry_is_bounded_and_finite() {
    let scene = super::build(7);
    assert!(scene.floor_indices < scene.bare_indices);
    let added = &scene.idx[scene.bare_indices as usize..];
    assert!(!added.is_empty() && added.len() % 3 == 0);
    for index in added {
        let vertex = &scene.verts[*index as usize];
        assert!(vertex.col[3] >= PLATE);
        assert!(Vec3::from_array(vertex.pos).is_finite());
        assert!(Vec3::from_array(vertex.nrm).is_normalized());
    }
}

const PLATE: f32 = 4.0;
const FAN: f32 = 5.0;

// Scrolling Montipora. Each cup grows from a common base, with fluted
// growth rings and a fine, pale outer lip. Differentiate the actual surface
// so its folds catch light from the moving caustics.
fn cup(mb: &mut Mb, root: Vec3, size: f32, tilt: Quat, phase: f32, pigment: [f32; 3]) {
    const N: u32 = 80;
    const RINGS: u32 = 12;
    let point = |a: f32, t: f32| {
        let lobe = (a * 5.0 + phase).sin() * 0.084 + (a * 9.0 - phase).sin() * 0.048;
        let r = t * (1.0 + lobe + 0.021 * (17.0 * a + phase).sin());
        let y = 0.38 * t
            + 0.19 * t * t
            + t * t * (lobe * 1.4 + 0.035 * (a * 14.0 + t * 3.0).sin())
            + 0.014 * t * (31.0 * t + 4.0 * lobe).sin();
        Vec3::new(r * a.cos(), y, r * a.sin())
    };
    let start = mb.verts.len() as u32;
    for j in 0..=RINGS {
        let t = if j == RINGS {
            1.0
        } else {
            0.002 + 0.96 * j as f32 / (RINGS - 1) as f32
        };
        for i in 0..N {
            let a = TAU * i as f32 / N as f32;
            let n = (point(a + 0.006, t) - point(a - 0.006, t))
                .cross(point(a, t + 0.003) - point(a, t - 0.003))
                .normalize_or_zero();
            let tone =
                (0.22 + 0.78 * t.sqrt()) * (0.9 + 0.1 * (t * 39.0 + 0.7 * (a * 5.0).cos()).cos());
            let rim = if j == RINGS { 1.0 } else { 0.0 };
            let col = mix3(mul3(pigment, tone), hex(0xffdfaa), rim * 0.48);
            mb.v(
                root + tilt * point(a, t) * size,
                tilt * n,
                col,
                PLATE,
                [0.0, phase, 0.0, rim],
            );
            if j > 0 {
                let l = start + (j - 1) * N + i;
                let r = start + (j - 1) * N + (i + 1) % N;
                mb.quad(l, r, r + N, l + N);
            }
        }
    }
}

fn rosette(mb: &mut Mb, rng: &mut Rng, x: f32, z: f32, size: f32, color: u32) {
    let base = Vec3::new(x, floor_height(x, z) - 0.08, z);
    // A shaded foot anchors the inner shelves. Store soft contact occlusion
    // on sand vertices only, so it disappears along with the garden.
    for v in mb.verts.iter_mut().take_while(|v| v.col[3] == SAND) {
        let d2 = (v.pos[0] - x).powi(2) + (v.pos[2] - z).powi(2);
        v.sway[3] = v.sway[3].max((-d2 / (size * size * 0.88)).exp());
    }
    tube(
        mb,
        &[
            base - Vec3::Y * 0.18,
            base + Vec3::Y * size * 0.24,
            base + Vec3::Y * size * 0.62,
        ],
        &[size * 0.59, size * 0.44, size * 0.14],
        16,
        &|t| mul3(hex(color), 0.09 + t * 0.17),
        PLATE,
        &|_| [0.0; 4],
        true,
    );
    for i in 0..11 {
        let a = i as f32 * 2.4;
        let k = i as f32 / 11.0;
        let outward = Vec3::new(a.cos(), 0.0, a.sin());
        let root = base + size * (outward * (0.63 * (1.0 - k)) + Vec3::Y * k * 0.68);
        let tilt = Quat::from_axis_angle(outward.cross(Vec3::Y), rng.range(0.12, 0.61) * (1.0 - k))
            * Quat::from_rotation_x(0.12);
        cup(
            mb,
            root,
            size * rng.range(0.49, 0.8) * (1.0 - k * 0.4),
            tilt,
            a,
            mul3(hex(color), rng.range(0.72, 1.25)),
        );
    }
}

// A broad gorgonian silhouette with tapering, forked branchlets.
fn fork(
    mb: &mut Mb,
    rng: &mut Rng,
    p: Vec3,
    a: f32,
    len: f32,
    depth: u32,
    hue: [f32; 3],
    phase: f32,
    base_y: f32,
) {
    let bend = rng.sym() * 0.26;
    let step = |t: f32| {
        let theta = a + bend * t;
        p + Vec3::new(theta.sin(), theta.cos(), 0.18 * (a * 3.0 + phase).sin()) * len * t
    };
    let end = step(1.0);
    let thickness = 0.013 + 0.00120 * (depth * depth) as f32;
    let weight = |y: f32| (y - base_y).max(0.0) * 0.042;
    tube(
        mb,
        &[p, step(0.5), end],
        &[thickness * 1.21, thickness, thickness * 0.77],
        5,
        &|t| {
            mix3(
                mul3(hue, 0.26 + 0.135 * (6.0 - depth as f32)),
                hex(0xffce84),
                if depth == 0 { t * t * 0.94 } else { 0.0 },
            )
        },
        FAN,
        &|t| {
            [
                weight(lerp(p.y, end.y, t)),
                phase,
                0.65,
                if depth == 0 { t * t } else { 0.0 },
            ]
        },
        depth == 0,
    );
    if depth > 0 {
        for side in [-1.0, 1.0] {
            let angle = (a * 0.78 + bend * 0.4 + side * rng.range(0.23, 0.61)).clamp(-1.5, 1.5);
            let next = len * rng.range(0.66, 0.89);
            fork(mb, rng, end, angle, next, depth - 1, hue, phase, base_y);
        }
    }
}

pub(super) fn populate(mb: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x539de8);
    for (x, z, size, color) in [
        (-9.0, -3.9, 1.30, 0xff454d),
        (8.1, -4.5, 1.06, 0xff6744),
        (-5.3, -10.1, 0.88, 0xf37847),
        (5.0, -11.0, 0.76, 0xe23171),
        (-12.4, -6.3, 1.18, 0xffaa34),
        (11.7, -5.2, 1.26, 0xeb4fa9),
    ] {
        let root = Vec3::new(x, floor_height(x, z) - 0.08, z);
        let phase = rng.range(0.0, TAU);
        for i in -2..=2 {
            let len = size * rng.range(0.81, 1.08);
            fork(
                mb,
                &mut rng,
                root,
                i as f32 * 0.52,
                len,
                6,
                hex(color),
                phase,
                root.y,
            );
        }
    }
    for (x, z, s, c) in [
        (-8.5, -0.75, 1.42, 0xff5035),
        (-7.05, -0.22, 0.72, 0xff9b22),
        (-6.1, -1.8, 0.69, 0xe82765),
        (-9.6, -2.9, 1.33, 0xba4dcb),
        (-4.9, -6.0, 0.75, 0xff8035),
        (6.55, -0.92, 1.16, 0xe6448c),
        (8.65, -0.86, 1.55, 0xff6732),
        (5.18, -1.35, 0.65, 0xff9e21),
        (10.1, -2.7, 1.15, 0xf93c62),
        (2.75, -7.4, 0.63, 0xff5c35),
        (-1.65, -8.8, 0.72, 0xd74891),
    ] {
        rosette(mb, &mut rng, x, z, s, c);
        // Small asymmetric recruits break up the silhouettes of the big heads.
        if s > 0.9 {
            let mut buds = Rng::new(seed ^ x.to_bits() as u64);
            for i in 0..4 {
                let a = i as f32 * 1.52 + 0.4;
                let bx = x + a.cos() * s * 0.91;
                let bz = z + a.sin() * s * 0.78;
                let base = Vec3::new(bx, floor_height(bx, bz) - 0.045, bz);
                for _ in 0..4 {
                    let tilt = Quat::from_rotation_y(buds.range(0.0, TAU))
                        * Quat::from_rotation_z(buds.range(0.15, 0.68));
                    cup(
                        mb,
                        base,
                        s * buds.range(0.18, 0.43),
                        tilt,
                        buds.range(0.0, TAU),
                        mul3(hex(c), 0.56),
                    );
                }
            }
        }
    }
}
