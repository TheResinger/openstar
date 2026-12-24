//! The client's post chain: bloom, then the colour grade that writes the
//! frame (`FUN_140262400`).
//!
//! The 3D scene is drawn into an offscreen colour target ([`SCENE_FORMAT`]).
//! The bloom (`FUN_140258740`) then:
//!
//! 1. downsamples it to half size with the encode of `Downsample1_2PS` #1
//!    (`FUN_140257ad0`, renderer +0x7a0), and to quarter size with #0, which
//!    writes alpha 0 (+0x7b8);
//! 2. runs `BrightPassPS` at quarter size (`FUN_1402584d0`, +0x7b0) with the
//!    sky's threshold (+0x3c) and power (+0x44);
//! 3. blurs it with a 13-tap separable Gaussian (`FUN_140257d20`, taps 13,
//!    σ 2.667), then downsamples and blurs the same way four more times
//!    (1/8 … 1/64 size: +0x7c0, +0x7d0, +0x7e0, +0x7f0);
//! 4. averages the five levels into a quarter-size target (`AccPS`, +0x800)
//!    scaled by the sky's bloom intensity (+0x40).
//!
//! `WorldPS` (`FUN_140258cc0`) then writes the frame:
//! `scene^exponent + bloom` → saturation → contrast → brightness → gamma.
//! With `ppp.cc` the result of the brightness is looked up in the skies'
//! colour correction first ([`openstar_vfs::sky::ColorLut`]). With
//! `fxaa.enable` the graded frame's edges are then smoothed (`fxaa.wgsl`,
//! `FUN_14025a590`), at the scene target's size, which a last copy stretches
//! over the frame if it is smaller. The UI is drawn over the result.
//! `spec/rules/post-process.md` has the whole chain.
//!
//! The values come from the sky's post-processing track
//! ([`openstar_vfs::sky::PostProcess`]). The login sky's live values were
//! confirmed with Frida, along with disabling the bloom in the real client,
//! which visibly dims the planet's ocean haze and the nebula.
//!
//! **PROVISIONAL**:
//! - The scene target holds values above 1 here. The client's is 8-bit like
//!   all the others of the chain (`B8G8R8A8_UNORM`, `0x1402548bd`), so the
//!   scene is cut off at 1 before the bloom and the grade: a departure.
//! - The Gaussian's tap function (`FUN_1408fc7f0`) is taken to be
//!   `exp(−x²/2σ²)`, and the bilinear pair offsets are the standard ones.
//!
//! The gamma is the user setting `ppp.gamma` (`DAT_140c40120`, default 1),
//! which `FUN_140258cc0` writes into the grade's first constant
//! ([`crate::graphics`]). The scene target may be smaller than the frame
//! (`lod.renderTargetScale`); the bloom levels and the graded frame follow it.

use anyhow::{anyhow, Result};
use ash::vk;
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, AllocationScheme, Allocator};
use gpu_allocator::MemoryLocation;
use openstar_vfs::sky::{ColorLut, PostProcess, COLOR_LUT_SIZE};
use std::sync::{Arc, Mutex};

use crate::scene::texture_barrier;

const SHADER_WGSL: &str = include_str!("post.wgsl");
const FXAA_WGSL: &str = include_str!("fxaa.wgsl");

/// The offscreen target the 3D scene is drawn into.
pub const SCENE_FORMAT: vk::Format = vk::Format::R16G16B16A16_SFLOAT;
/// The bloom chain's targets.
const BLOOM_FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;
/// The graded frame before the smoothing and the copy (the client's +0x670 and +0x678).
const FRAME_FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;
/// Blurred levels: 1/4 … 1/64 of the frame.
const LEVELS: usize = 5;
/// `FUN_140258740` blurs every level with 13 taps and σ 8/3 (`0x400aaaab`).
const BLUR_TAPS: u32 = 13;
const BLUR_SIGMA: f32 = 8.0 / 3.0;
/// Both blur draws scale by vertex colour 0x80 (`0x80808080`, and
/// `(int)(1.0 · 127.5 + 0.5)` for the second).
const BLUR_SCALE: f32 = 128.0 / 255.0;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Push {
    step: [f32; 2],
    pad: [f32; 2],
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
}

impl Push {
    fn bytes(&self) -> &[u8] {
        // SAFETY: plain `repr(C)` floats.
        unsafe { std::slice::from_raw_parts((self as *const Push).cast(), std::mem::size_of::<Push>()) }
    }
}

