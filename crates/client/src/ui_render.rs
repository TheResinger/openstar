//! Draws the window system's [`DrawList`] (openstar-ui) with Vulkan: one
//! pipeline, textured quads brought from the list's units to the window's pixels, blended by their alpha. The
//! costume windows' quads show the textures `scene/preview.rs` renders, the movies' the pictures `ui_movie.rs` uploads.
//!
//! Sprite textures (`.tex`) are decoded on a background thread (the DCT codec
//! is too slow for the render thread) and uploaded when ready; quads whose
//! texture is still loading are skipped, but for a minimap's tiles, which are
//! black. Those are freed again once the player is well away. The glyph atlas is an R8 coverage
//! texture re-uploaded whenever new glyphs were rasterised.
//!
//! All uploads and buffer replacements happen in [`UiRenderer::prepare`],
//! which the frame calls after waiting on its slot's in-flight fence. Each
//! frame slot has its own vertex buffer, and a replaced glyph atlas is freed
//! only once that slot comes round again, when no frame in flight can still
//! read it (two frames in flight, see renderer.rs).

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use ash::vk;
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, Allocator};
use gpu_allocator::MemoryLocation;
use openstar_lua::openstar_ui::draw::Corner;
use openstar_lua::openstar_ui::font::GlyphAtlas;
use openstar_lua::openstar_ui::zone_map::MAP_SIZE;
use openstar_lua::openstar_ui::{DrawList, PreviewId, Rect, TexRef};
use openstar_vfs::FileSystem;

use crate::gpu_memory::{self, LastUse};
use crate::movies::MovieView;
use crate::scene::{texture_barrier, upload_buffer, GpuBuffer, PreviewView, FRAMES_IN_FLIGHT};
use crate::ui_movie::{self, MoviePass};
use crate::ui_zone_map::ZoneMapPass;

const SHADER_WGSL: &str = include_str!("ui.wgsl");
/// Descriptor sets the pool can hold (one per loaded texture + the atlas).
const MAX_TEXTURES: u32 = 2048;
/// The minimap tiles kept: the nine around the player and as many it came from.
const MAX_MAP_TILES: usize = 18;
/// How long a texture there was no memory for is left out before it is read again.
const TRY_AGAIN: Duration = Duration::from_secs(5);
/// How long a texture stays that is not drawn, and how often it is looked for such, in seconds.
const KEEP: f32 = 300.0;
const LOOK: f32 = 5.0;

/// One vertex; must match `VsIn` in ui.wgsl.
#[repr(C)]
#[derive(Clone, Copy)]
struct UiVertex {
    pos: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    /// The part of the texture that repeats: its corner and size in UV, size 0 for none.
    tile: [f32; 4],
    /// The part of its colour the texel keeps.
    saturation: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Push {
    screen: [f32; 2],
    kind: u32,
    masked: u32,
    mask_rect: [f32; 4],
}

struct Tex {
    image: vk::Image,
    view: vk::ImageView,
    allocation: Option<Allocation>,
    set: vk::DescriptorSet,
    width: u32,
    height: u32,
}

enum TexState {
    Loading,
    Ready(Tex),
    Failed,
}

/// How a draw's texture is read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Colour,
    Glyphs,
    /// A costume window's texture, premultiplied.
    Preview,
    /// One cut out by its mask.
    MaskedPreview,
    /// A zone map's art under its hexes, whose set this is, drawn with [`ZoneMapPass`]'s pipeline.
    ZoneMap(vk::DescriptorSet),
    /// A movie's planes, whose set this is, drawn with [`MoviePass`]'s pipeline; `Push::kind` for it.
    Movie(vk::DescriptorSet, u32),
}

impl Kind {
    /// `Push::kind` in ui.wgsl; the zone map's own shader does not read it.
    fn code(self) -> u32 {
        match self {
            Kind::Colour | Kind::ZoneMap(_) => 0,
            Kind::Glyphs => 1,
            Kind::Preview => 2,
            Kind::MaskedPreview => 3,
            Kind::Movie(_, code) => code,
        }
    }
}

struct Draw {
    first: u32,
    count: u32,
    set: vk::DescriptorSet,
    kind: Kind,
    /// Where the alpha mask that `set` has goes on the screen, corner and size, when one cuts this out; for a movie,
    /// where its picture goes in its window, its two corners.
    mask: Option<[f32; 4]>,
}

/// A costume window's texture and its mask, as a descriptor set is made for them.
type PreviewKey = (PreviewId, u64, Option<Arc<str>>);

/// A texture read by the loader thread, by path.
type Decoded = (Arc<str>, Option<openstar_vfs::tex::Levels>);

/// How far a glyph of a scaled UI goes to lie on whole pixels, where the filter leaves it as sharp as it was made. Only one
/// drawn at its own size does, a texel to the pixel; the solid fills from the same texture stay where they are.
fn to_texels((x0, y0, x1, y1): (f32, f32, f32, f32), src: &Rect) -> (f32, f32) {
    let own_size = (x1 - x0 - src.width()).abs() < 0.01 && (y1 - y0 - src.height()).abs() < 0.01;
    if !own_size || (src.right <= 2.0 && src.bottom <= 2.0) {
        return (0.0, 0.0);
    }
    // By the bitmap's corner, which clipping leaves alone.
    let off = |at: f32, texel: f32| (at - texel).round() - (at - texel);
    (off(x0, src.left), off(y0, src.top))
}

