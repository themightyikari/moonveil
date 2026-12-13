//! Parametric visitors in body lengths. X points along travel, Y up.
//! Rings share the same radial normal at the UV seam, including the tips
//! of the fins. Mesh generation happens once, never during a crossing.
use super::Vertex;
use crate::util::{lerp, smoothstep, Curve, PI, TAU};
use glam::{vec3 as v, Vec3};

const SKIN: f32 = 0.;
const BELLY: f32 = 1.;
const SHELL: f32 = 2.;
const IRIS: f32 = 3.;
const PUPIL: f32 = 4.;
const GLINT: f32 = 5.;
const FIN: f32 = 7.;
const CUP: f32 = 8.;
const SEAM: f32 = 9.;
const RIM: f32 = 10.;
const RAKERS: f32 = 11.;

// Joint ids match pose() in the shader.
const STILL: f32 = 0.;
const FORE: f32 = 1.;
const HIND: f32 = 2.;
const ARM: f32 = 3.;
const WING: f32 = 4.;
const CHIN: f32 = 5.;
const MANTLE: f32 = 6.;
const HEAD: f32 = 7.;
const TAIL: f32 = 8.;
const STREAMER: f32 = 9.;

#[derive(Default)]
pub(super) struct Mesh {
    pub(super) vertices: Vec<Vertex>,
    pub(super) indices: Vec<u32>,
}

impl Mesh {
    pub(super) fn add(&mut self, kind: usize) {
        match kind {
            0 => self.turtle(),
            1 => self.cephalopod(false),
            2 => self.cephalopod(true),
            3 => self.shark(false),
            4 => self.shark(true),
            5 => self.plesiosaur(),
            _ => unreachable!(),
        }
    }

    // The callback returns position, an outward reference, and joint weight.
    fn patch(
        &mut self,
        n: u32,
        m: u32,
        closed: bool,
        mat: f32,
        joint: f32,
        side: f32,
        eval: impl Fn(f32, f32) -> (Vec3, Vec3, f32),
    ) {
        let start = self.vertices.len() as u32;
        let index = |i: u32, j: u32| start + i * (m + 1) + j;
        for i in 0..=n {
            for j in 0..=m {
                let (u, w) = (i as f32 / n as f32, j as f32 / m as f32);
                let (p, d, t) = eval(u, if closed && j == m { 0. } else { w });
                self.vertices.push(Vertex {
                    p: p.to_array(),
                    n: d.to_array(),
                    uv: [u, w],
                    tags: [mat, joint, t, side],
                });
            }
        }
        for i in 0..=n {
            for j in 0..=m {
                let at = |a, b| Vec3::from(self.vertices[index(a, b) as usize].p);
                let du = at((i + 1).min(n), j) - at(i.saturating_sub(1), j);
                let a = if closed && j == 0 {
                    m - 1
                } else {
                    j.saturating_sub(1)
                };
                let b = if closed && j == m { 1 } else { (j + 1).min(m) };
                let dv = at(i, b) - at(i, a);
                let k = index(i, j);
                let vertex = &mut self.vertices[k as usize];
                let radial = Vec3::from(vertex.n);
                let normal = du
                    .cross(dv)
                    .try_normalize()
                    .unwrap_or_else(|| radial.try_normalize().unwrap_or(Vec3::X));
                let flipped = normal.dot(radial) < 0.;
                vertex.n = if flipped { -normal } else { normal }.to_array();
                if i < n && j < m {
                    let d = k + m + 1;
                    if flipped {
                        self.indices.extend([k, k + 1, d, k + 1, d + 1, d]);
                    } else {
                        self.indices.extend([k, d, k + 1, k + 1, d, d + 1]);
                    }
                }
            }
        }
    }

    fn oval(&mut self, c: Vec3, r: Vec3, mat: f32, joint: f32, t: f32, side: f32) {
        let (n, m) = if r.max_element() > 0.05 {
            (24, 32)
        } else if mat == GLINT {
            (5, 8)
        } else {
            (10, 16)
        };
        self.patch(n, m, true, mat, joint, side, |u, w| {
            let (a, b) = (PI * u).sin_cos();
            let (s, d) = (TAU * w).sin_cos();
            let p = v(-b, a * d, a * s);
            (c + p * r, p, t)
        });
    }