/// The blur's centre weight and three (offset, weight) bilinear pairs, as
/// `FUN_140257d20` builds them: σ is capped at `(4·(pairs) + 1) / 6` and
/// floored at 5/6, the centre weight is `2 / (√(2π)·σ)`, and each pair
/// merges taps `i` and `i + 1` (i = 1, 3, 5) into one bilinear sample. The
/// weights sum to about 2; the draw's 128/255 scale brings that back to 1.
fn blur_kernel() -> (f32, [f32; 3], [f32; 3]) {
    let pairs = ((BLUR_TAPS.max(5) - 1) >> 2) + 1;
    let cap = ((pairs - 1) * 4 + 1) as f32 / 6.0;
    let sigma = BLUR_SIGMA.min(cap).max(5.0 / 6.0);
    let k = 2.0 / ((2.0 * std::f32::consts::PI).sqrt() * sigma);
    let g = |x: f32| (-(x * x) / (2.0 * sigma * sigma)).exp();
    let (mut offsets, mut weights) = ([0.0; 3], [0.0; 3]);
    for (n, i) in [1.0f32, 3.0, 5.0].into_iter().enumerate() {
        let (e1, e2) = (g(i), g(i + 1.0));
        offsets[n] = i + e2 / (e1 + e2);
        weights[n] = (e1 + e2) * k;
    }
    (k, offsets, weights)
}

/// The options of the chain ([`crate::graphics`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostOptions {
    /// `ppp.gamma`.
    pub gamma: f32,
    /// `ppp.cc`: look the grade up in the skies' colour correction.
    pub color_correction: bool,
    /// `fxaa.preset` while `fxaa.enable` is on.
    pub fxaa: Option<u32>,
}

impl PostOptions {
    /// Nothing but the grade.
    pub const NONE: PostOptions = PostOptions { gamma: 1.0, color_correction: false, fxaa: None };
}

/// What tells `FxaaPS.sho`'s variants 0 to 5 apart, one for each value of `fxaa.preset`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct FxaaPreset {
    /// A texel is smoothed from this contrast with its neighbours, as a share of the brightest of them, and from this.
    threshold: f32,
    threshold_min: f32,
    /// The most a texel is blurred, and whether over nine texels or five.
    blur: f32,
    nine: bool,
    /// The search along the edge, in texels: the first step, the others and how many.
    first: f32,
    step: f32,
    steps: u32,
}

const FXAA_PRESETS: [FxaaPreset; 6] = {
    const LOW: FxaaPreset = FxaaPreset {
        threshold: 0.25, threshold_min: 1.0 / 12.0, blur: 2.0 / 3.0, nine: false, first: 2.5, step: 4.0, steps: 2,
    };
    const MID: FxaaPreset = FxaaPreset {
        threshold: 0.125, threshold_min: 1.0 / 16.0, blur: 0.75, nine: true, first: 2.0, step: 3.0, steps: 4,
    };
    const HIGH: FxaaPreset = FxaaPreset { threshold_min: 1.0 / 24.0, first: 1.0, step: 1.0, steps: 16, ..MID };
    [
        LOW,
        MID,
        FxaaPreset { first: 1.5, step: 2.0, steps: 8, ..HIGH },
        HIGH,
        FxaaPreset { steps: 24, ..HIGH },
        FxaaPreset { steps: 32, ..HIGH },
    ]
};

/// `fxaa.wgsl`'s constants for a frame of `extent`.
fn fxaa_push(preset: u32, extent: vk::Extent2D) -> Push {
    let p = FXAA_PRESETS[(preset as usize).min(FXAA_PRESETS.len() - 1)];
    Push {
        step: [1.0 / extent.width as f32, 1.0 / extent.height as f32],
        a: [p.threshold, p.threshold_min, p.blur, if p.nine { 1.0 } else { 0.0 }],
        b: [p.first, p.step, p.steps as f32, 0.0],
        ..Push::default()
    }
}

/// Where the passes after the grade draw: the graded frame goes straight to the output when there is nothing left to
/// do to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AfterGrade {
    smooth: bool,
    /// The scene is smaller than the output, so a copy stretches it.
    stretch: bool,
}

impl AfterGrade {
    fn of(options: &PostOptions, scene: vk::Extent2D, output: vk::Extent2D) -> AfterGrade {
        AfterGrade { smooth: options.fxaa.is_some(), stretch: scene != output }
    }
}

struct Target {
    image: vk::Image,
    view: vk::ImageView,
    allocation: Option<Allocation>,
    extent: vk::Extent2D,
}

