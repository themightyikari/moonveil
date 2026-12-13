//! Wallpaper output is scheduled on compositor ticks, independent of focus.
//! One real frame stays queued until its intermediate presentations are complete.
//! The two color endpoints exclude UI. Draw the same sharp dock after reprojection.
use super::*;
use std::time::Instant;

#[derive(Default, Clone, Copy)]
pub struct Cadence {
    pub stride: u32,
    min: u32,
    missed: u32,
    early: u32,
}
impl Cadence {
    pub fn choose(&mut self, cap: u32, ready: bool, spare: bool) -> u32 {
        let min = 60u32.div_ceil(cap.max(1)).clamp(1, 3);
        if self.min != min {
            *self = Self {
                stride: min,
                min,
                ..Default::default()
            };
        } else {
            self.missed = if ready {
                self.missed.saturating_sub(1)
            } else {
                (self.missed + 3).min(9)
            };
            self.early = if spare { self.early + 1 } else { 0 };
            if self.missed >= 6 && self.stride < 3 {
                self.stride += 1;
                self.missed = 0;
                self.early = 0;
            } else if self.stride > min && self.early >= 90 {
                self.stride -= 1;
                self.missed = 0;
                self.early = 0;
            }
        }
        self.stride
    }
}
#[derive(Clone)]
struct Program {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

pub struct Interpolator {
    program: Program,
    bindings: wgpu::BindGroup,
    prior: Texture,
    prior_depth: Texture,
    prior_motion: Texture,
    pub generated: Texture,
    target: wgpu::TextureView,
    pub cadence: Cadence,
    pub phase: u32,
    pub steps: u32,
    pub ready_fence: u64,
    pub early: bool,
    pub history: bool,
}
impl Interpolator {
    pub fn new(gpu: &Gpu, im: &Images) -> Self {
        let device = &gpu.device;
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let f = wgpu::ShaderStages::FRAGMENT;
        let depth = |binding| {
            let mut e = gfx::bgl_texture(binding, f);
            e.ty = wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            };
            e
        };
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Frame pair"),
            entries: &[
                gfx::bgl_texture(0, f),
                gfx::bgl_texture(1, f),
                gfx::bgl_texture(2, f),
                depth(3),
                depth(4),
                gfx::bgl_texture(5, f),
                gfx::bgl_sampler(6, f, false),
            ],
        });
        let module = gfx::shader(device, "Reprojection", &[include_str!("interpolate.wgsl")]);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Wallpaper FG"),
            bind_group_layouts: &[&bgl],
            push_constant_ranges: &[],
        });
        let pipeline = gfx::pipeline(
            device,
            gfx::PipeDesc {
                label: "Wallpaper FG",
                layout: &layout,
                module: &module,
                vs: "vs",
                fs: Some("fs"),
                buffers: &[],
                targets: &[gfx::color_target(im.screen.format(), None)],
                depth: None,
                samples: 1,
                alpha_to_coverage: false,
            },
        );
        Self::bind(
            gpu,
            im,
            Program {
                pipeline,
                layout: bgl,
                sampler,
            },
            None,
        )
    }

    /// A render-scale change invalidates the old motion field. Pipeline
    /// compilation, the sampler and output-sized allocations can all survive.
    pub fn resized(&self, gpu: &Gpu, im: &Images) -> Self {
        if self.generated.format() != im.screen.format() {
            return Self::new(gpu, im);
        }
        Self::bind(gpu, im, self.program.clone(), Some(self))
    }

    fn bind(gpu: &Gpu, im: &Images, program: Program, old: Option<&Self>) -> Self {
        let device = &gpu.device;
        let reuse = |name, t: &Texture, previous: Option<&Texture>| {
            previous
                .filter(|v| v.size() == t.size() && v.format() == t.format())
                .cloned()
                .unwrap_or_else(|| {
                    gfx::target_texture(
                        device,
                        name,
                        t.width(),
                        t.height(),
                        t.format(),
                        1,
                        U::TEXTURE_BINDING | U::COPY_DST,
                    )
                })
        };
        let prior = reuse("Previous reef", &im.clean, old.map(|b| &b.prior));
        let prior_depth = reuse("Previous depth", &im.depth, old.map(|b| &b.prior_depth));
        let prior_motion = reuse("Previous flow", &im.motion, old.map(|b| &b.prior_motion));
        let (generated, target) = if let Some(b) = old.filter(|b| b.generated.size() == im.screen.size()) {
            (b.generated.clone(), b.target.clone())
        } else {
            let texture = gfx::target_texture(
                device,
                "Motion interpolated",
                im.screen.width(),
                im.screen.height(),
                im.screen.format(),
                1,
                U::RENDER_ATTACHMENT | U::COPY_SRC,
            );
            let target = gfx::view(&texture);
            (texture, target)
        };
        let views = [&prior, &im.clean, &im.motion, &prior_depth, &im.depth, &prior_motion].map(gfx::view);
        let mut entries: Vec<_> = views
            .iter()
            .enumerate()
            .map(|(i, v)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: wgpu::BindingResource::TextureView(v),
            })
            .collect();
        entries.push(wgpu::BindGroupEntry {
            binding: 6,
            resource: wgpu::BindingResource::Sampler(&program.sampler),
        });
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Wallpaper interpolation"),
            layout: &program.layout,
            entries: &entries,
        });
        Self {
            program,
            bindings,
            prior,
            prior_depth,
            prior_motion,
            target,
            generated,
            cadence: old.map_or_else(Cadence::default, |b| b.cadence),
            phase: 0,
            steps: 0,
            ready_fence: 0,
            early: false,
            history: false,
        }
    }
    pub fn reset(&mut self) {
        self.steps = 0;
        self.phase = 0;
        self.history = false;
        self.early = false;
    }
    pub fn save(&self, gpu: &Gpu, im: &Images) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for (src, dst) in [
            (&im.clean, &self.prior),
            (&im.depth, &self.prior_depth),
            (&im.motion, &self.prior_motion),
        ] {
            enc.copy_texture_to_texture(src.as_image_copy(), dst.as_image_copy(), dst.size());
        }
        gpu.queue.submit(Some(enc.finish()));
    }
    pub fn draw(&self, c: &Core, step: u32, frame: u64) {
        let mut enc = c.gpu.device.create_command_encoder(&Default::default());
        let color = &self.target;
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Interpolate and overlay dock"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.program.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            let phase = interpolation_index(step, self.steps, frame);
            pass.draw(0..3, phase..phase + 1);
            c.renderer.ui.draw(&mut pass);
        }
        c.gpu.queue.submit(Some(enc.finish()));
    }
}