    fn eye(&mut self, c: Vec3, r: f32, side: f32, slit: bool, joint: f32) {
        let axis = Vec3::Z * side;
        self.oval(c, v(1., 0.92, 0.52) * r, IRIS, joint, 1., side);
        let pupil = if slit {
            v(0.83, 0.19, 0.24)
        } else {
            v(0.70, 0.71, 0.28)
        };
        self.oval(c + axis * r * 0.38, pupil * r, PUPIL, joint, 1., side);
        self.oval(
            c + (v(0.26, 0.29, 0.) + axis * 0.62) * r,
            Vec3::splat(0.123 * r),
            GLINT,
            joint,
            1.,
            side,
        );
    }

    // x, centre height, vertical radius and width. Cubic sections give
    // a continuous silhouette from the peduncle to the snout.
    fn trunk(&mut self, rows: &[[f32; 4]], mat: f32, joint: f32) {
        let axis = |k: usize| Curve::new(&rows.iter().map(|p| (p[0], p[k])).collect::<Vec<_>>());
        let (h, r, z) = (axis(1), axis(2), axis(3));
        self.patch(72, 36, true, mat, joint, 0., |t, w| {
            let x = lerp(
                rows[0][0],
                rows.last().unwrap()[0],
                0.5 - 0.5 * (PI * t).cos(),
            );
            let (s, c) = (TAU * w).sin_cos();
            let d = v(0., r.eval(x).max(0.0001) * c, z.eval(x).max(0.0001) * s);
            (v(x, h.eval(x), 0.) + d, d, t)
        });
    }

    // Swept, cambered hydrofoil. Leading and trailing edges taper into a
    // thin wrist instead of forming a flat billboard.
    fn foil(&mut self, points: [Vec3; 3], span: f32, thick: f32, mat: f32, joint: f32, side: f32) {
        let [a, b, c] = points;
        let normal = Vec3::X.cross(c - a).normalize();
        self.patch(23, 16, true, mat, joint, side, |u, w| {
            let t = 0.5 - 0.5 * (PI * u).cos();
            let center = a.lerp(b, t).lerp(b.lerp(c, t), t);
            let (s, d) = (TAU * w).sin_cos();
            let width = (0.75 + 0.55 * (PI * t).sin()) * (1. - t).powf(0.53);
            let offset = (Vec3::X * d * span + normal * s * thick * (1. + 0.30 * d)) * width;
            (center + offset, offset, t)
        });
    }

    fn tube(
        &mut self,
        n: u32,
        m: u32,
        mat: f32,
        joint: f32,
        side: f32,
        shape: impl Fn(f32) -> (Vec3, f32),
    ) {
        self.patch(n, m, true, mat, joint, side, |t, w| {
            let (center, r) = shape(t);
            let tangent = (shape((t + 0.001).min(1.)).0 - shape((t - 0.001).max(0.)).0).normalize();
            let reference = if tangent.z.abs() > 0.98 {
                Vec3::Y
            } else {
                Vec3::Z
            };
            let a = tangent.cross(reference).normalize();
            let (s, c) = (TAU * w).sin_cos();
            let radial = a * c + tangent.cross(a) * s;
            (center + radial * r, radial, t)
        });
    }