/// The targets and their descriptor sets, rebuilt with the swapchain.
struct Targets {
    scene: Target,
    half: Target,
    quarter: Target,
    levels: Vec<Target>,
    temps: Vec<Target>,
    acc: Target,
    /// The graded frame, and the smoothed one before it is stretched.
    graded: Target,
    smoothed: Target,
    set_down_encode: vk::DescriptorSet,
    set_down_quarter: vk::DescriptorSet,
    set_bright: vk::DescriptorSet,
    /// Level k's horizontal blur (level → temp) and vertical blur (temp → level).
    set_blur: Vec<(vk::DescriptorSet, vk::DescriptorSet)>,
    /// Level k (k ≥ 1) downsampled from level k − 1.
    set_down_level: Vec<vk::DescriptorSet>,
    set_acc: vk::DescriptorSet,
    set_final: vk::DescriptorSet,
    set_graded: vk::DescriptorSet,
    set_smoothed: vk::DescriptorSet,
}

struct Pipelines {
    down_encode: vk::Pipeline,
    down: vk::Pipeline,
    bright: vk::Pipeline,
    blur: vk::Pipeline,
    acc: vk::Pipeline,
    /// The grade without and with the colour correction, into the output and into the graded frame.
    final_: [vk::Pipeline; 2],
    final_graded: [vk::Pipeline; 2],
    /// The smoothing into the output and into the smoothed frame, and the copy into the output.
    fxaa: vk::Pipeline,
    fxaa_smoothed: vk::Pipeline,
    copy: vk::Pipeline,
}

impl Pipelines {
    fn all(&self) -> impl Iterator<Item = vk::Pipeline> {
        [self.down_encode, self.down, self.bright, self.blur, self.acc, self.fxaa, self.fxaa_smoothed, self.copy]
            .into_iter()
            .chain(self.final_)
            .chain(self.final_graded)
    }
}

pub struct PostChain {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pool: vk::DescriptorPool,
    sampler: vk::Sampler,
    pipelines: Pipelines,
    targets: Option<Targets>,
    correction: Correction,
}

/// Descriptor sets per [`Targets`]: encode, quarter, bright, 2 per level,
/// one per level after the first, acc, final, graded, smoothed.
const SETS: u32 = 3 + 2 * LEVELS as u32 + (LEVELS as u32 - 1) + 4;