pub struct UiRenderer {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    zone_map: ZoneMapPass,
    movies: MoviePass,
    sampler: vk::Sampler,
    pool: vk::DescriptorPool,
    atlas: Option<Tex>,
    /// The rows of the glyph atlas the GPU does not have yet, the first and past the last; the buffer that has them for this
    /// frame's [`copy`](Self::copy); and each slot's buffers, freed as `retired` is.
    atlas_stale: Option<(u32, u32)>,
    atlas_next: Option<GpuBuffer>,
    atlas_staging: [Vec<GpuBuffer>; FRAMES_IN_FLIGHT],
    textures: HashMap<Arc<str>, TexState>,
    /// Those of `textures` there was no memory for, and since when.
    short: Vec<(Arc<str>, Instant)>,
    requests: Option<Sender<Arc<str>>>,
    decoded: Option<Receiver<Decoded>>,
    /// Each frame slot's vertex buffer and its capacity in bytes.
    vertices: [Option<(GpuBuffer, usize)>; FRAMES_IN_FLIGHT],
    /// The slot [`UiRenderer::prepare`] last built.
    slot: usize,
    /// Textures replaced in each slot, freed when that slot is prepared again.
    retired: [Vec<Tex>; FRAMES_IN_FLIGHT],
    /// The drawn costume windows' sets, and those no longer drawn, freed as `retired` is.
    previews: HashMap<PreviewKey, vk::DescriptorSet>,
    retired_sets: [Vec<vk::DescriptorSet>; FRAMES_IN_FLIGHT],
    /// The sets of the textures drawn through an alpha mask, by the texture's own set and the mask.
    masked: HashMap<(vk::DescriptorSet, Arc<str>), vk::DescriptorSet>,
    /// The minimap tiles in `textures`.
    map_tiles: HashSet<Arc<str>>,
    /// Since when, and when each of `textures` was last seen drawn.
    start: Instant,
    looked: f32,
    used: LastUse<Arc<str>>,
    draws: Vec<Draw>,
    /// The first of `draws` that lies over what the list turned to grey ([`DrawList::greyed_so_far`]); past the last
    /// without any.
    over: usize,
    /// The frame's vertices, kept for their memory: with many nameplates there are megabytes.
    built: Vec<UiVertex>,
}