// Pack the render jitter sequence and interpolation fraction into the
// fullscreen triangle's instance ID. No per-tick uniform upload is needed.
fn interpolation_index(step: u32, steps: u32, frame: u64) -> u32 {
    (((frame - 1) % 16) as u32) * 8 + step * 6 / steps
}

#[derive(Default)]
pub struct Output {
    pub count: u64,
    pub generated: u64,
    pub times: FrameTimes,
    pub last: Option<Instant>,
    pub rate: f32,
    first: Option<Instant>,
    n: u32,
}
impl Output {
    pub fn record(&mut self, intermediate: bool, dock: &mut Dock) {
        let now = Instant::now();
        self.count += 1;
        self.generated += intermediate as u64;
        if let Some(last) = self.last.replace(now) {
            if self.count > 120 {
                self.times.push(now.duration_since(last).as_secs_f32());
            }
        }
        let span = now.duration_since(*self.first.get_or_insert(now)).as_secs_f32();
        if span >= 1. {
            self.rate = self.n as f32 / span;
            dock.measured = self.rate;
            dock.output_lows = self.times.lows();
            self.first = Some(now);
            self.n = 0;
        }
        self.n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intermediate_shader_matches_the_current_input_layout() {
        use wgpu::naga::{
            front::wgsl,
            valid::{Capabilities, ValidationFlags, Validator},
        };
        let source = include_str!("interpolate.wgsl");
        let module = wgsl::parse_str(source).unwrap_or_else(|err| panic!("{}", err.emit_to_string(source)));
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
        let mut slots: Vec<_> = module
            .global_variables
            .iter()
            .filter_map(|(_, v)| v.binding.as_ref().map(|b| (b.group, b.binding)))
            .collect();
        slots.sort_unstable();
        assert_eq!(slots, (0..7).map(|slot| (0, slot)).collect::<Vec<_>>());
    }

    #[test]
    fn thirds_and_halves_use_the_correct_jitter_pair_including_wrap() {
        for frame in 2..51 {
            for (step, steps, expected) in [(1, 2, 3), (1, 3, 2), (2, 3, 4)] {
                let index = interpolation_index(step, steps, frame);
                assert_eq!(index & 7, expected);
                let current = (index >> 3) + 1;
                let prior = (((index >> 3) + 15) & 15) + 1;
                assert_eq!(current as u64, (frame - 1) % 16 + 1);
                assert_eq!(prior as u64, (frame - 2) % 16 + 1);
            }
        }
    }

    #[test]
    fn adapts_under_pressure_without_oscillating() {
        let mut c = Cadence::default();
        assert_eq!(c.choose(30, true, true), 2);
        assert_eq!(c.choose(30, false, false), 2);
        assert_eq!(c.choose(30, false, false), 3);
        for _ in 0..89 {
            assert_eq!(c.choose(30, true, true), 3);
        }
        assert_eq!(c.choose(30, true, true), 2);
        assert_eq!(c.choose(20, true, true), 3);
        assert_eq!(c.choose(60, true, true), 1);
    }
}