impl PostChain {
    pub fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        output_format: vk::Format,
        extent: vk::Extent2D,
    ) -> Result<PostChain> {
        let mut bindings: Vec<_> = (0..5)
            .map(|b| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(b)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            })
            .collect();
        bindings.push(
            vk::DescriptorSetLayoutBinding::default()
                .binding(5)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        );
        let set_layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?
        };
        let push_range = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(std::mem::size_of::<Push>() as u32)];
        let correction = Correction::new(device, allocator)?;
        let set_layouts = [set_layout, correction.set_layout];
        let layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&set_layouts)
                    .push_constant_ranges(&push_range),
                None,
            )?
        };
        let sizes = [
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(SETS * 5),
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLER)
                .descriptor_count(SETS),
        ];
        let pool = unsafe {
            device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default().max_sets(SETS).pool_sizes(&sizes),
                None,
            )?
        };
        let sampler = unsafe {
            device.create_sampler(
                &vk::SamplerCreateInfo::default()
                    .mag_filter(vk::Filter::LINEAR)
                    .min_filter(vk::Filter::LINEAR)
                    .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                    .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .max_lod(0.0),
                None,
            )?
        };

        let module = compile(device, "post", SHADER_WGSL)?;
        let smoothing = compile(device, "fxaa", FXAA_WGSL)?;
        let build = |entry: &std::ffi::CStr, format| build_pipeline(device, layout, module, module, entry, format);
        let build_smooth =
            |entry: &std::ffi::CStr, format| build_pipeline(device, layout, module, smoothing, entry, format);
        let build_final =
            |format| -> Result<_> { Ok([build(c"fs_final", format)?, build(c"fs_final_corrected", format)?]) };
        let pipelines = (|| -> Result<Pipelines> {
            Ok(Pipelines {
                down_encode: build(c"fs_down_encode", BLOOM_FORMAT)?,
                down: build(c"fs_down", BLOOM_FORMAT)?,
                bright: build(c"fs_bright", BLOOM_FORMAT)?,
                blur: build(c"fs_blur", BLOOM_FORMAT)?,
                acc: build(c"fs_acc", BLOOM_FORMAT)?,
                final_: build_final(output_format)?,
                final_graded: build_final(FRAME_FORMAT)?,
                fxaa: build_smooth(c"fs_fxaa", output_format)?,
                fxaa_smoothed: build_smooth(c"fs_fxaa", FRAME_FORMAT)?,
                copy: build_smooth(c"fs_copy", output_format)?,
            })
        })();
        unsafe {
            device.destroy_shader_module(module, None);
            device.destroy_shader_module(smoothing, None);
        }

        let mut chain = PostChain {
            device: device.clone(),
            allocator: Arc::clone(allocator),
            set_layout,
            layout,
            pool,
            sampler,
            pipelines: pipelines?,
            targets: None,
            correction,
        };
        chain.resize(extent)?;
        Ok(chain)
    }

    /// The view the scene pass renders into.
    pub fn scene_view(&self) -> vk::ImageView {
        self.targets.as_ref().expect("targets exist after new").scene.view
    }

    /// Its image, for passes that read it between draws.
    pub fn scene_image(&self) -> vk::Image {
        self.targets.as_ref().expect("targets exist after new").scene.image
    }

    /// Rebuild the targets for a new frame size. The caller has waited for
    /// the device to go idle.
    pub fn resize(&mut self, extent: vk::Extent2D) -> Result<()> {
        self.destroy_targets();
        let make = |shift: u32, format, name: &str| {
            let e = vk::Extent2D {
                width: (extent.width >> shift).max(1),
                height: (extent.height >> shift).max(1),
            };
            create_target(&self.device, &self.allocator, e, format, name)
        };
        let scene = make(0, SCENE_FORMAT, "post.scene")?;
        let half = make(1, BLOOM_FORMAT, "post.half")?;
        let quarter = make(2, BLOOM_FORMAT, "post.quarter")?;
        let mut levels = Vec::new();
        let mut temps = Vec::new();
        for k in 0..LEVELS as u32 {
            levels.push(make(2 + k, BLOOM_FORMAT, "post.level")?);
            temps.push(make(2 + k, BLOOM_FORMAT, "post.blur_temp")?);
        }
        let acc = make(2, BLOOM_FORMAT, "post.bloom")?;
        let graded = make(0, FRAME_FORMAT, "post.graded")?;
        let smoothed = make(0, FRAME_FORMAT, "post.smoothed")?;

        let layouts = vec![self.set_layout; SETS as usize];
        let mut sets = unsafe {
            self.device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(self.pool)
                    .set_layouts(&layouts),
            )?
        }
        .into_iter();
        // Unused bindings point at the scene, which stays readable throughout.
        let mut write = |inputs: &[vk::ImageView]| -> vk::DescriptorSet {
            let set = sets.next().expect("SETS covers every pass");
            let infos: Vec<[vk::DescriptorImageInfo; 1]> = (0..5)
                .map(|b| {
                    [vk::DescriptorImageInfo::default()
                        .image_view(inputs.get(b).copied().unwrap_or(scene.view))
                        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)]
                })
                .collect();
            let sampler = [vk::DescriptorImageInfo::default().sampler(self.sampler)];
            let mut writes: Vec<_> = infos
                .iter()
                .enumerate()
                .map(|(b, info)| {
                    vk::WriteDescriptorSet::default()
                        .dst_set(set)
                        .dst_binding(b as u32)
                        .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                        .image_info(info)
                })
                .collect();
            writes.push(
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(5)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&sampler),
            );
            unsafe { self.device.update_descriptor_sets(&writes, &[]) };
            set
        };
        let set_down_encode = write(&[scene.view]);
        let set_down_quarter = write(&[half.view]);
        let set_bright = write(&[quarter.view]);
        let set_blur = (0..LEVELS).map(|k| (write(&[levels[k].view]), write(&[temps[k].view]))).collect();
        let set_down_level = (1..LEVELS).map(|k| write(&[levels[k - 1].view])).collect();
        let level_views: Vec<_> = levels.iter().map(|t| t.view).collect();
        let set_acc = write(&level_views);
        let set_final = write(&[scene.view, acc.view]);
        let set_graded = write(&[graded.view]);
        let set_smoothed = write(&[smoothed.view]);

        self.targets = Some(Targets {
            scene,
            half,
            quarter,
            levels,
            temps,
            acc,
            graded,
            smoothed,
            set_down_encode,
            set_down_quarter,
            set_bright,
            set_blur,
            set_down_level,
            set_acc,
            set_final,
            set_graded,
            set_smoothed,
        });
        Ok(())
    }

    /// Before the scene pass: the scene target becomes a colour attachment
    /// (last frame's contents are discarded; the pass clears it).
    pub fn begin_scene(&self, cb: vk::CommandBuffer) {
        let t = self.targets.as_ref().expect("targets exist after new");
        barrier(
            &self.device, cb, t.scene.image,
            vk::ImageLayout::UNDEFINED, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::AccessFlags::empty(), vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::PipelineStageFlags::FRAGMENT_SHADER, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
        );
    }

    /// After the scene pass: bloom, the grade and the smoothing into `output`
    /// (a colour attachment of `extent`, left in that layout for the UI
    /// pass). `lut` is the skies' colour correction, `None` for a scene
    /// whose skies have none. `mark` is told as each part ends.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        cb: vk::CommandBuffer,
        post: &PostProcess,
        lut: Option<&Arc<ColorLut>>,
        options: &PostOptions,
        output: vk::ImageView,
        extent: vk::Extent2D,
        mark: &dyn Fn(&'static str),
    ) {
        if options.color_correction {
            self.correction.set(cb, lut);
        }
        let t = self.targets.as_ref().expect("targets exist after new");
        let p = &self.pipelines;
        to_read(&self.device, cb, t.scene.image);

        let none = Push::default();
        self.pass(cb, &t.half, p.down_encode, t.set_down_encode, &none);
        self.pass(cb, &t.quarter, p.down, t.set_down_quarter, &none);
        let bright = Push { a: [post.bloom_threshold, post.bloom_power, 0.0, 0.0], ..none };
        self.pass(cb, &t.levels[0], p.bright, t.set_bright, &bright);

        let (centre, offsets, weights) = blur_kernel();
        for k in 0..LEVELS {
            if k > 0 {
                self.pass(cb, &t.levels[k], p.down, t.set_down_level[k - 1], &none);
            }
            let e = t.levels[k].extent;
            let texel = [1.0 / e.width as f32, 1.0 / e.height as f32];
            let blur = |step| Push {
                step,
                a: [centre, BLUR_SCALE, 0.0, 0.0],
                b: [offsets[0], offsets[1], offsets[2], 0.0],
                c: [weights[0], weights[1], weights[2], 0.0],
                ..none
            };
            self.pass(cb, &t.temps[k], p.blur, t.set_blur[k].0, &blur([texel[0], 0.0]));
            self.pass(cb, &t.levels[k], p.blur, t.set_blur[k].1, &blur([0.0, texel[1]]));
        }
        // The intensity reaches AccPS as a byte vertex colour.
        let intensity = (post.bloom_intensity.clamp(0.0, 1.0) * 255.0 + 0.5).floor() / 255.0;
        self.pass(cb, &t.acc, p.acc, t.set_acc, &Push { a: [intensity, 0.0, 0.0, 0.0], ..none });

        let grade = Push {
            a: [post.saturation, post.contrast, post.brightness, post.exponent],
            b: [post.tint[0], post.tint[1], post.tint[2], options.gamma],
            c: [
                post.tint[0] * post.pivot_scale,
                post.tint[1] * post.pivot_scale,
                post.tint[2] * post.pivot_scale,
                0.0,
            ],
            ..none
        };
        let corrected = usize::from(options.color_correction);
        if options.color_correction {
            unsafe {
                self.device.cmd_bind_descriptor_sets(
                    cb, vk::PipelineBindPoint::GRAPHICS, self.layout, 1, &[self.correction.descriptors], &[],
                );
            }
        }
        let after = AfterGrade::of(options, t.scene.extent, extent);
        if after == (AfterGrade { smooth: false, stretch: false }) {
            self.draw(cb, output, extent, p.final_[corrected], t.set_final, &grade);
            mark("gpu post");
            return;
        }
        self.pass(cb, &t.graded, p.final_graded[corrected], t.set_final, &grade);
        mark("gpu post");
        let smooth = fxaa_push(options.fxaa.unwrap_or_default(), t.graded.extent);
        match (after.smooth, after.stretch) {
            (true, false) => self.draw(cb, output, extent, p.fxaa, t.set_graded, &smooth),
            (true, true) => {
                self.pass(cb, &t.smoothed, p.fxaa_smoothed, t.set_graded, &smooth);
                self.draw(cb, output, extent, p.copy, t.set_smoothed, &none);
            }
            (false, _) => self.draw(cb, output, extent, p.copy, t.set_graded, &none),
        }
        mark("gpu fxaa");
    }

    /// One full-screen draw into `target`, which is then left readable.
    fn pass(&self, cb: vk::CommandBuffer, target: &Target, pipeline: vk::Pipeline, set: vk::DescriptorSet, push: &Push) {
        barrier(
            &self.device, cb, target.image,
            vk::ImageLayout::UNDEFINED, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::AccessFlags::empty(), vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::PipelineStageFlags::FRAGMENT_SHADER, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
        );
        self.draw(cb, target.view, target.extent, pipeline, set, push);
        to_read(&self.device, cb, target.image);
    }

    fn draw(
        &self,
        cb: vk::CommandBuffer,
        view: vk::ImageView,
        extent: vk::Extent2D,
        pipeline: vk::Pipeline,
        set: vk::DescriptorSet,
        push: &Push,
    ) {
        let attachment = [vk::RenderingAttachmentInfo::default()
            .image_view(view)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::DONT_CARE)
            .store_op(vk::AttachmentStoreOp::STORE)];
        let area = vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent };
        let info = vk::RenderingInfo::default().render_area(area).layer_count(1).color_attachments(&attachment);
        let d = &self.device;
        unsafe {
            d.cmd_begin_rendering(cb, &info);
            d.cmd_set_viewport(
                cb,
                0,
                &[vk::Viewport {
                    x: 0.0,
                    y: 0.0,
                    width: extent.width as f32,
                    height: extent.height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                }],
            );
            d.cmd_set_scissor(cb, 0, &[area]);
            d.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pipeline);
            d.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, self.layout, 0, &[set], &[]);
            d.cmd_push_constants(cb, self.layout, vk::ShaderStageFlags::FRAGMENT, 0, push.bytes());
            d.cmd_draw(cb, 3, 1, 0, 0);
            d.cmd_end_rendering(cb);
        }
    }

    fn destroy_targets(&mut self) {
        let Some(t) = self.targets.take() else { return };
        unsafe {
            let _ = self.device.reset_descriptor_pool(self.pool, vk::DescriptorPoolResetFlags::empty());
        }
        let all = [t.scene, t.half, t.quarter, t.acc, t.graded, t.smoothed].into_iter().chain(t.levels).chain(t.temps);
        let mut allocator = self.allocator.lock().unwrap();
        for mut target in all {
            unsafe {
                self.device.destroy_image_view(target.view, None);
                self.device.destroy_image(target.image, None);
            }
            if let Some(a) = target.allocation.take() {
                let _ = allocator.free(a);
            }
        }
    }
}