    fn turtle(&mut self) {
        // Low plastron and overhanging carapace with scalloped marginal scutes.
        self.oval(
            v(-0.045, -0.024, 0.),
            v(0.354, 0.089, 0.241),
            BELLY,
            STILL,
            0.,
            0.,
        );
        self.patch(31, 88, true, SHELL, STILL, 0., |t, w| {
            let a = TAU * w;
            let (s, c) = a.sin_cos();
            let r = (1.68 * t).sin();
            let lip =
                1. + smoothstep(0.81, 1., r) * (0.009 * (24. * a).cos() - 0.035 * (-c).max(0.));
            let x = 0.37 * r * c * lip;
            let z = 0.263 * r * s * (1. + 0.13 * c) * lip;
            let y = 0.166 * (1.68 * t).cos() - 0.018
                + 0.02 * c * r
                + 0.016 * (1. - s.abs()).powi(4) * r;
            (v(x - 0.054, y, z), v(x, y + 0.06, z), 0.)
        });
        self.patch(9, 88, true, RIM, STILL, 0., |t, w| {
            let a = TAU * w;
            let (s, c) = a.sin_cos();
            let r = 0.994 * (1. + 0.009 * (24. * a).cos() - 0.035 * (-c).max(0.))
                + 0.009 * (PI * t).sin()
                - 0.037 * t;
            let x = 0.37 * r * c;
            let z = 0.263 * r * s * (1. + 0.13 * c);
            let y = -0.035 + 0.02 * c * r + 0.016 * (1. - s.abs()).powi(4) * r - 0.024 * t;
            (v(x - 0.054, y, z), v(x, -t * 0.2, z), 0.)
        });
        self.trunk(
            &[
                [0.18, -0.012, 0.045, 0.07],
                [0.283, 0.0, 0.060, 0.062],
                [0.342, 0.028, 0.052, 0.049],
                [0.404, 0.046, 0.077, 0.078],
                [0.462, 0.046, 0.066, 0.061],
                [0.493, 0.031, 0.036, 0.038],
                [0.503, 0.015, 0., 0.],
            ],
            SKIN,
            HEAD,
        );
        self.oval(
            v(0.439, 0.004, 0.),
            v(0.054, 0.031, 0.054),
            BELLY,
            HEAD,
            1.,
            0.,
        );
        for side in [-1., 1.] {
            self.eye(v(0.449, 0.068, 0.057 * side), 0.017, side, false, HEAD);
            self.oval(
                v(0.485, 0.066, 0.019 * side),
                v(0.004, 0.004, 0.003),
                SEAM,
                HEAD,
                1.,
                side,
            );
            self.tube(16, 6, SEAM, HEAD, side, |t| {
                (
                    v(
                        0.438 + 0.062 * t,
                        0.017 + 0.003 * (t * PI).sin(),
                        side * (0.062 * (1. - t).powf(0.61) + 0.008),
                    ),
                    0.0023 * (PI * t).sin().max(0.).sqrt(),
                )
            });
            self.foil(
                [
                    v(0.18, -0.033, 0.116 * side),
                    v(0.272, -0.065, 0.347 * side),
                    v(0.041, -0.118, 0.572 * side),
                ],
                0.102,
                0.032,
                FIN,
                FORE,
                side,
            );
            self.foil(
                [
                    v(-0.267, -0.042, 0.113 * side),
                    v(-0.359, -0.075, 0.212 * side),
                    v(-0.453, -0.059, 0.255 * side),
                ],
                0.074,
                0.023,
                FIN,
                HIND,
                side,
            );
        }
        self.trunk(
            &[
                [-0.49, -0.061, 0., 0.],
                [-0.415, -0.046, 0.022, 0.021],
                [-0.325, -0.031, 0.038, 0.032],
            ],
            SKIN,
            STILL,
        );
    }

    fn plesiosaur(&mut self) {
        self.trunk(
            &[
                [-0.56, 0., 0., 0.],
                [-0.45, -0.004, 0.021, 0.017],
                [-0.32, 0.005, 0.055, 0.05],
                [-0.21, 0.007, 0.097, 0.111],
                [-0.09, 0.008, 0.1, 0.119],
                [0.034, 0.012, 0.07, 0.083],
                [0.096, 0.02, 0.044, 0.043],
                [0.151, 0.041, 0.037, 0.037],
                [0.207, 0.075, 0.031, 0.030],
                [0.303, 0.155, 0.024, 0.025],
                [0.368, 0.181, 0.021, 0.022],
                [0.407, 0.181, 0.039, 0.039],
                [0.446, 0.174, 0.033, 0.037],
                [0.484, 0.163, 0.018, 0.025],
                [0.502, 0.16, 0., 0.],
            ],
            SKIN,
            STILL,
        );
        for s in [-1., 1.] {
            self.eye(v(0.431, 0.184, 0.036 * s), 0.0093, s, false, STILL);
            self.tube(12, 6, SEAM, STILL, s, |t| {
                (
                    v(
                        0.416 + 0.083 * t,
                        0.162 - 0.006 * t,
                        0.035 * s * (1. - t * t * t * t),
                    ),
                    0.0017,
                )
            });
            self.foil(
                [
                    v(0.0, -0.014, 0.06 * s),
                    v(-0.047, -0.067, 0.239 * s),
                    v(-0.187, -0.082, 0.346 * s),
                ],
                0.068,
                0.017,
                FIN,
                FORE,
                s,
            );
            self.foil(
                [
                    v(-0.245, -0.02, 0.062 * s),
                    v(-0.29, -0.05, 0.232 * s),
                    v(-0.421, -0.064, 0.309 * s),
                ],
                0.062,
                0.018,
                FIN,
                HIND,
                s,
            );
        }
    }

