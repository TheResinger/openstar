//! Draws the full screen effects ([`crate::screen_fx`], `spec/rules/full-screen-effects.md` §4) over the graded frame
//! and under the UI, as the client does (`FUN_1403ead20`, which the scene calls once its frame is done): a texture
//! stretched over the frame, alpha blended, or a model whose vertices from -1 to 1 cover it.
//!
//! The models are drawn as the spells' effect models are, with their render states, but by pipelines of the frame's
//! own format, with no depth, no fog and no shadows, and with no light: their colour is all glow, and `FS_Blind_Shutter_01_BLK`, whose glow is
//! black, is only black without any.
//!
//! **PROVISIONAL**: the light, as said; the models' particles (a few motes at the edges) are not drawn; and the order
//! of a model's submeshes is the blend groups', where the client sorts its transparents.

use super::telegraphs::telegraph_pipeline;
use super::*;

const SCREEN_WGSL: &str = include_str!("../screen.wgsl");
/// Textures and models kept at most: `FullScreenEffect.tbl` has 18 rows.
const MAX_PICTURES: u32 = 32;
/// Set 3's room: one item a model, and the blocks of its render states and skins.
const ITEM_CAPACITY: usize = 512;

/// One effect to draw, the furthest back first.
pub enum ScreenDraw {
    /// A texture by its qualified path, decoded, with its opacity.
    Texture { path: Arc<str>, texture: Arc<openstar_vfs::tex::Texture>, opacity: f32 },
    Model(EffectMeshDraw),
}

/// The full screen effects of a frame.
pub struct ScreenEffectsDraw {
    pub draws: Vec<ScreenDraw>,
    /// What the grade's saturation is multiplied by.
    pub saturation: f32,
}

/// A model's mesh, posed by the effect that shows it.
struct ScreenModel {
    mesh: Mesh,
    pool: vk::DescriptorPool,
}

/// What this frame draws, of what is uploaded.
enum Ready {
    Texture { path: Arc<str>, opacity: f32 },
    /// The model of play `id`, its item in set 3 being `draw.item`.
    Model { id: u64, draw: ItemDraw },
}

/// The pass's pipelines, textures and models.
pub(super) struct ScreenPass {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    layout: vk::PipelineLayout,
    pool: vk::DescriptorPool,
    sampler: vk::Sampler,
    quad: vk::Pipeline,
    /// The models', by blend group in [`Blend::DRAW_ORDER`].
    meshes: Vec<(Blend, vk::Pipeline)>,
    lighting: Option<SceneLighting>,
    lighting_offset: u32,
    textures: HashMap<Arc<str>, Option<(GpuImage, vk::DescriptorSet)>>,
    models: HashMap<u64, Option<ScreenModel>>,
    /// Models no effect shows any more, with the frames until none in flight reads them.
    retired: Vec<(u8, ScreenModel)>,
    draws: Vec<ScreenDraw>,
    ready: Vec<Ready>,
    pub(super) saturation: f32,
}