impl Drop for PostChain {
    fn drop(&mut self) {
        self.destroy_targets();
        self.correction.destroy(&self.allocator);
        unsafe {
            for pipeline in self.pipelines.all() {
                self.device.destroy_pipeline(pipeline, None);
            }
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
            self.device.destroy_descriptor_pool(self.pool, None);
            self.device.destroy_sampler(self.sampler, None);
        }
    }
}

/// The skies' colour correction as a volume texture, rewritten when it changes.
struct Correction {
    device: ash::Device,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    descriptors: vk::DescriptorSet,
    image: vk::Image,
    view: vk::ImageView,
    staging: vk::Buffer,
    allocations: Vec<Allocation>,
    /// The cube it holds; `None` before the first.
    shown: Option<Arc<ColorLut>>,
    identity: Arc<ColorLut>,
}

impl Correction {
    fn new(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) -> Result<Correction> {
        let side = COLOR_LUT_SIZE as u32;
        let identity = Arc::new(ColorLut::identity());
        let binding = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)];
        let size =
            [vk::DescriptorPoolSize::default().ty(vk::DescriptorType::SAMPLED_IMAGE).descriptor_count(1)];
        let mut allocations = Vec::new();
        let mut allocate = |name, requirements, linear| -> Result<(vk::DeviceMemory, u64)> {
            let a = allocator
                .lock()
                .unwrap()
                .allocate(&AllocationCreateDesc {
                    name,
                    requirements,
                    location: MemoryLocation::GpuOnly,
                    linear,
                    allocation_scheme: AllocationScheme::GpuAllocatorManaged,
                })
                .map_err(|e| anyhow!("allocate {name}: {e}"))?;
            let at = (unsafe { a.memory() }, a.offset());
            allocations.push(a);
            Ok(at)
        };
        unsafe {
            let image = device.create_image(
                &vk::ImageCreateInfo::default()
                    .image_type(vk::ImageType::TYPE_3D)
                    .format(vk::Format::R8G8B8A8_UNORM)
                    .extent(vk::Extent3D { width: side, height: side, depth: side })
                    .mip_levels(1)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
                    .initial_layout(vk::ImageLayout::UNDEFINED),
                None,
            )?;
            let (memory, offset) = allocate("post.color_lut", device.get_image_memory_requirements(image), false)?;
            device.bind_image_memory(image, memory, offset)?;
            let staging = device.create_buffer(
                &vk::BufferCreateInfo::default()
                    .size(identity.rgba().len() as u64)
                    .usage(vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::TRANSFER_SRC),
                None,
            )?;
            let needs = device.get_buffer_memory_requirements(staging);
            let (memory, offset) = allocate("post.color_lut_staging", needs, true)?;
            device.bind_buffer_memory(staging, memory, offset)?;
            let view = device.create_image_view(
                &vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_3D)
                    .format(vk::Format::R8G8B8A8_UNORM)
                    .subresource_range(colour_range()),
                None,
            )?;
            let set_layout = device
                .create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&binding), None)?;
            let pool = device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&size),
                None,
            )?;
            let set_layouts = [set_layout];
            let descriptors = device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&set_layouts),
            )?[0];
            let info = [vk::DescriptorImageInfo::default()
                .image_view(view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let write = vk::WriteDescriptorSet::default()
                .dst_set(descriptors)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&info);
            device.update_descriptor_sets(&[write], &[]);
            Ok(Correction {
                device: device.clone(),
                set_layout,
                pool,
                descriptors,
                image,
                view,
                staging,
                allocations,
                shown: None,
                identity,
            })
        }
    }

    /// Hold `lut`, or the cube that changes nothing. Recorded outside a pass, after the frames that read the old one.
    fn set(&mut self, cb: vk::CommandBuffer, lut: Option<&Arc<ColorLut>>) {
        let lut = lut.unwrap_or(&self.identity);
        if self.shown.as_ref().is_some_and(|s| Arc::ptr_eq(s, lut)) {
            return;
        }
        let (d, side) = (&self.device, COLOR_LUT_SIZE as u32);
        let old = match self.shown {
            Some(_) => vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            None => vk::ImageLayout::UNDEFINED,
        };
        let memory = |src, dst| [vk::MemoryBarrier::default().src_access_mask(src).dst_access_mask(dst)];
        let copy = vk::BufferImageCopy::default()
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            })
            .image_extent(vk::Extent3D { width: side, height: side, depth: side });
        let transfer = vk::PipelineStageFlags::TRANSFER;
        let flags = vk::DependencyFlags::empty();
        let (read, written) = (vk::AccessFlags::TRANSFER_READ, vk::AccessFlags::TRANSFER_WRITE);
        unsafe {
            d.cmd_pipeline_barrier(cb, transfer, transfer, flags, &memory(read, written), &[], &[]);
            d.cmd_update_buffer(cb, self.staging, 0, lut.rgba());
            d.cmd_pipeline_barrier(cb, transfer, transfer, flags, &memory(written, read), &[], &[]);
            barrier(
                d, cb, self.image,
                old, vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                vk::AccessFlags::SHADER_READ, written,
                vk::PipelineStageFlags::FRAGMENT_SHADER, transfer,
            );
            d.cmd_copy_buffer_to_image(cb, self.staging, self.image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[copy]);
            barrier(
                d, cb, self.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                written, vk::AccessFlags::SHADER_READ,
                transfer, vk::PipelineStageFlags::FRAGMENT_SHADER,
            );
        }
        self.shown = Some(Arc::clone(lut));
    }

    fn destroy(&mut self, allocator: &Mutex<Allocator>) {
        unsafe {
            self.device.destroy_descriptor_pool(self.pool, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
            self.device.destroy_image_view(self.view, None);
            self.device.destroy_image(self.image, None);
            self.device.destroy_buffer(self.staging, None);
        }
        let mut allocator = allocator.lock().unwrap();
        for a in self.allocations.drain(..) {
            let _ = allocator.free(a);
        }
    }
}