    fn cephalopod(&mut self, octo: bool) {
        if octo {
            // Pear-shaped mantle, collared at the neck. A second shallow layer
            // of brow tissue keeps the eye set into the head as it rotates.
            self.trunk(
                &[
                    [-0.115, -0.018, 0., 0.],
                    [-0.078, -0.02, 0.089, 0.132],
                    [0.016, 0.009, 0.125, 0.145],
                    [0.095, 0.068, 0.114, 0.105],
                    [0.165, 0.114, 0.157, 0.152],
                    [0.271, 0.147, 0.166, 0.159],
                    [0.343, 0.155, 0.121, 0.116],
                    [0.396, 0.162, 0.050, 0.052],
                    [0.404, 0.168, 0., 0.],
                ],
                SKIN,
                MANTLE,
            );
            for side in [-1., 1.] {
                self.oval(
                    v(-0.003, 0.078, 0.105 * side),
                    v(0.074, 0.077, 0.063),
                    SKIN,
                    MANTLE,
                    0.,
                    side,
                );
                self.eye(v(-0.008, 0.091, 0.153 * side), 0.039, side, true, MANTLE);
                self.tube(16, 8, SKIN, MANTLE, side, |t| {
                    let a = PI * t;
                    (
                        v(
                            -0.008 + 0.051 * a.cos(),
                            0.087 + 0.043 * a.sin(),
                            0.144 * side,
                        ),
                        0.012,
                    )
                });
                self.oval(
                    v(0.07, -0.031, 0.092 * side),
                    v(0.065, 0.022, 0.024),
                    BELLY,
                    MANTLE,
                    0.,
                    side,
                );
            }
        } else {
            self.trunk(
                &[
                    [-0.056, 0., 0., 0.],
                    [-0.029, 0.0, 0.047, 0.055],
                    [0.016, 0.003, 0.067, 0.071],
                    [0.068, 0.002, 0.049, 0.055],
                    [0.084, 0., 0.072, 0.073],
                    [0.129, 0., 0.078, 0.075],
                    [0.25, 0.004, 0.071, 0.063],
                    [0.385, 0.009, 0.049, 0.043],
                    [0.486, 0.01, 0.014, 0.013],
                    [0.51, 0.01, 0., 0.],
                ],
                SKIN,
                MANTLE,
            );
            for side in [-1., 1.] {
                self.oval(
                    v(0.013, 0.014, 0.054 * side),
                    v(0.049, 0.047, 0.035),
                    SKIN,
                    MANTLE,
                    0.,
                    side,
                );
                self.eye(v(0.008, 0.013, 0.077 * side), 0.036, side, false, MANTLE);
                self.foil(
                    [
                        v(0.365, 0.008, 0.014 * side),
                        v(0.428, 0.018, 0.12 * side),
                        v(0.324, 0.012, 0.16 * side),
                    ],
                    0.158,
                    0.012,
                    FIN,
                    WING,
                    side,
                );
                self.tube(14, 7, BELLY, MANTLE, side, |t| {
                    (
                        v(
                            0.104 - 0.11 * t,
                            -0.047 - 0.014 * (t * PI).sin(),
                            0.021 * side,
                        ),
                        lerp(0.018, 0.009, t),
                    )
                });
            }
        }
        for k in 0..if octo { 8 } else { 10 } {
            self.arm(k, octo);
        }
    }