impl UiRenderer {
    pub fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        color_format: vk::Format,
        fs: Option<Arc<FileSystem>>,
    ) -> Result<Self> {
        let module = compile(device, SHADER_WGSL)?;

        let bindings = [
            vk::DescriptorSetLayoutBinding::default()
                .binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(1)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(2)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        ];
        let set_layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?
        };
        let push_range = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(std::mem::size_of::<Push>() as u32)];
        let set_layouts = [set_layout];
        let layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&set_layouts)
                    .push_constant_ranges(&push_range),
                None,
            )?
        };
        let pipeline = build_pipeline(device, layout, module, color_format);
        unsafe { device.destroy_shader_module(module, None) };
        let pipeline = pipeline?;
        let zone_map = ZoneMapPass::new(device, set_layout, push_range[0], color_format)?;
        let movies = MoviePass::new(device, set_layout, push_range[0], color_format)?;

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
        let sizes = [
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(MAX_TEXTURES * 2),
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLER)
                .descriptor_count(MAX_TEXTURES),
        ];
        let pool = unsafe {
            device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
                    .max_sets(MAX_TEXTURES)
                    .pool_sizes(&sizes),
                None,
            )?
        };

        let (requests, decoded) = match fs {
            Some(fs) => {
                let (req_tx, req_rx) = channel::<Arc<str>>();
                let (out_tx, out_rx) = channel::<Decoded>();
                std::thread::Builder::new()
                    .name("ui-textures".into())
                    .spawn(move || {
                        while let Ok(path) = req_rx.recv() {
                            let result = decode_texture(&fs, &path);
                            if out_tx.send((path, result)).is_err() {
                                break;
                            }
                        }
                    })?;
                (Some(req_tx), Some(out_rx))
            }
            None => (None, None),
        };

        Ok(Self {
            device: device.clone(),
            allocator: Arc::clone(allocator),
            set_layout,
            layout,
            pipeline,
            zone_map,
            movies,
            sampler,
            pool,
            atlas: None,
            atlas_stale: None,
            atlas_next: None,
            atlas_staging: Default::default(),
            textures: HashMap::new(),
            short: Vec::new(),
            requests,
            decoded,
            vertices: Default::default(),
            slot: 0,
            retired: Default::default(),
            previews: HashMap::new(),
            retired_sets: Default::default(),
            masked: HashMap::new(),
            map_tiles: HashSet::new(),
            start: Instant::now(),
            looked: 0.0,
            used: LastUse::default(),
            draws: Vec::new(),
            over: 0,
            built: Vec::new(),
        })
    }

    /// Textures requested but not decoded yet (headless captures wait for 0).
    pub fn pending(&self) -> usize {
        self.textures
            .values()
            .filter(|t| matches!(t, TexState::Loading))
            .count()
    }

    /// Upload what changed and build frame slot `slot`'s vertices. Call
    /// after that slot's fence wait and before recording [`draw`](Self::draw).
    /// `previews` are the costume windows' textures and `movies` the movies' pictures; a window without its own is not
    /// drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        slot: usize,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        list: &DrawList,
        atlas: &mut GlyphAtlas,
        previews: &[PreviewView],
        movies: &[MovieView],
    ) -> Result<()> {
        self.slot = slot;
        // Both frames that could have read these have finished.
        for t in std::mem::take(&mut self.retired[slot]) {
            self.free_tex(t);
        }
        let sets = std::mem::take(&mut self.retired_sets[slot]);
        if !sets.is_empty() {
            unsafe { self.device.free_descriptor_sets(self.pool, &sets)? };
        }
        self.receive_textures(queue, command_pool);
        self.movies.prepare(&self.device, &self.allocator, slot, movies)?;

        for b in std::mem::take(&mut self.atlas_staging[slot]) {
            self.free_buffer(b);
        }
        if let Some((first, end)) = atlas.take_dirty() {
            let (f, e) = self.atlas_stale.unwrap_or((first, end));
            self.atlas_stale = Some((f.min(first), e.max(end)));
        }
        // Should it fail, the next frame tries again.
        self.upload_atlas(queue, command_pool, atlas)?;
        let Some(atlas_tex) = &self.atlas else {
            return Ok(());
        };
        let (aw, ah) = (atlas_tex.width as f32, atlas_tex.height as f32);
        let (atlas_set, atlas_view) = (atlas_tex.set, atlas_tex.view);

        // The window's pixels to a unit of the list.
        let scale = list.scale();
        // Build vertices, batching consecutive quads with the same texture.
        let mut verts = std::mem::take(&mut self.built);
        verts.clear();
        verts.reserve(list.quads.len() * 6);
        // The last texture looked up, as many quads in a row have the same.
        let mut last: Option<(&Arc<str>, vk::DescriptorSet, vk::ImageView, f32, f32)> = None;
        self.draws.clear();
        let grey_below = list.greyed_so_far().map(|(quad, _)| quad);
        let mut over = None;
        self.zone_map.trim(&self.device, &self.allocator, slot, |p| {
            list.quads.iter().any(|q| matches!(&q.tex, TexRef::ZoneMap(m) if Arc::ptr_eq(m, p)))
        });
        let mut drawn_previews = HashSet::new();
        let (mut drawn_masked, mut drawn_tiles) = (HashSet::new(), HashSet::new());
        for (i, q) in list.quads.iter().enumerate() {
            if over.is_none() && grey_below.is_some_and(|quad| i >= quad) {
                over = Some(self.draws.len());
            }
            let mut mask_rect = None;
            // A movie: where its picture goes, and its window's size.
            let mut movie_rects = None;
            let mut black = false;
            let (mut set, view, w, h, kind) = match &q.tex {
                TexRef::Glyphs => (atlas_set, atlas_view, aw, ah, Kind::Glyphs),
                TexRef::MapTile(path) => {
                    drawn_tiles.insert(Arc::clone(path));
                    if self.map_tiles.insert(Arc::clone(path)) {
                        self.request(path);
                    }
                    match self.textures.get(path) {
                        Some(TexState::Ready(t)) => (t.set, t.view, t.width as f32, t.height as f32, Kind::Colour),
                        _ => {
                            black = true;
                            (atlas_set, atlas_view, aw, ah, Kind::Glyphs)
                        }
                    }
                }
                TexRef::Preview { id, mask } => {
                    let (Some(view), Some(d)) =
                        (previews.iter().find(|p| p.id == *id), list.previews.iter().find(|p| p.id == *id))
                    else {
                        continue;
                    };
                    let mut mask_view = view.view;
                    if let Some(m) = mask {
                        match self.textures.get(&m.texture) {
                            Some(TexState::Ready(t)) => {
                                let (w, h) = (t.width as f32, t.height as f32);
                                mask_rect = Some([m.src.left / w, m.src.top / h, m.src.width() / w, m.src.height() / h]);
                                mask_view = t.view;
                            }
                            Some(TexState::Failed) => {}
                            Some(TexState::Loading) => continue,
                            None => {
                                self.request(&m.texture);
                                continue;
                            }
                        }
                    }
                    let key = (*id, view.serial, mask_rect.and(mask.as_ref()).map(|m| Arc::clone(&m.texture)));
                    let set = match self.previews.get(&key) {
                        Some(&set) => set,
                        None => {
                            let set = self.new_set(view.view, mask_view)?;
                            self.previews.insert(key.clone(), set);
                            set
                        }
                    };
                    drawn_previews.insert(key);
                    let kind = if mask_rect.is_some() { Kind::MaskedPreview } else { Kind::Preview };
                    (set, view.view, d.width as f32, d.height as f32, kind)
                }
                TexRef::Movie(picture) => {
                    let Some(view) = movies.iter().find(|m| m.id == picture.id) else { continue };
                    let Some(planes) = self.movies.set(view.serial) else { continue };
                    let textures = [&picture.overlay, &picture.mask];
                    for path in textures.into_iter().flatten().filter(|p| !self.textures.contains_key(*p)).collect::<Vec<_>>() {
                        self.request(path);
                    }
                    // One that could not be read is left out.
                    let of = |path: &Option<Arc<str>>| match path.as_ref().and_then(|p| self.textures.get(p)) {
                        Some(TexState::Ready(t)) => Ok(Some(t)),
                        Some(TexState::Loading) => Err(()),
                        Some(TexState::Failed) | None => Ok(None),
                    };
                    let (Ok(overlay), Ok(cut)) = (of(&picture.overlay), of(&picture.mask)) else { continue };
                    let (has_overlay, has_mask) = (overlay.is_some(), cut.is_some());
                    let views = [overlay, cut].map(|t| t.map_or(atlas_view, |t| t.view));
                    let set = match (&picture.overlay, &picture.mask) {
                        (None, None) => atlas_set,
                        (overlay, mask) => {
                            // Kept with the masked draws' sets, by the mask's name with the overlay's before it.
                            let name = |p: &Option<Arc<str>>| p.as_deref().unwrap_or_default().to_owned();
                            let key = (atlas_set, Arc::from(format!("{}|{}", name(overlay), name(mask))));
                            let set = match self.masked.get(&key) {
                                Some(&set) => set,
                                None => {
                                    let set = self.new_set(views[0], views[1])?;
                                    self.masked.insert(key.clone(), set);
                                    set
                                }
                            };
                            drawn_masked.insert(key);
                            set
                        }
                    };
                    let push = ui_movie::push(&view.frame, picture.size, picture.keep_aspect, has_overlay, has_mask);
                    let Some((code, rect)) = push else { continue };
                    movie_rects = Some((rect, picture.size));
                    // The source rect is in the window's pixels.
                    (set, atlas_view, 1.0, 1.0, Kind::Movie(planes, code))
                }
                TexRef::ZoneMap(picture) => match self.textures.get(&picture.art) {
                    Some(TexState::Ready(t)) => {
                        let hexes = self.zone_map.set(&self.device, &self.allocator, slot, picture)?;
                        picture.ready.set();
                        // The source rect is in map pixels, whatever the art's size.
                        (t.set, t.view, MAP_SIZE, MAP_SIZE, Kind::ZoneMap(hexes))
                    }
                    Some(_) => continue,
                    None => {
                        self.request(&picture.art);
                        continue;
                    }
                },
                TexRef::Texture(path) if last.is_some_and(|l| Arc::ptr_eq(l.0, path)) => {
                    let (_, set, view, w, h) = last.unwrap();
                    (set, view, w, h, Kind::Colour)
                }
                TexRef::Texture(path) => match self.textures.get(path) {
                    Some(TexState::Ready(t)) => {
                        let (w, h) = (t.width as f32, t.height as f32);
                        last = Some((path, t.set, t.view, w, h));
                        (t.set, t.view, w, h, Kind::Colour)
                    }
                    Some(_) => continue,
                    None => {
                        self.request(path);
                        continue;
                    }
                },
            };
            // Only sprites, tiles and text are drawn through an alpha mask.
            let mut mask = None;
            if let Some(m) = list.alpha_mask(i).filter(|_| matches!(kind, Kind::Colour | Kind::Glyphs)) {
                let mask_view = match self.textures.get(&m.texture) {
                    Some(TexState::Ready(t)) => t.view,
                    // Without its mask nothing of it shows.
                    Some(_) => continue,
                    None => {
                        self.request(&m.texture);
                        continue;
                    }
                };
                let key = (set, Arc::clone(&m.texture));
                set = match self.masked.get(&key) {
                    Some(&set) => set,
                    None => {
                        let set = self.new_set(view, mask_view)?;
                        self.masked.insert(key.clone(), set);
                        set
                    }
                };
                drawn_masked.insert(key);
                mask = Some([m.rect.left, m.rect.top, m.rect.width(), m.rect.height()].map(|v| v * scale));
            }
            if let Some((rect, _)) = movie_rects {
                mask = Some(rect);
            }
            let (u0, v0, u1, v1) = (q.src.left / w, q.src.top / h, q.src.right / w, q.src.bottom / h);
            let [x0, y0, x1, y1] = [q.dst.left, q.dst.top, q.dst.right, q.dst.bottom].map(|v| v * scale);
            let (dx, dy) = if scale != 1.0 && kind == Kind::Glyphs && !black { to_texels((x0, y0, x1, y1), &q.src) } else { (0.0, 0.0) };
            let (x0, y0, x1, y1) = (x0 + dx, y0 + dy, x1 + dx, y1 + dy);
            let c = if black { [0.0, 0.0, 0.0, q.color[3]] } else { q.color };
            let tile = mask_rect.or(q.tile.map(|t| [t.left / w, t.top / h, t.width() / w, t.height() / h]));
            let tile = movie_rects.map(|(_, (w, h))| [w, h, 0.0, 0.0]).or(tile).unwrap_or_default();
            let saturation = list.saturation(i);
            let v = |x, y, u, v| UiVertex {
                pos: [x, y],
                // The atlas is opaque at texel (1, 1).
                uv: if black { [1.0 / w, 1.0 / h] } else { [u, v] },
                color: c,
                tile,
                saturation,
            };
            let first = verts.len() as u32;
            if let Some(corners) = list.corners(i) {
                let at = |c: &Corner| v(c.pos.0 * scale, c.pos.1 * scale, c.texel.0 / w, c.texel.1 / h);
                for pair in corners[1..].windows(2) {
                    verts.extend_from_slice(&[at(&corners[0]), at(&pair[0]), at(&pair[1])]);
                }
            } else {
                verts.extend_from_slice(&[
                    v(x0, y0, u0, v0),
                    v(x1, y0, u1, v0),
                    v(x1, y1, u1, v1),
                    v(x0, y0, u0, v0),
                    v(x1, y1, u1, v1),
                    v(x0, y1, u0, v1),
                ]);
            }
            let count = verts.len() as u32 - first;
            // The first over the grey is a draw of its own.
            let starts_over = over == Some(self.draws.len());
            match self.draws.last_mut().filter(|_| !starts_over) {
                Some(d) if d.set == set && d.kind == kind && d.mask == mask && d.first + d.count == first => {
                    d.count += count
                }
                _ => self.draws.push(Draw {
                    first,
                    count,
                    set,
                    kind,
                    mask,
                }),
            }
        }
        self.over = over.unwrap_or(self.draws.len());
        let retired = &mut self.retired_sets[slot];
        self.previews.retain(|key, set| {
            let keep = drawn_previews.contains(key);
            if !keep {
                retired.push(*set);
            }
            keep
        });
        self.masked.retain(|key, set| {
            let keep = drawn_masked.contains(key);
            if !keep {
                retired.push(*set);
            }
            keep
        });
        self.trim_map_tiles(&drawn_tiles);
        self.let_go(list);
        if verts.is_empty() {
            return Ok(());
        }

        let bytes = unsafe {
            std::slice::from_raw_parts(verts.as_ptr() as *const u8, std::mem::size_of_val(&verts[..]))
        };
        let fits = self.vertices[slot].as_ref().is_some_and(|(_, cap)| *cap >= bytes.len());
        if !fits {
            if let Some((buf, _)) = self.vertices[slot].take() {
                self.free_buffer(buf);
            }
            let cap = bytes.len().next_power_of_two().max(64 * 1024);
            let buf = upload_buffer(
                &self.device,
                &self.allocator,
                &vec![0u8; cap],
                vk::BufferUsageFlags::VERTEX_BUFFER,
                "ui.vertices",
            )?;
            self.vertices[slot] = Some((buf, cap));
        }
        let (buf, _) = self.vertices[slot].as_mut().unwrap();
        let slice = buf
            .allocation
            .as_mut()
            .and_then(|a| a.mapped_slice_mut())
            .ok_or_else(|| anyhow!("ui vertex buffer not host-visible"))?;
        slice[..bytes.len()].copy_from_slice(bytes);
        self.built = verts;
        Ok(())
    }

    /// Record the copies [`draw`](Self::draw) needs done, outside of any rendering.
    pub fn copy(&mut self, cb: vk::CommandBuffer) {
        self.movies.copy(&self.device, cb, self.slot);
        let (Some(t), Some((first, end))) = (&self.atlas, self.atlas_stale) else { return };
        let Some(rows) = self.atlas_next.take() else { return };
        self.atlas_stale = None;
        let (copying, sampled) = (vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
        let (transfer, fragment) = (vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::FRAGMENT_SHADER);
        let (write, read) = (vk::AccessFlags::TRANSFER_WRITE, vk::AccessFlags::SHADER_READ);
        let d = &self.device;
        // The frame before this one, on the same queue, may still sample it: the first barrier waits for that.
        texture_barrier(d, cb, t.image, color_range(), sampled, copying, read, write, fragment, transfer);
        let region = vk::BufferImageCopy::default()
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            })
            .image_offset(vk::Offset3D { x: 0, y: first as i32, z: 0 })
            .image_extent(vk::Extent3D { width: t.width, height: end - first, depth: 1 });
        unsafe { d.cmd_copy_buffer_to_image(cb, rows.buffer, t.image, copying, &[region]) };
        texture_barrier(d, cb, t.image, color_range(), copying, sampled, write, read, transfer, fragment);
        self.atlas_staging[self.slot].push(rows);
    }

    /// Record the draws inside an active colour-only rendering pass: those under what the list turned to grey (all of
    /// them when it did not), or those over it.
    pub fn draw(&self, cb: vk::CommandBuffer, extent: vk::Extent2D, over: bool) {
        let Some((buf, _)) = &self.vertices[self.slot] else { return };
        let (below, above) = self.draws.split_at(self.over.min(self.draws.len()));
        let draws = if over { above } else { below };
        if draws.is_empty() {
            return;
        }
        let d = &self.device;
        unsafe {
            d.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.pipeline);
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
            d.cmd_set_scissor(
                cb,
                0,
                &[vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent,
                }],
            );
            d.cmd_bind_vertex_buffers(cb, 0, &[buf.buffer], &[0]);
            let mut bound = self.pipeline;
            for draw in draws {
                let push = Push {
                    screen: [extent.width as f32, extent.height as f32],
                    kind: draw.kind.code(),
                    masked: draw.mask.is_some().into(),
                    mask_rect: draw.mask.unwrap_or_default(),
                };
                let bytes = std::slice::from_raw_parts(
                    (&push as *const Push) as *const u8,
                    std::mem::size_of::<Push>(),
                );
                let (pipeline, layout) = match draw.kind {
                    Kind::ZoneMap(_) => (self.zone_map.pipeline, self.zone_map.layout),
                    Kind::Movie(..) => (self.movies.pipeline, self.movies.layout),
                    _ => (self.pipeline, self.layout),
                };
                if pipeline != bound {
                    d.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pipeline);
                    bound = pipeline;
                }
                d.cmd_push_constants(
                    cb,
                    layout,
                    vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                    0,
                    bytes,
                );
                d.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    layout,
                    0,
                    &[draw.set],
                    &[],
                );
                if let Kind::ZoneMap(own) | Kind::Movie(own, _) = draw.kind {
                    d.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, layout, 1, &[own], &[]);
                }
                d.cmd_draw(cb, draw.count, 1, draw.first, 0);
            }
        }
    }

    fn request(&mut self, path: &Arc<str>) {
        match &self.requests {
            Some(tx) if tx.send(Arc::clone(path)).is_ok() => {
                self.textures.insert(Arc::clone(path), TexState::Loading);
            }
            _ => {
                self.textures.insert(Arc::clone(path), TexState::Failed);
            }
        }
    }

    /// Lets go of the minimap tiles that are not drawn once there are more than [`MAX_MAP_TILES`].
    fn trim_map_tiles(&mut self, drawn: &HashSet<Arc<str>>) {
        if self.map_tiles.len() <= MAX_MAP_TILES {
            return;
        }
        let (textures, retired) = (&mut self.textures, &mut self.retired[self.slot]);
        self.map_tiles.retain(|path| {
            // One still loading comes back from the loader, so it stays until then.
            if drawn.contains(path) || matches!(textures.get(path), Some(TexState::Loading)) {
                return true;
            }
            if let Some(TexState::Ready(t)) = textures.remove(path) {
                retired.push(t);
            }
            false
        });
    }

    /// Let go of the textures that were not drawn for [`KEEP`] seconds: a window that is opened again after longer has its
    /// pictures read again, as the first time.
    fn let_go(&mut self, list: &DrawList) {
        let now = self.start.elapsed().as_secs_f32();
        if now - self.looked < LOOK {
            return;
        }
        self.looked = now;
        let ready = self.textures.iter().filter(|(_, t)| matches!(t, TexState::Ready(_))).map(|(path, _)| path.clone());
        for path in self.used.stale(ready, &textures_of(list), now, KEEP) {
            self.map_tiles.remove(&path);
            if let Some(TexState::Ready(t)) = self.textures.remove(&path) {
                self.retired[self.slot].push(t);
            }
        }
    }

    fn receive_textures(&mut self, queue: vk::Queue, pool: vk::CommandPool) {
        // Those there was no memory for are asked for again when they are next drawn.
        let now = Instant::now();
        let textures = &mut self.textures;
        self.short.retain(|(path, since)| {
            let wait = now.duration_since(*since) < TRY_AGAIN;
            if !wait {
                textures.remove(path);
            }
            wait
        });
        let Some(rx) = &self.decoded else { return };
        let ready: Vec<Decoded> = rx.try_iter().collect();
        for (path, result) in ready {
            let state = match result {
                Some(t) => {
                    let t = crate::textures::for_device(&t);
                    let format = crate::textures::format(t.texels);
                    match self.create_texture(queue, pool, t.width, t.height, format, &t.levels[0]) {
                        Ok(tex) => TexState::Ready(tex),
                        // The UI goes without its picture rather than the client without its UI.
                        Err(e) => {
                            gpu_memory::log_failure("ui: texture", &path, &e);
                            if gpu_memory::is_shortage(&e) {
                                self.short.push((path.clone(), now));
                            }
                            TexState::Failed
                        }
                    }
                }
                None => {
                    log::warn!(target: "ui", "texture unavailable: {path}");
                    TexState::Failed
                }
            };
            self.textures.insert(path, state);
        }
    }

    /// Bring the atlas's texture up to date: made whole the first time, then by the rows that changed, in this frame's own
    /// commands ([`copy`](Self::copy)). A name with a letter not seen yet comes with most units that come into view, and
    /// sending the whole atlas by itself and waiting for the GPU held up each such frame.
    fn upload_atlas(&mut self, queue: vk::Queue, pool: vk::CommandPool, atlas: &GlyphAtlas) -> Result<()> {
        // One a frame that was not drawn left behind: its rows are still stale.
        if let Some(b) = self.atlas_next.take() {
            self.free_buffer(b);
        }
        if self.atlas.as_ref().is_none_or(|t| (t.width, t.height) != (atlas.width, atlas.height)) {
            let (w, h) = (atlas.width, atlas.height);
            let t = self.create_texture(queue, pool, w, h, vk::Format::R8_UNORM, atlas.pixels())?;
            // The other frame in flight may still sample the old one. It stays until there is a new one: the sets that
            // go by its own are let go of as they are no longer drawn.
            let old = self.atlas.replace(t);
            self.retired[self.slot].extend(old);
            self.atlas_stale = None;
        }
        let Some((first, end)) = self.atlas_stale else { return Ok(()) };
        let rows = &atlas.pixels()[(first * atlas.width) as usize..(end * atlas.width) as usize];
        let usage = vk::BufferUsageFlags::TRANSFER_SRC;
        self.atlas_next = Some(upload_buffer(&self.device, &self.allocator, rows, usage, "ui.staging")?);
        Ok(())
    }

    fn create_texture(
        &mut self,
        queue: vk::Queue,
        pool: vk::CommandPool,
        width: u32,
        height: u32,
        format: vk::Format,
        pixels: &[u8],
    ) -> Result<Tex> {
        let device = &self.device;
        let image = unsafe {
            device.create_image(
                &vk::ImageCreateInfo::default()
                    .image_type(vk::ImageType::TYPE_2D)
                    .format(format)
                    .extent(vk::Extent3D {
                        width,
                        height,
                        depth: 1,
                    })
                    .mip_levels(1)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
                    .initial_layout(vk::ImageLayout::UNDEFINED),
                None,
            )?
        };
        let requirements = unsafe { device.get_image_memory_requirements(image) };
        let allocation = gpu_memory::allocate_needed(&self.allocator, &AllocationCreateDesc {
            name: "ui.texture",
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
        })
        .inspect_err(|_| unsafe { device.destroy_image(image, None) })?;
        unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };
        if let Err(e) = self.copy_to_image(queue, pool, image, width, height, pixels) {
            unsafe { device.destroy_image(image, None) };
            let _ = self.allocator.lock().unwrap().free(allocation);
            return Err(e);
        }

        let device = &self.device;
        let view = unsafe {
            device.create_image_view(
                &vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(format)
                    .subresource_range(color_range()),
                None,
            )?
        };
        let mut tex = Tex { image, view, allocation: Some(allocation), set: vk::DescriptorSet::null(), width, height };
        match self.new_set(view, view) {
            Ok(set) => {
                tex.set = set;
                Ok(tex)
            }
            Err(e) => {
                self.free_tex(tex);
                Err(e)
            }
        }
    }

    /// A descriptor set of a texture and its mask.
    fn new_set(&self, view: vk::ImageView, mask: vk::ImageView) -> Result<vk::DescriptorSet> {
        let layouts = [self.set_layout];
        let set = unsafe {
            self.device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(self.pool)
                    .set_layouts(&layouts),
            )?[0]
        };
        let image = |view| {
            [vk::DescriptorImageInfo::default()
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image_view(view)]
        };
        let (image_info, mask_info) = (image(view), image(mask));
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.sampler)];
        let write = |binding, ty| {
            vk::WriteDescriptorSet::default().dst_set(set).dst_binding(binding).descriptor_type(ty)
        };
        let writes = [
            write(0, vk::DescriptorType::SAMPLED_IMAGE).image_info(&image_info),
            write(1, vk::DescriptorType::SAMPLER).image_info(&sampler_info),
            write(2, vk::DescriptorType::SAMPLED_IMAGE).image_info(&mask_info),
        ];
        unsafe { self.device.update_descriptor_sets(&writes, &[]) };
        Ok(set)
    }

    /// Copy `pixels` into `image` through a staging buffer and a one-time
    /// submit, leaving it shader-readable.
    fn copy_to_image(
        &self,
        queue: vk::Queue,
        pool: vk::CommandPool,
        image: vk::Image,
        width: u32,
        height: u32,
        pixels: &[u8],
    ) -> Result<()> {
        let device = &self.device;
        let staging = upload_buffer(
            device,
            &self.allocator,
            pixels,
            vk::BufferUsageFlags::TRANSFER_SRC,
            "ui.staging",
        )?;
        unsafe {
            let cb = device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )?[0];
            device.begin_command_buffer(
                cb,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            texture_barrier(
                device,
                cb,
                image,
                color_range(),
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                vk::AccessFlags::empty(),
                vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
            );
            let region = vk::BufferImageCopy::default()
                .image_subresource(vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: 0,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .image_extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                });
            device.cmd_copy_buffer_to_image(
                cb,
                staging.buffer,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region],
            );
            texture_barrier(
                device,
                cb,
                image,
                color_range(),
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                vk::AccessFlags::TRANSFER_WRITE,
                vk::AccessFlags::SHADER_READ,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
            );
            device.end_command_buffer(cb)?;
            let cbs = [cb];
            device.queue_submit(queue, &[vk::SubmitInfo::default().command_buffers(&cbs)], vk::Fence::null())?;
            device.queue_wait_idle(queue)?;
            device.free_command_buffers(pool, &cbs);
        }
        self.free_buffer(staging);
        Ok(())
    }

    fn free_buffer(&self, mut buf: GpuBuffer) {
        unsafe { self.device.destroy_buffer(buf.buffer, None) };
        if let Some(a) = buf.allocation.take() {
            let _ = self.allocator.lock().unwrap().free(a);
        }
    }

    fn free_tex(&self, mut t: Tex) {
        unsafe {
            if t.set != vk::DescriptorSet::null() {
                let _ = self.device.free_descriptor_sets(self.pool, &[t.set]);
            }
            self.device.destroy_image_view(t.view, None);
            self.device.destroy_image(t.image, None);
        }
        if let Some(a) = t.allocation.take() {
            let _ = self.allocator.lock().unwrap().free(a);
        }
    }
}