impl ScreenPass {
    fn new(scene: &Scene, format: vk::Format) -> Result<ScreenPass> {
        let device = &scene.device;
        // What is made so far is freed by the drop should a later step fail.
        let mut pass = ScreenPass {
            device: device.clone(),
            allocator: scene.allocator.clone(),
            layout: vk::PipelineLayout::null(),
            pool: create_descriptor_pool(device, MAX_PICTURES + 1)?,
            sampler: vk::Sampler::null(),
            quad: vk::Pipeline::null(),
            meshes: Vec::new(),
            lighting: None,
            lighting_offset: 0,
            textures: HashMap::new(),
            models: HashMap::new(),
            retired: Vec::new(),
            draws: Vec::new(),
            ready: Vec::new(),
            saturation: 1.0,
        };
        let sampler = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE);
        let push = [vk::PushConstantRange::default().stage_flags(vk::ShaderStageFlags::FRAGMENT).size(4)];
        let layouts = [scene.set_layout];
        unsafe {
            pass.sampler = device.create_sampler(&sampler, None)?;
            pass.layout = device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts).push_constant_ranges(&push),
                None,
            )?;
        }
        let code = screen_spirv()?;
        let module = unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None)? };
        let quad = telegraph_pipeline(
            device, pass.layout, module, (c"vs_screen", c"fs_screen"), format, vk::CullModeFlags::NONE,
            // 4 and 5 of `DAT_140ae8040`: SRC_ALPHA, INV_SRC_ALPHA.
            super::particle_pass::blend_state(0),
        );
        unsafe { device.destroy_shader_module(module, None) };
        pass.quad = quad?;
        let (vs, fs) = compile_shaders(device)?;
        let mut made = Ok(());
        for blend in Blend::DRAW_ORDER {
            let pipeline = build_pipeline(
                device, scene.pipeline_layout, vs, (fs, c"fs_main"), format, vk::Format::UNDEFINED, false, false,
                0.0, blend_state(blend),
            );
            match pipeline {
                Ok(p) => pass.meshes.push((blend, p)),
                Err(e) => made = Err(e),
            }
        }
        unsafe {
            device.destroy_shader_module(vs, None);
            device.destroy_shader_module(fs, None);
        }
        made?;
        pass.lighting = Some(SceneLighting::new(
            device, &scene.allocator, pass.pool, scene.lighting_set_layout, ITEM_CAPACITY, None, &scene.env_map,
            &scene.shadow_pass, &scene.light_masks, scene.texture_samplers,
        )?);
        Ok(pass)
    }

    pub(super) fn lighting_set(&self) -> Option<vk::DescriptorSet> {
        self.lighting.as_ref().map(|l| l.set)
    }

    fn free_model(&self, mut model: ScreenModel) {
        model.mesh.destroy(&self.device, &self.allocator);
        unsafe { self.device.destroy_descriptor_pool(model.pool, None) };
    }
}

impl Drop for ScreenPass {
    fn drop(&mut self) {
        let models: Vec<_> = self.models.drain().filter_map(|(_, m)| m).collect();
        for model in models.into_iter().chain(std::mem::take(&mut self.retired).into_iter().map(|(_, m)| m)) {
            self.free_model(model);
        }
        for (image, _) in self.textures.drain().filter_map(|(_, t)| t) {
            destroy_image(&self.device, &self.allocator, Some(image));
        }
        if let Some(mut l) = self.lighting.take() {
            free_buffer(&self.device, &self.allocator, &mut l.buffer);
            free_buffer(&self.device, &self.allocator, &mut l.tables);
        }
        unsafe {
            for (_, p) in self.meshes.drain(..) {
                self.device.destroy_pipeline(p, None);
            }
            self.device.destroy_pipeline(self.quad, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_sampler(self.sampler, None);
            self.device.destroy_descriptor_pool(self.pool, None);
        }
    }
}

/// No light at all.
fn darkness() -> ModelLighting {
    ModelLighting {
        sh: [[0.0; 3]; SH_COEFFICIENTS],
        dome_sh: [[0.0; 3]; SH_COEFFICIENTS],
        light_dir: [0.0, 1.0, 0.0],
        light_colour: [0.0; 3],
        sun_colour: [0.0; 3],
        post: PostProcess::NEUTRAL,
    }
}

/// Where the models are looked at from: the Z axis (`DAT_140c77880`), toward the origin.
pub fn screen_view() -> View {
    View { eye: Vec3::Z, up: Vec3::Y }
}

/// The models' projection (`DAT_140dc2490`) times their view (`DAT_140dc2400`): x and y from -1 to 1 fill the frame
/// whatever its shape, and z reaches 100 either way.
fn screen_projection() -> Mat4 {
    let View { eye, up } = screen_view();
    Mat4::orthographic_rh(-1.0, 1.0, -1.0, 1.0, -100.0, 100.0) * Mat4::look_at_rh(eye, Vec3::ZERO, up)
}

impl Scene {
    /// Set up the full screen effects' pass over a frame of `format`. Without it the world is drawn with none.
    pub fn set_up_screen_effects(&mut self, format: vk::Format) {
        match ScreenPass::new(self, format) {
            Ok(pass) => self.screen_pass = Some(pass),
            Err(e) => log::warn!("full screen effects unavailable: {e:#}"),
        }
    }