fn create_target(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    extent: vk::Extent2D,
    format: vk::Format,
    name: &str,
) -> Result<Target> {
    let image = unsafe {
        device.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D { width: extent.width, height: extent.height, depth: 1 })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )?
    };
    let requirements = unsafe { device.get_image_memory_requirements(image) };
    let allocation = allocator
        .lock()
        .unwrap()
        .allocate(&AllocationCreateDesc {
            name,
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: AllocationScheme::GpuAllocatorManaged,
        })
        .map_err(|e| anyhow!("allocate {name}: {e}"))?;
    unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };
    let view = unsafe {
        device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(colour_range()),
            None,
        )?
    };
    Ok(Target { image, view, allocation: Some(allocation), extent })
}

fn colour_range() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange {
        aspect_mask: vk::ImageAspectFlags::COLOR,
        base_mip_level: 0,
        level_count: 1,
        base_array_layer: 0,
        layer_count: 1,
    }
}

/// A drawn target becomes readable by the next passes' fragment shaders.
fn to_read(device: &ash::Device, cb: vk::CommandBuffer, image: vk::Image) {
    barrier(
        device, cb, image,
        vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        vk::AccessFlags::COLOR_ATTACHMENT_WRITE, vk::AccessFlags::SHADER_READ,
        vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags::FRAGMENT_SHADER,
    );
}