impl Drop for UiRenderer {
    fn drop(&mut self) {
        // The loader thread ends when its request channel closes.
        self.requests = None;
        let textures: Vec<TexState> = self.textures.drain().map(|(_, t)| t).collect();
        for t in textures {
            if let TexState::Ready(t) = t {
                self.free_tex(t);
            }
        }
        if let Some(a) = self.atlas.take() {
            self.free_tex(a);
        }
        for t in self.retired.iter_mut().flat_map(std::mem::take).collect::<Vec<_>>() {
            self.free_tex(t);
        }
        for (buf, _) in self.vertices.iter_mut().filter_map(Option::take).collect::<Vec<_>>() {
            self.free_buffer(buf);
        }
        for buf in self.atlas_staging.iter_mut().flat_map(std::mem::take).chain(self.atlas_next.take()).collect::<Vec<_>>() {
            self.free_buffer(buf);
        }
        self.zone_map.destroy(&self.device, &self.allocator);
        self.movies.destroy(&self.device, &self.allocator);
        unsafe {
            self.device.destroy_descriptor_pool(self.pool, None);
            self.device.destroy_sampler(self.sampler, None);
            self.device.destroy_pipeline(self.pipeline, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
        }
    }
}

pub(crate) fn color_range() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange {
        aspect_mask: vk::ImageAspectFlags::COLOR,
        base_mip_level: 0,
        level_count: 1,
        base_array_layer: 0,
        layer_count: 1,
    }
}