    /// The full screen effects over the world this frame.
    pub fn set_screen_effects(&mut self, effects: ScreenEffectsDraw) {
        if let Some(pass) = &mut self.screen_pass {
            pass.draws = effects.draws;
            pass.saturation = effects.saturation;
        }
    }

    /// Upload and pose what [`Scene::draw_screen_effects`] draws. Call once a frame, after the wait for the frame slot
    /// [`Scene::update`] was given.
    pub fn prepare_screen_effects(&mut self) {
        let Some(mut pass) = self.screen_pass.take() else { return };
        for (left, model) in std::mem::take(&mut pass.retired) {
            if left <= 1 {
                pass.free_model(model);
            } else {
                pass.retired.push((left - 1, model));
            }
        }
        let draws = if self.world.is_some() { std::mem::take(&mut pass.draws) } else { Vec::new() };
        let shown = |id: u64| draws.iter().any(|d| matches!(d, ScreenDraw::Model(m) if m.id == id));
        let gone: Vec<u64> = pass.models.keys().copied().filter(|&id| !shown(id)).collect();
        for id in gone {
            pass.retired.extend(pass.models.remove(&id).flatten().map(|m| (FRAMES_IN_FLIGHT as u8 + 1, m)));
        }
        pass.ready.clear();
        let mut worlds: Vec<Mat4> = Vec::new();
        for draw in draws {
            match draw {
                ScreenDraw::Texture { path, texture, opacity } => {
                    if !pass.textures.contains_key(&path) {
                        let made = self.screen_texture(&pass, &path, &texture);
                        let made = made.map_err(|e| log::warn!("full screen effect {path}: {e:#}")).ok();
                        pass.textures.insert(path.clone(), made);
                    }
                    pass.ready.push(Ready::Texture { path, opacity });
                }
                ScreenDraw::Model(m) => {
                    let made = pass.models.entry(m.id).or_insert_with(|| {
                        let made = self.screen_model(&m);
                        made.map_err(|e| log::warn!("full screen effect {}: {e:#}", m.path)).ok()
                    });
                    let Some(model) = made else { continue };
                    let stride = model.mesh.skin_stride;
                    if let Some(buffer) = &mut model.mesh.skin_buffer {
                        write_skin_buffer(buffer, self.slot, stride, &m.skin);
                    }
                    let item = worlds.len();
                    worlds.push(m.world);
                    let draw = item_draw(item, &m.states, &m.skins, &mut worlds, ITEM_CAPACITY);
                    pass.ready.push(Ready::Model { id: m.id, draw });
                }
            }
        }
        if let (Some(lighting), false) = (&mut pass.lighting, worlds.is_empty()) {
            pass.lighting_offset = lighting.write(&darkness(), None, &worlds, &ItemLooks::default(), self.slot);
        }
        self.screen_pass = Some(pass);
    }

    fn screen_texture(
        &self,
        pass: &ScreenPass,
        path: &str,
        texture: &openstar_vfs::tex::Texture,
    ) -> Result<(GpuImage, vk::DescriptorSet)> {
        let image = GpuImage::upload_rgba(
            &self.device, &self.allocator, self.queue, self.command_pool, texture.width, texture.height, &texture.rgba,
            path,
        )?;
        match allocate_texture_set(&self.device, pass.pool, self.set_layout, pass.sampler, image.view) {
            Ok(set) => Ok((image, set)),
            Err(e) => {
                destroy_image(&self.device, &self.allocator, Some(image));
                Err(e)
            }
        }
    }

