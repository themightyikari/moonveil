//! Sunken two-masted coaster. The lower hull is buried on the slope.
//! Lines, yardarms and openings read at the scale of the far channel.
use super::*;

pub(super) fn build(mb: &mut Mb) {
    const WOOD: f32 = 8.;
    let xf = Mat4::from_translation(Vec3::new(-1.25, -2.45, -28.0))
        * Mat4::from_rotation_y(-0.37)
        * Mat4::from_rotation_z(-0.125)
        * Mat4::from_rotation_x(0.29);
    let pt = |x, y, z| xf.transform_point3(Vec3::new(x, y, z));
    let timber = hex(0x986047);
    let copper = hex(0x408782);
    let iron = hex(0x44373a);
    let mut rng = Rng::new(345782);
    let mut board = |p: [Vec3; 4], color: [f32; 3]| {
        let n = (p[2] - p[0]).cross(p[3] - p[1]).try_normalize().unwrap_or(Vec3::Y);
        let k = mb.verts.len() as u32;
        for a in p {
            mb.v(a, n, color, WOOD, [0.; 4]);
        }
        mb.quad(k, k + 1, k + 2, k + 3);
    };
    // Curved planks fastened to the frames. The bow rises to a narrow stem.
    let hull = |s: f32, h: f32, side: f32| {
        let beam = (1. - s.powi(4)).max(0.).sqrt() * (0.65 + 0.57 * h) * (0.88 - 0.12 * s);
        pt(s * (4.75 + 0.86 * h), h * 2.15 - 1.45 + 0.54 * s.powi(4), side * beam)
    };
    for side in [-1., 1.] {
        for i in 0..24 {
            let s = i as f32 / 12. - 1.;
            let e = s + 1. / 12.;
            for j in 0..9 {
                let h = j as f32 / 9.;
                if (i == 14 || i == 15) && j > 4 || j == 8 && (i == 6 || i == 19) || j == 7 && i % 3 == 0 {
                    continue;
                }
                let hi = h + 0.106;
                let tint = mix3(timber, copper, 0.68 * (1. - h) + 0.22 * rng.f32());
                board(
                    [hull(s, h, side), hull(e, h, side), hull(e, hi, side), hull(s, hi, side)],
                    mul3(tint, rng.range(0.61, 1.2)),
                );
            }
            if i != 14 && i != 15 {
                board(
                    [hull(s, 0.96, side), hull(e, 0.96, side), hull(e, 0.96, 0.), hull(s, 0.96, 0.)],
                    timber,
                );
            }
        }
    }
    for (a, b, y, top) in [(-4.47, -1.52, 0.62, 1.29), (-4.24, -2.02, 1.29, 1.93)] {
        for side in [-0.66, 0.66] {
            for (lo, hi) in [(y, top - 0.33), (top - 0.08, top)] {
                board([pt(a, lo, side), pt(b, lo, side), pt(b, hi, side), pt(a, hi, side)], copper);
            }
        }
        board([pt(a, top, -0.73), pt(b, top, -0.73), pt(b, top, 0.73), pt(a, top, 0.73)], iron);
    }
    let mut spar = |p: Vec3, q: Vec3, r: f32, c: [f32; 3]| tube(mb, &[p, q], &[r, r * 0.85], 6, &|_| c, WOOD, &|_| [0.; 4], true);
    for side in [-1., 1.] {
        for i in 1..24 {
            let s = i as f32 / 12. - 1.;
            let h = if (13..17).contains(&i) { rng.range(0.83, 1.18) } else { 1.10 };
            spar(hull(s, 0.16, side), hull(s, h, side), 0.044, iron);
            if !(13..17).contains(&i) {
                spar(hull(s, h, side), hull(s + 1. / 12., h, side), 0.038, copper);
            }
        }
        for i in 0..5 {
            let x = -4.22 + 0.55 * i as f32;
            spar(pt(x, 0.66, 0.67 * side), pt(x, 1.96, 0.67 * side), 0.055, iron);
        }
    }
    let mast = pt(-0.75, 5.94, 0.);
    spar(pt(-0.4, 0., 0.), mast, 0.124, timber);
    spar(pt(2.16, 0., 0.), pt(3.25, 3.23, 0.), 0.093, timber);
    spar(pt(4.12, 0.69, 0.), pt(6.78, 1.92, 0.), 0.088, timber);
    for (h, w, k) in [(4.52, 1.99, -0.23), (5.42, 1.11, 0.08)] {
        spar(pt(-0.70 - w, h - k, 0.51), pt(-0.70 + w, h + k, -0.51), 0.077, copper);
    }
    for (x, y, slack) in [(-4.29, 1.95, 0.26), (-2., 0.93, 0.12), (2., 0.81, 0.26), (5.65, 1.63, 0.57)] {
        let end = pt(x, y, 0.35);
        let mut prev = mast;
        for j in 1..=7 {
            let u = j as f32 / 7.;
            let next = mast.lerp(end, u) - Vec3::Y * (slack * (PI * u).sin());
            spar(prev, next, 0.028, iron);
            prev = next;
        }
    }
}

#[test]
fn hull_and_spars_have_valid_normals_behind_the_swim_lanes() {
    let mut mb=Mb {verts:Vec::new(),idx:Vec::new()};
    build(&mut mb);
    for v in &mb.verts {
        assert!(v.pos[2] < -20. && v.pos[1] < crate::scene::SURFACE_Y);
        assert!(Vec3::from_array(v.nrm).is_normalized());
    }
    assert!(mb.verts.len()<12000);
}