    fn arm(&mut self, k: usize, octo: bool) {
        let long = k >= 8;
        let a = if long {
            if k == 8 {
                1.37
            } else {
                4.73
            }
        } else {
            TAU * (k as f32 + 0.31) / 8.
        };
        let (s, c) = a.sin_cos();
        let radial = v(0., c, s);
        let seed = (k as f32 * 2.39).cos();
        let joint = if long { STREAMER } else { ARM };
        let length = if long {
            0.829 + 0.046 * seed
        } else {
            0.413 + 0.061 * seed
        };
        let begin = self.vertices.len();
        let path = |t: f32| {
            let wave = PI * t;
            if octo {
                let spread = 0.088 + 0.148 * t + 0.054 * (wave * 1.5 + a).sin() * t;
                v(
                    -0.033 - t * (0.46 + 0.085 * seed),
                    -0.031 - 0.131 * t + 0.091 * (wave * 2.2 + a).sin() * t,
                    0.055 * t * (wave * 1.85 + a).cos(),
                ) + radial * spread
            } else {
                // Straight rest axis. Pose the entire arm in the shader so a
                // changing bend can travel through the shaft and into its tip.
                v(-0.014 - length * t, 0., 0.) + radial * if long { 0.020 } else { 0.036 }
            }
        };
        // Continue the terminal third along the exact tangent of the arm.
        // Eight different planes and opening angles make the recurved
        // silhouettes readable when viewed in profile.
        let wrist = 0.71 + seed * 0.041;
        let start = path(wrist);
        let tangent = (path(wrist + 0.001) - start) * 1000.;
        let dir = tangent.normalize();
        let inward = (-radial + dir * dir.dot(radial)).normalize();
        let plane = glam::Quat::from_axis_angle(dir, seed * 1.34) * inward;
        let angle = 3.73 + seed * 1.23;
        let radius_at_wrist = (tangent.length() * (1. - wrist) / angle).clamp(0.037, 0.067);
        let center = |t: f32| {
            if !octo || t < wrist {
                return path(t);
            }
            let (s, c) = ((t - wrist) / (1. - wrist) * angle).sin_cos();
            start + radius_at_wrist * (dir * s + plane * (1. - c))
        };
        let radius = |t: f32| {
            if long {
                let shaft = 0.0105 * (1. - 0.31 * t);
                let club = 0.0168 * smoothstep(0.755, 0.872, t) * smoothstep(1., 0.918, t);
                (shaft + club) * (1. - 0.94 * smoothstep(0.957, 1., t))
            } else if octo {
                0.055 * (1. - t).powf(0.94) + 0.0031
            } else {
                0.021 * (1. - t).powf(0.85) + 0.0014
            }
        };
        // Parallel-transport the cross section into the hooks. Sucker rows
        // inherit the exact same centre, frame, arm phase and distance weight.
        let count = if octo {
            48
        } else if long {
            54
        } else {
            38
        };
        let mut normals = Vec::new();
        let mut last = -Vec3::X;
        let mut n = -radial;
        for i in 0..=count {
            let t = i as f32 / count as f32;
            let axis = (center((t + 0.001).min(1.)) - center((t - 0.001).max(0.))).normalize();
            n = glam::Quat::from_rotation_arc(last, axis) * n;
            let turn = glam::Quat::from_axis_angle(axis, 1.38 * seed * (PI * t).sin());
            normals.push((turn * n, axis.cross(turn * n), axis));
            last = axis;
        }
        self.patch(count, 12, true, SKIN, joint, a, |t, w| {
            let (y, z, _) = normals[(t * count as f32).round() as usize];
            let (s, c) = (w * TAU).sin_cos();
            let d = y * c + z * s;
            (center(t) + d * radius(t), d, t)
        });
        let rows = if octo {
            16
        } else if long {
            6
        } else {
            8
        };
        for j in 0..rows {
            let u = (j as f32 + 0.5) / rows as f32;
            let t = if long {
                lerp(0.796, 0.961, u)
            } else {
                lerp(0.13, 0.86, u)
            };
            let (y, z, axis) = normals[(t * count as f32).round() as usize];
            let r = radius(t);
            for side in [-1., 1.] {
                let d = (y + z * side * 0.45).normalize();
                let b = axis.cross(d);
                let lip = if octo { 0.39 } else { 0.32 };
                self.patch(3, 7, true, CUP, joint, a, |u, w| {
                    let (s, c) = (TAU * w).sin_cos();
                    let spread = 1. - u;
                    let dome = 0.997 + 0.21 * (PI * u).sin() - 0.07 * u;
                    (
                        center(t) + r * (d * dome + (axis * s + b * c) * spread * lip),
                        d,
                        t,
                    )
                });
            }
        }
        if !octo {
            // The cup's first UV still controls its opening. Every vertex
            // on the shaft and cup shares the strand's exact rest length.
            for v in &mut self.vertices[begin..] {
                v.uv[1] = length;
            }
        }
    }