/// The textures `list` is drawn with, its masks' too.
fn textures_of(list: &DrawList) -> HashSet<Arc<str>> {
    let mut paths = HashSet::new();
    for (i, q) in list.quads.iter().enumerate() {
        match &q.tex {
            TexRef::Glyphs => {}
            TexRef::Texture(path) | TexRef::MapTile(path) => drop(paths.insert(path.clone())),
            TexRef::ZoneMap(picture) => drop(paths.insert(picture.art.clone())),
            TexRef::Preview { mask, .. } => paths.extend(mask.as_ref().map(|m| m.texture.clone())),
            TexRef::Movie(picture) => paths.extend([&picture.overlay, &picture.mask].into_iter().flatten().cloned()),
        }
        paths.extend(list.alpha_mask(i).map(|m| m.texture.clone()));
    }
    paths
}

/// Read and decode a UI texture, of the archives or a user addon's.
fn decode_texture(fs: &FileSystem, path: &str) -> Option<openstar_vfs::tex::Levels> {
    let bytes = crate::lua_host::read_ui_file(fs, path)?;
    crate::textures::of_ui(path, &bytes).map_err(|e| log::warn!(target: "ui", "{path}: {e}")).ok()
}

pub(crate) fn compile(device: &ash::Device, wgsl: &str) -> Result<vk::ShaderModule> {
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| anyhow!("ui WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| anyhow!("ui WGSL validate: {e}"))?;
    let spv = naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("ui SPIR-V emit: {e}"))?;
    Ok(unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spv), None)? })
}