    /// The effect's mesh, skinned, with its textures as the loader thread decoded them.
    fn screen_model(&self, m: &EffectMeshDraw) -> Result<ScreenModel> {
        let model = m.fx.model();
        let textures = m.fx.mesh_textures().ok_or_else(|| anyhow!("no textures"))?;
        let skins: usize = model.submeshes.iter().map(|sm| model.submesh_skins(sm).count()).sum();
        let pool = create_descriptor_pool(&self.device, world_view::sets_needed(model) + skins as u32)?;
        let mesh = build_mesh(
            &self.device, &self.allocator, self.queue, self.command_pool, pool, &self.shared_sets(), model,
            Some(textures as &dyn TextureSource), false, Mat4::IDENTITY, Vec4::ONE, Some(&m.skin), None,
            LayeredMaterials::Effect, None,
        );
        match mesh {
            Ok(mesh) => Ok(ScreenModel { mesh, pool }),
            Err(e) => {
                unsafe { self.device.destroy_descriptor_pool(pool, None) };
                Err(e)
            }
        }
    }

    /// Draw the full screen effects over `target` (the graded frame, a colour attachment, left so), outside any
    /// rendering pass.
    pub fn draw_screen_effects(&self, cb: vk::CommandBuffer, target: vk::ImageView, extent: vk::Extent2D) {
        let Some(pass) = self.screen_pass.as_ref().filter(|p| !p.ready.is_empty()) else { return };
        let device = &self.device;
        self.wait_for_colour(cb);
        let colour = [vk::RenderingAttachmentInfo::default()
            .image_view(target)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE)];
        let info = vk::RenderingInfo::default()
            .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
            .layer_count(1)
            .color_attachments(&colour);
        let View { eye, .. } = screen_view();
        unsafe {
            device.cmd_begin_rendering(cb, &info);
            set_viewport(device, cb, extent);
            for ready in &pass.ready {
                match ready {
                    Ready::Texture { path, opacity } => {
                        let Some(Some((_, set))) = pass.textures.get(path) else { continue };
                        device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pass.quad);
                        device.cmd_bind_descriptor_sets(
                            cb, vk::PipelineBindPoint::GRAPHICS, pass.layout, 0, &[*set], &[],
                        );
                        device.cmd_push_constants(
                            cb, pass.layout, vk::ShaderStageFlags::FRAGMENT, 0, &opacity.to_ne_bytes(),
                        );
                        device.cmd_draw(cb, 3, 1, 0, 0);
                    }
                    Ready::Model { id, draw } => {
                        let (Some(Some(model)), Some(lighting)) = (pass.models.get(id), &pass.lighting) else {
                            continue;
                        };
                        device.cmd_bind_descriptor_sets(
                            cb, vk::PipelineBindPoint::GRAPHICS, self.pipeline_layout, 3, &[lighting.set],
                            &[pass.lighting_offset],
                        );
                        for &(blend, pipeline) in &pass.meshes {
                            self.draw_mesh(
                                cb, &mut Bound::default(), &model.mesh, screen_projection(), Some((eye, Vec3::NEG_Z)),
                                LEGACY_LIGHT, false, vk::CullModeFlags::NONE, blend, draw.item as u32, None, Some(draw), Pass::With(pipeline),
                            );
                        }
                    }
                }
            }
            device.cmd_end_rendering(cb);
        }
        self.wait_for_colour(cb);
    }
}

fn screen_spirv() -> Result<Vec<u32>> {
    let module = naga::front::wgsl::parse_str(SCREEN_WGSL).map_err(|e| anyhow!("screen WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("screen WGSL validate: {e}"))?;
    naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("screen SPIR-V emit: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_compiles() {
        screen_spirv().unwrap();
    }

    #[test]
    fn a_model_from_minus_one_to_one_covers_the_frame() {
        let p = screen_projection();
        for (at, x, y) in [(Vec3::new(-1.0, 1.0, 0.0), -1.0, 1.0), (Vec3::new(1.0, -1.0, 0.0), 1.0, -1.0)] {
            let clip = p.project_point3(at);
            assert!((clip.x - x).abs() < 1e-6 && (clip.y - y).abs() < 1e-6);
            // As the client's: (z - 1 - near) / (far - near) from the near plane, 100 behind the eye.
            assert!((clip.z - 0.505).abs() < 1e-4, "{}", clip.z);
        }
    }
}