    fn shark(&mut self, whale: bool) {
        if whale {
            // A full terminal aperture. The cheek and buccal lining share
            // the last ring, including the lower jaw's angular weight.
            let rows = [
                [-0.42, 0.0, 0.013, 0.011],
                [-0.32, 0.0, 0.032, 0.027],
                [-0.22, 0.002, 0.054, 0.043],
                [-0.087, 0.0, 0.083, 0.069],
                [0.04, 0.002, 0.106, 0.091],
                [0.17, 0.0, 0.112, 0.109],
                [0.26, -0.002, 0.098, 0.117],
                [0.338, -0.013, 0.071, 0.113],
                [0.39, -0.022, 0.04, 0.100],
                [0.413, -0.024, 0.023, 0.091],
                [0.419, -0.024, 0.016, 0.085],
            ];
            let axis =
                |k: usize| Curve::new(&rows.iter().map(|p| (p[0], p[k])).collect::<Vec<_>>());
            let (h, r, z) = (axis(1), axis(2), axis(3));
            let profile = |t: f32, w: f32| {
                let x = lerp(-0.42, 0.419, 0.5 - 0.5 * (PI * t).cos());
                let (s, c) = (TAU * w).sin_cos();
                let broad = smoothstep(0.187, 0.41, x);
                let jaw = smoothstep(0.233, 0.416, x) * smoothstep(0.37, -0.65, c);
                let cheek = smoothstep(0.17, 0.215, x) * smoothstep(0.34, 0.30, x);
                let g = (x + 0.017 * c * c - 0.209) / 0.019;
                let grooves = smoothstep(-0.5, 0.1, g)
                    * smoothstep(4.5, 4., g)
                    * smoothstep(0.84, 0.39, c.abs())
                    * (-((g - g.round()) * 7.).powi(2)).exp();
                let keels = smoothstep(-0.4, -0.24, x)
                    * smoothstep(0.23, 0.09, x)
                    * smoothstep(0.0, 0.41, c);
                let ridges = keels * (0.5 + 0.5 * (c * 23.).cos()).powi(4) * 0.003;
                let d = v(
                    -0.028 * s * s * broad,
                    r.eval(x) * c * (1. + 0.35 * s * s * broad),
                    s * (z.eval(x) + ridges - 0.003 * cheek * grooves),
                );
                (v(x, h.eval(x), 0.) + d, v(broad * 0.013, d.y, d.z), jaw)
            };
            self.patch(104, 56, true, SKIN, CHIN, 0., profile);
            self.patch(15, 56, true, RAKERS, CHIN, 0., |u, w| {
                let (p, _, weight) = profile(1., w);
                let (s, c) = (TAU * w).sin_cos();
                let center = v(0.295, -0.022, 0.);
                let q = p.lerp(center, u * u) + v(-0.012, 0.008 * c, 0.004 * s) * (PI * u).sin();
                (q, v(1., -c, -s), weight * (1. - u * u))
            });
            for side in [-1., 1.] {
                self.eye(v(0.351, 0.004, 0.102 * side), 0.009, side, false, STILL);
                self.oval(
                    v(0.372, -0.009, 0.093 * side),
                    v(0.005, 0.002, 0.005),
                    SEAM,
                    STILL,
                    0.,
                    side,
                );
            }
        } else {
            self.trunk(
                &[
                    [-0.42, 0.0, 0.012, 0.009],
                    [-0.332, -0.004, 0.022, 0.019],
                    [-0.225, -0.002, 0.039, 0.031],
                    [-0.072, 0.004, 0.062, 0.054],
                    [0.048, 0.002, 0.079, 0.065],
                    [0.162, -0.002, 0.073, 0.068],
                    [0.242, 0.001, 0.057, 0.058],
                    [0.302, 0.007, 0.038, 0.054],
                    [0.362, 0.021, 0.028, 0.041],
                    [0.398, 0.018, 0., 0.],
                ],
                SKIN,
                STILL,
            );
            // Broad scalloped cephalofoil and eyes at its lateral extremities.
            for side in [-1., 1.] {
                self.patch(36, 26, true, SKIN, STILL, side, |t, w| {
                    let (s, c) = (w * TAU).sin_cos();
                    let center = v(
                        0.347 - 0.075 * t * t + 0.006 * (t * PI * 3.).sin(),
                        0.012 + 0.008 * t,
                        0.184 * side * t,
                    );
                    let taper = smoothstep(1., 0.929, t).sqrt();
                    let chord = (0.058 - 0.025 * (PI * t).sin() - 0.023 * t) * taper;
                    let d = v(c * chord, s * (0.032 - 0.012 * t) * taper, 0.);
                    (center + d, d, t)
                });
                self.eye(v(0.285, 0.024, 0.179 * side), 0.0105, side, false, STILL);
                self.oval(
                    v(0.31, 0.008, 0.148 * side),
                    v(0.011, 0.003, 0.006),
                    SEAM,
                    STILL,
                    0.,
                    side,
                );
            }
        }
        // Narrow peduncle, heterocercal caudal lobes, and a swept first dorsal.
        let d = if whale { 1. } else { 0.78 };
        self.foil(
            [v(-0.40, 0., 0.), v(-0.424, 0.075, 0.), v(-0.552, 0.193, 0.)],
            0.051,
            0.013,
            FIN,
            TAIL,
            0.,
        );
        self.foil(
            [
                v(-0.406, 0., 0.),
                v(-0.424, -0.046, 0.),
                v(-0.497, -0.115 * d, 0.),
            ],
            0.047,
            0.011,
            FIN,
            TAIL,
            0.,
        );
        let back = if whale { -0.016 } else { 0.022 };
        self.foil(
            [
                v(back, 0.054 * d, 0.),
                v(back - 0.025, 0.142 * d, 0.),
                v(back - 0.111, 0.211, 0.),
            ],
            0.103,
            0.021,
            FIN,
            STILL,
            0.,
        );
        self.foil(
            [
                v(-0.256, 0.028, 0.),
                v(-0.269, 0.063, 0.),
                v(-0.299, 0.081, 0.),
            ],
            0.041,
            0.010,
            FIN,
            STILL,
            0.,
        );
        self.foil(
            [
                v(-0.274, -0.023, 0.),
                v(-0.278, -0.044, 0.),
                v(-0.306, -0.066, 0.),
            ],
            0.033,
            0.010,
            FIN,
            STILL,
            0.,
        );
        for side in [-1., 1.] {
            self.foil(
                [
                    v(0.134, -0.025, 0.049 * side),
                    v(0.101, -0.091, 0.175 * side * d),
                    v(-0.046, -0.118, 0.259 * side * d),
                ],
                0.092 * d,
                0.019,
                FIN,
                FORE,
                side,
            );
            self.foil(
                [
                    v(-0.118, -0.037, 0.019 * side),
                    v(-0.148, -0.057, 0.046 * side),
                    v(-0.211, -0.078, 0.063 * side),
                ],
                0.054 * d,
                0.009,
                FIN,
                HIND,
                side,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn sucker_rows_inherit_each_arm_phase() {
        for (id, count) in [(1, 10), (2, 8)] {
            let mut mesh = Mesh::default();
            mesh.add(id);
            let phases = |mat| {
                mesh.vertices
                    .iter()
                    .filter(|v| v.tags[0] == mat && (v.tags[1] == ARM || v.tags[1] == STREAMER))
                    .map(|v| (v.tags[1].to_bits(), v.tags[3].to_bits()))
                    .collect::<BTreeSet<_>>()
            };
            let arms = phases(SKIN);
            assert_eq!(arms.len(), count);
            assert_eq!(arms, phases(CUP));
        }
    }

    #[test]
    fn filter_basket_and_lips_share_the_hinge_throughout_the_cycle() {
        let mut mesh = Mesh::default();
        mesh.add(4);
        let rim = mesh
            .vertices
            .iter()
            .filter(|v| v.tags[0] == RAKERS && v.uv[0] == 0.);
        assert!(rim.clone().any(|v| v.tags[2] == 1.));
        assert!(rim.clone().any(|v| v.tags[2] == 0.));
        for point in rim {
            assert!(mesh.vertices.iter().any(|v| v.tags[0] == SKIN
                && v.tags[1] == CHIN
                && v.tags[2] == point.tags[2]
                && v.p == point.p));
        }
    }
}