#[allow(clippy::too_many_arguments)]
fn barrier(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
    src_access: vk::AccessFlags,
    dst_access: vk::AccessFlags,
    src_stage: vk::PipelineStageFlags,
    dst_stage: vk::PipelineStageFlags,
) {
    texture_barrier(device, cb, image, colour_range(), old, new, src_access, dst_access, src_stage, dst_stage);
}

fn compile(device: &ash::Device, name: &str, wgsl: &str) -> Result<vk::ShaderModule> {
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| anyhow!("{name} WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("{name} WGSL validate: {e}"))?;
    let spv = naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("{name} SPIR-V emit: {e}"))?;
    Ok(unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spv), None)? })
}

fn build_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    vs_module: vk::ShaderModule,
    fs_module: vk::ShaderModule,
    fs_name: &std::ffi::CStr,
    format: vk::Format,
) -> Result<vk::Pipeline> {
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vs_module)
            .name(c"vs_main"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(fs_module)
            .name(fs_name),
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
    let input_assembly =
        vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);
    let multisample =
        vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default();
    let blend_attachment = [vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)
        .blend_enable(false)];
    let blend_state = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_attachment);
    let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
    let formats = [format];
    let mut rendering = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formats);
    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&blend_state)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);
    let pipeline = unsafe {
        device
            .create_graphics_pipelines(vk::PipelineCache::null(), &[info], None)
            .map_err(|(_, e)| anyhow!("create post pipeline: {e}"))?[0]
    };
    Ok(pipeline)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kernel's weights sum to about 2 (the draw's 128/255 scale makes
    /// the blur preserve brightness), and each pair's offset lies between
    /// its two taps.
    #[test]
    fn blur_kernel_is_normalised_by_its_scale() {
        let (centre, offsets, weights) = blur_kernel();
        let total = (centre + 2.0 * weights.iter().sum::<f32>()) * BLUR_SCALE;
        assert!((total - 1.0).abs() < 0.01, "total {total}");
        for (o, i) in offsets.iter().zip([1.0, 3.0, 5.0]) {
            assert!(*o > i && *o < i + 1.0);
        }
    }

    #[test]
    fn the_shaders_are_valid() {
        for wgsl in [SHADER_WGSL, FXAA_WGSL] {
            let module = naga::front::wgsl::parse_str(wgsl).unwrap();
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
                .validate(&module)
                .unwrap();
        }
    }

    /// The constants of `FxaaPS.sho`'s variants.
    #[test]
    fn the_presets_are_the_shaders_variants() {
        let e = vk::Extent2D { width: 1920, height: 1080 };
        let push = fxaa_push(0, e);
        assert_eq!((push.step, push.a), ([1.0 / 1920.0, 1.0 / 1080.0], [0.25, 1.0 / 12.0, 2.0 / 3.0, 0.0]));
        let search: Vec<_> = (0..7).map(|p| fxaa_push(p, e).b).map(|b| (b[0], b[1], b[2])).collect();
        let (last, first) = (search[6], &search[..6]);
        assert_eq!(
            first,
            [(2.5, 4.0, 2.0), (2.0, 3.0, 4.0), (1.5, 2.0, 8.0), (1.0, 1.0, 16.0), (1.0, 1.0, 24.0), (1.0, 1.0, 32.0)]
        );
        assert_eq!(last, first[5]);
        assert_eq!(fxaa_push(1, e).a, [0.125, 1.0 / 16.0, 0.75, 1.0]);
        assert!((2..6).all(|p| fxaa_push(p, e).a == [0.125, 1.0 / 24.0, 0.75, 1.0]));
    }

    #[test]
    fn a_smaller_scene_is_stretched_last() {
        let (full, half) = (vk::Extent2D { width: 1920, height: 1080 }, vk::Extent2D { width: 960, height: 540 });
        let smooth = PostOptions { fxaa: Some(3), ..PostOptions::NONE };
        assert_eq!(AfterGrade::of(&PostOptions::NONE, full, full), AfterGrade { smooth: false, stretch: false });
        assert_eq!(AfterGrade::of(&PostOptions::NONE, half, full), AfterGrade { smooth: false, stretch: true });
        assert_eq!(AfterGrade::of(&smooth, full, full), AfterGrade { smooth: true, stretch: false });
        assert_eq!(AfterGrade::of(&smooth, half, full), AfterGrade { smooth: true, stretch: true });
    }
}