/// A pipeline over [`UiVertex`]es, from `module`'s `vs_main` and `fs_main`.
pub(crate) fn build_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    color_format: vk::Format,
) -> Result<vk::Pipeline> {
    let vs_name = c"vs_main";
    let fs_name = c"fs_main";
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(module)
            .name(vs_name),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(module)
            .name(fs_name),
    ];
    let binding = [vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(std::mem::size_of::<UiVertex>() as u32)
        .input_rate(vk::VertexInputRate::VERTEX)];
    let attrs = [
        vk::VertexInputAttributeDescription::default()
            .location(0)
            .binding(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(0),
        vk::VertexInputAttributeDescription::default()
            .location(1)
            .binding(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(8),
        vk::VertexInputAttributeDescription::default()
            .location(2)
            .binding(0)
            .format(vk::Format::R32G32B32A32_SFLOAT)
            .offset(16),
        vk::VertexInputAttributeDescription::default()
            .location(3)
            .binding(0)
            .format(vk::Format::R32G32B32A32_SFLOAT)
            .offset(32),
        vk::VertexInputAttributeDescription::default()
            .location(4)
            .binding(0)
            .format(vk::Format::R32_SFLOAT)
            .offset(48),
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&binding)
        .vertex_attribute_descriptions(&attrs);
    let input_assembly =
        vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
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
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::ONE)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD)];
    let blend_state = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_attachment);
    let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
    let color_formats = [color_format];
    let mut rendering = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&color_formats);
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
    Ok(unsafe {
        device
            .create_graphics_pipelines(vk::PipelineCache::null(), &[info], None)
            .map_err(|(_, e)| anyhow!("create ui pipeline: {e}"))?[0]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_lua::openstar_ui::Quad;

    #[test]
    fn glyphs_of_a_scaled_ui_lie_on_whole_pixels() {
        // A glyph 10 by 12 at 20.3, 40.8.
        let src = Rect::new(100.0, 50.0, 110.0, 62.0);
        let (dx, dy) = to_texels((20.3, 40.8, 30.3, 52.8), &src);
        assert!((dx + 0.3).abs() < 1e-4 && (dy - 0.2).abs() < 1e-4, "{dx} {dy}");
        // Clipped on the left, it goes as far.
        let (clipped, _) = to_texels((22.8, 40.8, 30.3, 52.8), &Rect::new(102.5, 50.0, 110.0, 62.0));
        assert!((clipped - dx).abs() < 1e-4);
        // Neither one that is stretched nor a fill.
        assert_eq!(to_texels((20.3, 40.8, 35.3, 58.8), &src), (0.0, 0.0));
        assert_eq!(to_texels((20.3, 40.8, 21.3, 41.8), &Rect::new(0.5, 0.5, 1.5, 1.5)), (0.0, 0.0));
    }

    #[test]
    fn a_lists_textures_are_its_quads() {
        let quad = |tex| Quad { dst: Rect::default(), src: Rect::default(), tile: None, tex, color: [1.0; 4] };
        let mut list = DrawList::default();
        let texs = [TexRef::Glyphs, TexRef::Texture("a".into()), TexRef::MapTile("tile".into()), TexRef::Texture("a".into())];
        list.quads.extend(texs.into_iter().map(quad));
        assert_eq!(textures_of(&list), ["a", "tile"].map(Arc::from).into());
    }

    #[test]
    fn the_shader_compiles_and_its_push_constants_are_laid_out_for_it() {
        let module = naga::front::wgsl::parse_str(SHADER_WGSL).unwrap();
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap();
        let push = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Push")).unwrap().1;
        let naga::TypeInner::Struct { members, span } = &push.inner else { panic!("Push is a struct") };
        assert_eq!(*span as usize, std::mem::size_of::<Push>());
        let offsets: Vec<usize> = members.iter().map(|m| m.offset as usize).collect();
        use std::mem::offset_of;
        let expected = [0, offset_of!(Push, kind), offset_of!(Push, masked), offset_of!(Push, mask_rect)];
        assert_eq!(offsets, expected);
    }
}
