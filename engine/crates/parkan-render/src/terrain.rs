//! Drawing the ground built by `parkan_world::terrain`, and the water reflecting the world
//! above it (docs/03-terrain/, "Water reflects").

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use parkan_world::terrain::{Layer, Terrain, WaterBox};
use wgpu::util::DeviceExt;

use crate::DEPTH_FORMAT;
use crate::frame::{FrameUniform, PointBuffer};
use crate::textures::GpuTextures;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuVertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv1: [f32; 2],
    uv2: [f32; 2],
    blend: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LayersUniform {
    /// The first material's diffuse, and 1 where its microtexture is drawn.
    diffuse1: [f32; 4],
    ambient1: [f32; 4],
    /// The second material's diffuse, and 1 where the faces wear one.
    diffuse2: [f32; 4],
    /// Its ambient, and 1 where its microtexture is drawn.
    ambient2: [f32; 4],
    /// The second material's ambient alpha.
    alpha: [f32; 4],
    /// The cut mask's origin x and y, texels a unit, and 1 when there is one; its size.
    cut: [f32; 4],
    cut_size: [f32; 4],
    /// A liquid's microtexture's own material: its diffuse, and 1 where its pass is drawn.
    liquid_micro: [f32; 4],
    /// Its ambient.
    liquid_micro_ambient: [f32; 4],
}

impl LayersUniform {
    /// A group's two materials as the shade takes them: each one's own diffuse and ambient,
    /// as the files give them (the landscape's item copies the entry whole,
    /// `Terrain.dll:0x1004465e`-`0x10044756`).
    fn new(
        first: &Layer,
        micro1: bool,
        second: Option<&Layer>,
        micro2: bool,
        liquid_micro: Option<&Layer>,
        cut: [f32; 4],
        cut_size: [f32; 4],
    ) -> Self {
        let rgb = |c: [f32; 3], w: bool| [c[0], c[1], c[2], f32::from(u8::from(w))];
        let (diffuse2, ambient2, alpha2) =
            second.map_or(([0.0; 3], [0.0; 3], 0.0), |l| (l.still.diffuse, l.still.ambient, l.still.alpha));
        let (twin_diffuse, twin_ambient) =
            liquid_micro.map_or(([0.0; 3], [0.0; 3]), |l| (l.still.diffuse, l.still.ambient));
        Self {
            diffuse1: rgb(first.still.diffuse, micro1),
            ambient1: rgb(first.still.ambient, false),
            diffuse2: rgb(diffuse2, second.is_some()),
            ambient2: rgb(ambient2, micro2),
            alpha: [alpha2, 0.0, 0.0, 0.0],
            cut,
            cut_size,
            liquid_micro: rgb(twin_diffuse, liquid_micro.is_some()),
            liquid_micro_ambient: rgb(twin_ambient, false),
        }
    }
}

/// Whether (x, y) lies inside an outline, by the crossing test.
fn contains(points: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut inside = false;
    for i in 0..points.len() {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        if (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
    }
    inside
}

/// The ground's shader: the shade's functions, the two constants below, then the ground's own.
fn source() -> String {
    format!(
        "{}\nconst MIRRORED_LIQUID_ALPHA: f32 = {MIRRORED_LIQUID_ALPHA:?};\n\
         const LIQUID_MICRO_FOG: f32 = {LIQUID_MICRO_FOG:?};\n{}",
        crate::shade::SHADE_WGSL,
        include_str!("terrain.wgsl")
    )
}

/// The alpha a liquid's face takes in the mirror: the cell draw overwrites the item's copy of
/// its material's ambient alpha with 0.1 wherever `UseReflections` is on, the face is a
/// liquid's and the camera is not under it, unless `UseEMBMReflections` is on and the camera is
/// the scene's (`Terrain.dll:0x10044781`-`0x100447d9`). The mirror's camera answers all of that,
/// its under-water flag never set (`0x10046658`), and the shade makes a vertex's alpha that
/// times stream 14 (alpha mode 2, `0x100449ce`), which is 1.0 on every liquid's corner.
pub const MIRRORED_LIQUID_ALPHA: f32 = 0.1;

/// The fog colour a liquid's microtexture fades into: the item render sets `FOGCOLOR` for an
/// item of blend mode 5 to `0xff7f7f7f` (`Terrain.dll:0x10030012`, the table at `0x1009a9d0`),
/// which leaves what a doubling multiplies as it was.
pub const LIQUID_MICRO_FOG: f32 = 127.0 / 255.0;

/// How a liquid's face goes into the mirror: blend mode 4, `SRCALPHA`/`INVSRCALPHA`, written
/// over the item's own at `0x100447e6`, so the mirrored scene behind it keeps 0.9 of itself.
pub fn mirrored_liquid_blend() -> wgpu::BlendState {
    wgpu::BlendState::ALPHA_BLENDING
}

/// How a liquid's microtexture goes over the liquid: blend mode 5, `DESTCOLOR`/`SRCCOLOR`,
/// translate index 4 (`CShade+0x1930`, filled at `Terrain.dll:0x100412b3`-`0x100412ce` and handed
/// to the item at `0x1002b9e6`): what is there times twice the microtexture's colour.
pub fn liquid_micro_blend() -> wgpu::BlendState {
    wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Dst,
            dst_factor: wgpu::BlendFactor::Src,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    }
}

/// Texels a unit in the mask of where buildings cut the landscape away.
pub const CUT_TEXELS_PER_UNIT: f32 = 2.0;
/// How far either side of a contour the mask tells the distance to it, in units: past the texels
/// that are blended across it.
pub const CUT_REACH: f32 = 1.0;

/// The mask of the buildings' outer rings over their joint box and [`CUT_REACH`] about it: how far
/// inside a ring each texel's centre lies, 128 on the ring, 255 [`CUT_REACH`] inside it and 0 as far
/// outside. Blended between four texels it is over a half inside the ring's own straight sides
///. Its origin, width and height; a 1 × 1 empty mask with no rings.
pub fn cut_mask(cuts: &[Vec<[f32; 2]>]) -> ([f32; 2], u32, u32, Vec<u8>) {
    let mut lo = [f32::MAX; 2];
    let mut hi = [f32::MIN; 2];
    for p in cuts.iter().flatten() {
        lo = [lo[0].min(p[0] - CUT_REACH), lo[1].min(p[1] - CUT_REACH)];
        hi = [hi[0].max(p[0] + CUT_REACH), hi[1].max(p[1] + CUT_REACH)];
    }
    if cuts.is_empty() || lo[0] > hi[0] {
        return ([0.0; 2], 1, 1, vec![0]);
    }
    let size = |a: usize| (((hi[a] - lo[a]) * CUT_TEXELS_PER_UNIT).ceil() as u32 + 1).min(8192);
    let (w, h) = (size(0), size(1));
    let mut mask = vec![0u8; (w * h) as usize];
    for ring in cuts {
        let rlo = ring.iter().fold([f32::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let rhi = ring.iter().fold([f32::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        let texel = |v: f32, a: usize| ((v - lo[a]) * CUT_TEXELS_PER_UNIT).floor().max(0.0) as u32;
        for y in texel(rlo[1] - CUT_REACH, 1)..=texel(rhi[1] + CUT_REACH, 1).min(h - 1) {
            for x in texel(rlo[0] - CUT_REACH, 0)..=texel(rhi[0] + CUT_REACH, 0).min(w - 1) {
                let c = [x, y].map(|v| (v as f32 + 0.5) / CUT_TEXELS_PER_UNIT);
                let c = [lo[0] + c[0], lo[1] + c[1]];
                let off = off_ring(ring, c).min(CUT_REACH);
                let inside = if contains(ring, c[0], c[1]) { off } else { -off };
                let told = ((0.5 + 0.5 * inside / CUT_REACH) * 255.0).round() as u8;
                let at = &mut mask[(y * w + x) as usize];
                *at = told.max(*at);
            }
        }
    }
    (lo, w, h, mask)
}

/// How far `p` lies from the nearest side of `ring`.
fn off_ring(ring: &[[f32; 2]], p: [f32; 2]) -> f32 {
    let p = glam::Vec2::from(p);
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    sides
        .map(|(&a, &b)| {
            let (a, b) = (glam::Vec2::from(a), glam::Vec2::from(b));
            let along = b - a;
            let t = ((p - a).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
            p.distance(a + along * t)
        })
        .fold(f32::MAX, f32::min)
}

struct DrawGroup {
    start: u32,
    count: u32,
    bind_group: wgpu::BindGroup,
    water: bool,
    bed: bool,
    /// A liquid whose microtexture is drawn over it as a pass of its own.
    liquid_micro: bool,
}

/// The largest side the reflection texture takes: the largest power of two not above the
/// screen's smaller side, held to this (`Terrain.dll:0x100423a0`).
pub const REFLECTION_MOST: u32 = 256;
/// The buffering camera's near plane (`0x10081a76`).
pub const REFLECTION_NEAR: f32 = 5.0;
/// Nothing lower than this below the water reaches the reflection (clip plane 0,
/// `0x10084426`).
pub const CLIP_BELOW_WATER: f32 = 0.5;
/// `CShade`'s water settings 31–35 at their defaults (`0x1005fa80`): the bump matrix's scale,
/// the bump map's largest value, how often it tiles across the box and the ms it drifts a
/// tile in.
pub const EMBM_COEFF: f32 = 0.01;
pub const EMBM_MAX_VAL: f32 = 64.0;
pub const EMBM_BUMP_TILE: f32 = 100.0;
pub const EMBM_BUMP_MOVE: f64 = 10_000.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WaterUniform {
    box_: [f32; 4],
    bump: [f32; 4],
}

/// How every pass draws the ground's triangles: from both sides. The device's cull mode is set
/// only by `Ngi32.dll`'s three draws, to `NONE` where the draw's flags carry 4 and to `CW`
/// where they do not (`0x100074a1`, `0x10007662`, `0x100077a5`); the pass that draws the
/// landscape's shared buffer hands them 4 outright (`Terrain.dll:0x1003e6fc`, `0x1003ee66`), and
/// a landscape item is built with flags `0x414` (`0x10044627`), the water's own surface with
/// those less `0x400` (`0x1002cd82`). Nothing sets the cull mode for the mirror, which has none
/// to change (docs/03-terrain/, "Nothing is culled").
fn ground_primitive() -> wgpu::PrimitiveState {
    wgpu::PrimitiveState {
        topology: wgpu::PrimitiveTopology::TriangleList,
        front_face: wgpu::FrontFace::Ccw,
        cull_mode: None,
        ..Default::default()
    }
}

/// What a liquid shows, by `UseReflections` and `UseEMBMReflections`, which the game takes from
/// `Iron_3D.ini`'s `REFLECTIONS` and `EMBM` as they stand (docs/03-terrain/, "Water reflects").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reflections {
    /// Its own material, and its microtexture over it.
    Off,
    /// `REFLECTION`: the mirrored scene drawn into the frame after the sky, at the screen's own
    /// size, with a tenth of the liquid over it and its microtexture doubled over that; the
    /// scene's camera then leaves the liquid's faces out, and what they would cover shows it.
    InFrame,
    /// `REFLECTION_SHIFTED`: the mirrored scene drawn into a small texture first, which the
    /// liquid's faces show through the bump map, tinted by their lit colour.
    #[default]
    Shifted,
}

/// The `REFLECTION` camera's clip matrix, for a scene camera of `view_proj` over water at
/// `level`: the scene's own with the world reflected in the plane before it, the identity with
/// −1 for z and twice the level in z's translation (`Terrain.dll:0x100842f8`, `0x100843ce`).
pub fn mirrored_view_proj(view_proj: Mat4, level: f32) -> Mat4 {
    view_proj * Mat4::from_translation(Vec3::Z * 2.0 * level) * Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0))
}

/// The reflection's side on a `width` × `height` screen.
pub fn reflection_size(width: u32, height: u32) -> u32 {
    let side = width.min(height).max(1);
    (1u32 << (31 - side.leading_zeros())).min(REFLECTION_MOST)
}

/// The reflection camera's clip matrix for an eye above `water` (`0x10083e20`,
/// `REFLECTION_SHIFTED`): the eye mirrored in the water plane, looking straight up, its window
/// the water box. A point is seen where the line from the mirrored eye through it crosses the
/// water, so a point of the water plane at (x, y) lands on the texture's (1 − (y − y₀)/(y₁ − y₀),
/// 1 − (x − x₀)/(x₁ − x₀)), where the water face looks it up. Depth is reversed with no far
/// plane, as the scene's.
pub fn reflection_view_proj(eye: Vec3, water: &WaterBox) -> Option<Mat4> {
    let d = eye.z - water.level;
    let (width, height) = (water.max[0] - water.min[0], water.max[1] - water.min[1]);
    if d <= 0.0 || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let mirrored = 2.0 * water.level - eye.z;
    // clip x = w(1 − 2(ey − y₀)/Y) − 2d(y − ey)/Y and clip y = w(2(ex − x₀)/X − 1) + 2d(x − ex)/X,
    // with w the height over the mirrored eye.
    let a = 1.0 - 2.0 * (eye.y - water.min[1]) / height;
    let b = 2.0 * (eye.x - water.min[0]) / width - 1.0;
    let row_x = Vec4::new(0.0, -2.0 * d / height, a, -a * mirrored + 2.0 * d * eye.y / height);
    let row_y = Vec4::new(2.0 * d / width, 0.0, b, -b * mirrored - 2.0 * d * eye.x / width);
    let row_z = Vec4::new(0.0, 0.0, 0.0, REFLECTION_NEAR);
    let row_w = Vec4::new(0.0, 0.0, 1.0, -mirrored);
    Some(Mat4::from_cols_array_2d(&[
        [row_x.x, row_y.x, row_z.x, row_w.x],
        [row_x.y, row_y.y, row_z.y, row_w.y],
        [row_x.z, row_y.z, row_z.z, row_w.z],
        [row_x.w, row_y.w, row_z.w, row_w.w],
    ]))
}

/// The reflection's texture and depth at their side, and the water's bindings to it.
struct Reflection {
    side: u32,
    colour: wgpu::TextureView,
    depth: wgpu::TextureView,
    water: wgpu::BindGroup,
}

pub struct TerrainRenderer {
    pipeline: wgpu::RenderPipeline,
    frame: wgpu::Buffer,
    frame_bind_group: wgpu::BindGroup,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    groups: Vec<DrawGroup>,
    format: wgpu::TextureFormat,
    water_box: Option<WaterBox>,
    /// The ground through the mirror's camera, from both sides as every pass draws it.
    reflection_pipeline: wgpu::RenderPipeline,
    reflection_frame: wgpu::Buffer,
    reflection_frame_bind_group: wgpu::BindGroup,
    water_pipeline: wgpu::RenderPipeline,
    /// A liquid's face into the mirror, a tenth of it over what it mirrors.
    mirrored_liquid_pipeline: wgpu::RenderPipeline,
    /// The same into the frame's own mirror, with no depth test (`Terrain.dll:0x10044984`).
    in_frame_liquid_pipeline: wgpu::RenderPipeline,
    /// A liquid's microtexture over the liquid, where the liquid is drawn as its material.
    liquid_micro_pipeline: wgpu::RenderPipeline,
    water_layout: wgpu::BindGroupLayout,
    water_uniform: wgpu::Buffer,
    water_sampler: wgpu::Sampler,
    reflection: Option<Reflection>,
    /// Whether this frame's reflection was drawn, so the water shows it.
    reflecting: std::cell::Cell<bool>,
    /// What a liquid shows this frame. Under [`Reflections::Shifted`] it takes no microtexture in
    /// any camera (`Terrain.dll:0x100447f0`-`0x1004480e`).
    reflections: std::cell::Cell<Reflections>,
    /// The landscape's squares at both levels, where the map has them, and the level each square
    /// was last drawn at: the landscape's groups lead [`TerrainRenderer::groups`], and their faces
    /// lead the index buffer, at level 0 throughout as it is made.
    levels: Option<parkan_world::terrain::Levels>,
    chosen: Vec<u8>,
}

impl TerrainRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        terrain: &Terrain,
        textures: &GpuTextures,
        points: &PointBuffer,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("terrain.wgsl"),
            source: wgpu::ShaderSource::Wgsl(source().into()),
        });
        let uniform = |binding, visibility| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("terrain frame"),
            entries: &[
                uniform(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                uniform(1, wgpu::ShaderStages::VERTEX),
            ],
        });
        let group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("terrain layers"),
            entries: &[
                // The vertex stage shades with the materials' colours.
                uniform(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                texture(1),
                texture(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                texture(4),
                texture(5),
                texture(6),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("terrain"),
            bind_group_layouts: &[Some(&frame_layout), Some(&group_layout)],
            immediate_size: 0,
        });
        let water_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water"),
            entries: &[
                uniform(0, wgpu::ShaderStages::FRAGMENT),
                texture(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let water_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("water"),
            bind_group_layouts: &[Some(&frame_layout), Some(&group_layout), Some(&water_layout)],
            immediate_size: 0,
        });
        let make = |label: &str,
                    layout: &wgpu::PipelineLayout,
                    fragment: &str,
                    blend: Option<wgpu::BlendState>,
                    (depth_write, depth_compare): (bool, wgpu::CompareFunction)| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<GpuVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x2, 4 => Float32
                        ],
                    })],
                },
                primitive: ground_primitive(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(depth_compare),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        // No blend on the ground or the water drawn as itself: both are opaque, and read so
        // (docs/03, "The ground draws opaque"). The ground surface takes its mode from the fixed
        // `CShade+0xbf4`, filled from translate index 0 -- `ONE`/`ZERO` -- rather than from the
        // layer material's flags byte, and the water's REFLECTION_SHIFTED surface writes mode 0
        // outright (`Terrain.dll:0x1002cdd0`). Every item of the cell draw tests and writes depth
        // (`0x100449af`, `0x100449b8`).
        let solid = (true, wgpu::CompareFunction::Greater);
        let pipeline = make("terrain", &pipeline_layout, "fs_main", None, solid);
        let reflection_pipeline = make("terrain reflection", &pipeline_layout, "fs_main", None, solid);
        let water_pipeline = make("water", &water_pipeline_layout, "fs_water", None, solid);
        let mirrored_liquid_pipeline = make(
            "mirrored liquid",
            &pipeline_layout,
            "fs_mirrored_liquid",
            Some(mirrored_liquid_blend()),
            solid,
        );
        let in_frame_liquid_pipeline = make(
            "mirrored liquid in the frame",
            &pipeline_layout,
            "fs_mirrored_liquid",
            Some(mirrored_liquid_blend()),
            (true, wgpu::CompareFunction::Always),
        );
        // The microtexture's item tests depth and writes none (`0x1002ba04`, `0x1002ba0e`), over
        // the very triangles the liquid's own item wrote.
        let liquid_micro_pipeline = make(
            "liquid microtexture",
            &pipeline_layout,
            "fs_liquid_micro",
            Some(liquid_micro_blend()),
            (false, wgpu::CompareFunction::GreaterEqual),
        );

        let frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("terrain frame"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_bind_group = points.bind(device, "terrain frame", &frame_layout, &frame);
        let reflection_frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("reflection frame"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let reflection_frame_bind_group =
            points.bind(device, "reflection frame", &frame_layout, &reflection_frame);
        let water_uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("water"),
            size: std::mem::size_of::<WaterUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // Phase 10's two stages both filter by point (`Ngi32.dll` record 16).
        let water_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("reflection"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let gpu_vertices: Vec<GpuVertex> = terrain
            .vertices
            .iter()
            .map(|v| GpuVertex {
                position: v.position,
                normal: v.normal,
                uv1: v.uv1,
                uv2: v.uv2,
                blend: v.blend,
            })
            .collect();
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("terrain vertices"),
            contents: bytemuck::cast_slice(&gpu_vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("terrain indices"),
            contents: bytemuck::cast_slice(&terrain.indices),
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        });

        // Where the buildings cut the landscape away (docs/03, "Placing a building cuts the
        // landscape"): nothing of the ground draws inside an inner ring.
        let (cut_origin, cut_w, cut_h, cut_texels) = cut_mask(&terrain.cuts);
        let cut_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("terrain cuts"),
            size: wgpu::Extent3d { width: cut_w, height: cut_h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &cut_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &cut_texels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(cut_w),
                rows_per_image: Some(cut_h),
            },
            wgpu::Extent3d { width: cut_w, height: cut_h, depth_or_array_layers: 1 },
        );
        let cut_view = cut_texture.create_view(&Default::default());
        let cut = [
            cut_origin[0],
            cut_origin[1],
            CUT_TEXELS_PER_UNIT,
            f32::from(u8::from(!terrain.cuts.is_empty())),
        ];
        let cut_size = [cut_w as f32, cut_h as f32, 0.0, 0.0];
        let view_of = |layer: Option<&Layer>| textures.view(layer.and_then(|l| l.still.texture));
        let entry = |binding, view| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::TextureView(view),
        };
        let groups = terrain
            .groups
            .iter()
            .map(|g| {
                let uniform = LayersUniform::new(
                    &g.layer1,
                    g.micro1.is_some(),
                    g.layer2.as_ref(),
                    g.micro2.is_some(),
                    g.liquid_micro.as_ref(),
                    // A building's own footing stands where the cut is: it is what fills it.
                    if g.basement { [cut[0], cut[1], cut[2], 0.0] } else { cut },
                    cut_size,
                );
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("terrain layers"),
                    contents: bytemuck::bytes_of(&uniform),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(&g.layer1.material),
                    layout: &group_layout,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() },
                        entry(1, view_of(Some(&g.layer1))),
                        entry(2, view_of(g.layer2.as_ref())),
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::Sampler(&textures.sampler),
                        },
                        entry(4, &cut_view),
                        // A liquid's microtexture takes the first stage's binding, which its
                        // own surface leaves empty.
                        entry(
                            5,
                            textures.view(g.micro1.or(g.liquid_micro.as_ref().and_then(|l| l.still.texture))),
                        ),
                        entry(6, textures.view(g.micro2)),
                    ],
                });
                DrawGroup {
                    start: g.start,
                    count: g.count,
                    bind_group,
                    water: g.water,
                    bed: g.bed,
                    liquid_micro: g.liquid_micro.is_some(),
                }
            })
            .collect();
        Self {
            pipeline,
            frame,
            frame_bind_group,
            vertices,
            indices,
            groups,
            format,
            water_box: terrain.water,
            reflection_pipeline,
            reflection_frame,
            reflection_frame_bind_group,
            water_pipeline,
            mirrored_liquid_pipeline,
            in_frame_liquid_pipeline,
            liquid_micro_pipeline,
            water_layout,
            water_uniform,
            water_sampler,
            reflection: None,
            reflecting: std::cell::Cell::new(false),
            reflections: std::cell::Cell::new(Reflections::Off),
            levels: Some(terrain.levels.clone()).filter(|l| !l.runs.is_empty()),
            chosen: Vec::new(),
        }
    }

    /// Draw each square of the landscape at the level the game's draw picks for it from `eye`,
    /// through a camera of field of view `field`: level 1 from three squares off the eye's,
    /// level 0 nearer, under a field of 0.5 and where a building's patch has reached
    /// (`Terrain.dll:0x1001c024`–`0x1001c29e`, docs/11-effects/, "Bolts, streams and fades").
    /// The landscape's indices are written again only when a square's level changes; the
    /// footings' stand after them, where they were made.
    pub fn choose_levels(&mut self, queue: &wgpu::Queue, eye: Vec3, field: f32) {
        let Some(levels) = &self.levels else { return };
        let chosen = levels.choose([eye.x, eye.y], field);
        if chosen == self.chosen {
            return;
        }
        let (indices, ranges) = levels.compose(&chosen);
        queue.write_buffer(&self.indices, 0, bytemuck::cast_slice(&indices));
        for (g, range) in self.groups.iter_mut().zip(ranges) {
            g.start = range.start;
            g.count = range.end - range.start;
        }
        self.chosen = chosen;
    }

    pub fn prepare(&self, queue: &wgpu::Queue, view_proj: Mat4, lighting: &crate::frame::Lighting) {
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&FrameUniform::new(view_proj, lighting)));
    }

    /// This frame's reflection, for a `screen` of that size seen from `lighting`'s eye through
    /// `scene`, as `reflections` has it: its frame's uniforms written, and under
    /// [`Reflections::Shifted`] its texture made at its side and the water's uniforms with it.
    /// Returns the reflection camera's matrix and its lighting, clipped below the water, or none
    /// with reflections off, on a map without water or with the eye not above it.
    ///
    /// Unless the mirror is `due` -- the scene met a liquid's face in the frame before
    /// (`Terrain.dll:0x10083e20`, `0x10042910`) -- none is drawn, and the water's surface still
    /// reads the texture, as the last mirror drawn left it: the scene's water is the
    /// `REFLECTION_SHIFTED` surface whatever the mirror did (`0x10043af4`-`0x10043b39`).
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_reflection(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        lighting: &crate::frame::Lighting,
        scene: Mat4,
        (width, height): (u32, u32),
        reflections: Reflections,
        due: bool,
    ) -> Option<(Mat4, FrameUniform)> {
        self.reflecting.set(false);
        self.reflections.set(reflections);
        if reflections == Reflections::Off {
            return None;
        }
        let water = self.water_box?;
        let shifted = reflection_view_proj(lighting.eye, &water)?;
        let eye = Vec3::new(lighting.eye.x, lighting.eye.y, 2.0 * water.level - lighting.eye.z);
        // What it draws of the world goes through the world's own planes, and the sky does not.
        let mirrored = |view_proj: Mat4| {
            let world = crate::frame::PassPlanes::WORLD.over(view_proj);
            FrameUniform::new(world, &crate::frame::Lighting { eye, ..lighting.clone() })
                .clipped_below(water.level - CLIP_BELOW_WATER)
        };
        if reflections == Reflections::InFrame {
            let view_proj = mirrored_view_proj(scene, water.level);
            let uniform = mirrored(view_proj);
            queue.write_buffer(&self.reflection_frame, 0, bytemuck::bytes_of(&uniform));
            return due.then_some((view_proj, uniform));
        }
        if !due {
            self.write_water(queue, &water, lighting);
            self.reflecting.set(self.reflection.is_some());
            return None;
        }
        let side = reflection_size(width, height);
        if self.reflection.as_ref().is_none_or(|r| r.side != side) {
            self.reflection = Some(self.make_reflection(device, side));
        }
        let uniform = mirrored(shifted);
        queue.write_buffer(&self.reflection_frame, 0, bytemuck::bytes_of(&uniform));
        self.write_water(queue, &water, lighting);
        self.reflecting.set(true);
        Some((shifted, uniform))
    }

    /// The water's uniforms: its box, and the bump map's drift by the clock.
    fn write_water(&self, queue: &wgpu::Queue, water: &WaterBox, lighting: &crate::frame::Lighting) {
        let drift = (lighting.clock_ms.rem_euclid(EMBM_BUMP_MOVE) / EMBM_BUMP_MOVE) as f32;
        let w = WaterUniform {
            box_: [water.min[0], water.min[1], water.max[0], water.max[1]],
            bump: [drift, EMBM_BUMP_TILE, EMBM_COEFF, EMBM_MAX_VAL],
        };
        queue.write_buffer(&self.water_uniform, 0, bytemuck::bytes_of(&w));
    }

    fn make_reflection(&self, device: &wgpu::Device, side: u32) -> Reflection {
        let size = wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 };
        let texture = |label, format, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let colour = texture(
            "reflection",
            self.format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let depth = texture("reflection depth", DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let water = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water"),
            layout: &self.water_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.water_uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&colour) },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.water_sampler),
                },
            ],
        });
        Reflection { side, colour, depth, water }
    }

    /// The reflection's colour and depth targets, once made.
    pub fn reflection_targets(&self) -> Option<(&wgpu::TextureView, &wgpu::TextureView)> {
        self.reflection.as_ref().map(|r| (&r.colour, &r.depth))
    }

    /// The ground as the camera above the water sees it: a liquid's bed is not drawn
    /// (`0x10043c43`), and the water shows this frame's reflection where there is one. With
    /// [`Reflections::Off`] a liquid is drawn as its material, and its microtexture after it, in
    /// the layer after the liquid's (`0x10043a4c`-`0x10043a62`); under [`Reflections::InFrame`]
    /// the scene's camera passes over its faces, whether the mirror was drawn or not
    /// (`0x1004449b`).
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.frame_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        let reflection = self.reflection.as_ref().filter(|_| self.reflecting.get());
        let left_out = self.reflections.get() == Reflections::InFrame;
        for g in self.groups.iter().filter(|g| !g.bed && !(g.water && left_out)) {
            match reflection {
                Some(r) if g.water => {
                    pass.set_pipeline(&self.water_pipeline);
                    pass.set_bind_group(2, &r.water, &[]);
                }
                _ => pass.set_pipeline(&self.pipeline),
            }
            pass.set_bind_group(1, &g.bind_group, &[]);
            pass.draw_indexed(g.start..g.start + g.count, 0, 0..1);
        }
        if self.reflections.get() == Reflections::Off {
            self.draw_liquid_micro(pass);
        }
    }

    /// The liquids' microtextures over the liquids just drawn, through the same camera.
    fn draw_liquid_micro(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.liquid_micro_pipeline);
        for g in self.groups.iter().filter(|g| g.liquid_micro && !g.bed) {
            pass.set_bind_group(1, &g.bind_group, &[]);
            pass.draw_indexed(g.start..g.start + g.count, 0, 0..1);
        }
    }

    /// The ground into the reflection: every face but the beds' and the liquids', which the
    /// game's mirror passes over wherever its eye stands, its under-water flag never set
    /// (`Terrain.dll:0x10043cea`, `0x10046658`). The liquids' own faces follow in
    /// [`TerrainRenderer::draw_reflection_liquid`].
    pub fn draw_reflection(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.reflection_pipeline);
        pass.set_bind_group(0, &self.reflection_frame_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        for g in self.groups.iter().filter(|g| !g.bed && !g.water) {
            pass.set_bind_group(1, &g.bind_group, &[]);
            pass.draw_indexed(g.start..g.start + g.count, 0, 0..1);
        }
    }

    /// The liquids' own faces into the reflection: under `REFLECTION_SHIFTED` the mirror's camera
    /// files a liquid's face in group 1's layer 1, after the ground, the objects' solid batches
    /// and the sky, as an ordinary surface with no microtexture (`0x1004480e`), depth-tested and
    /// written, and at a tenth of itself over what it mirrors ([`MIRRORED_LIQUID_ALPHA`]). The
    /// objects' see-through batches and every sprite come after it, and its depth hides them.
    ///
    /// Under `REFLECTION` they go to layer 12, after everything else the mirror holds, the
    /// sprites among it, with no depth test (`0x1004452f`, `0x10044984`), and their microtexture
    /// is doubled over them in layer 13 (`0x10043a4c`).
    pub fn draw_reflection_liquid(&self, pass: &mut wgpu::RenderPass<'_>) {
        let in_frame = self.reflections.get() == Reflections::InFrame;
        pass.set_pipeline(if in_frame {
            &self.in_frame_liquid_pipeline
        } else {
            &self.mirrored_liquid_pipeline
        });
        pass.set_bind_group(0, &self.reflection_frame_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        for g in self.groups.iter().filter(|g| !g.bed && g.water) {
            pass.set_bind_group(1, &g.bind_group, &[]);
            pass.draw_indexed(g.start..g.start + g.count, 0, 0..1);
        }
        if in_frame {
            self.draw_liquid_micro(pass);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TUT_1: WaterBox = WaterBox { min: [385.5, 255.8], max: [1480.5, 1531.7], level: -1.7255 };

    /// The landscape's edge about a building runs straight along the contour's sides, where a mask
    /// of whole texels had it go by steps of half a metre.
    #[test]
    fn the_mask_cuts_along_a_contours_own_sides_and_not_by_its_texels() {
        let ring = vec![[10.0, 10.0], [40.0, 17.0], [33.0, 45.0], [6.0, 30.0]];
        let far = vec![[100.0, 100.0], [110.0, 100.0], [105.0, 112.0]];
        let (lo, w, h, mask) = cut_mask(&[ring.clone(), far.clone()]);
        // As the shader reads it.
        let cut = |p: glam::Vec2| {
            let t = (p - glam::Vec2::from(lo)) * CUT_TEXELS_PER_UNIT - 0.5;
            let (i, f) = (t.floor(), t - t.floor());
            let at = |dx: usize, dy: usize| {
                let (x, y) = (i.x as usize + dx, i.y as usize + dy);
                assert!(x < w as usize && y < h as usize);
                f32::from(mask[y * w as usize + x]) / 255.0
            };
            let row = |dy| at(0, dy) * (1.0 - f.x) + at(1, dy) * f.x;
            row(0) * (1.0 - f.y) + row(1) * f.y > 0.5
        };
        for ring in [&ring, &far] {
            for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                let (a, b) = (glam::Vec2::from(*a), glam::Vec2::from(*b));
                let inward = (b - a).perp().normalize();
                // Along the side, but for the metre at each corner, where the blend rounds it.
                let long = a.distance(b);
                for k in 0..200 {
                    let p = a + (b - a) / long * (1.0 + (long - 2.0) * k as f32 / 199.0);
                    assert!(cut(p + inward * 0.03), "3 cm inside at {p}");
                    assert!(!cut(p - inward * 0.03), "3 cm outside at {p}");
                }
            }
        }
        assert!(cut(glam::Vec2::new(22.0, 25.0)) && !cut(glam::Vec2::new(70.0, 70.0)));
        assert_eq!(cut_mask(&[]), ([0.0; 2], 1, 1, vec![0]));
    }

    #[test]
    fn the_grounds_and_the_objects_shaders_parse_with_the_shade_ahead_of_them() {
        for (label, text) in [("terrain", source()), ("model", crate::models::source())] {
            let module = wgpu::naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{label}: {e}"));
            wgpu::naga::valid::Validator::new(
                wgpu::naga::valid::ValidationFlags::all(),
                wgpu::naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        }
    }

    /// What stands over the water is drawn in the frame where its mirror image under the water
    /// would be, and the water's own points where they are.
    #[test]
    fn the_mirror_in_the_frame_draws_a_point_where_its_image_under_the_water_is() {
        let eye = Vec3::new(700.0, 600.0, 14.0);
        let view = Mat4::look_at_rh(eye, Vec3::new(800.0, 700.0, 0.0), Vec3::Z);
        let scene = Mat4::perspective_infinite_reverse_rh(0.9, 4.0 / 3.0, 0.5) * view;
        let mirrored = mirrored_view_proj(scene, TUT_1.level);
        let tree = Vec3::new(790.0, 705.0, 9.0);
        let image = Vec3::new(tree.x, tree.y, 2.0 * TUT_1.level - tree.z);
        let shore = Vec3::new(780.0, 690.0, TUT_1.level);
        assert!((mirrored.project_point3(tree) - scene.project_point3(image)).length() < 1e-4);
        assert!((mirrored.project_point3(shore) - scene.project_point3(shore)).length() < 1e-4);
        assert!(mirrored.project_point3(tree).y < scene.project_point3(tree).y, "it hangs down");
    }

    #[test]
    fn a_groups_uniform_carries_each_materials_own_colours() {
        use parkan_world::textures::{Look, Phase};
        let look = |diffuse: [f32; 3], ambient: [f32; 3]| Look {
            material: "M".into(),
            blend_mode: 0,
            still: Phase { diffuse, ambient, ..Phase::PLAIN },
            animation: None,
        };
        // ENV_NLAVA's diffuse and ambient, alone and with its microtexture drawn.
        let lava = look([180.0 / 255.0, 30.0 / 255.0, 0.0], [0.0, 47.0 / 255.0, 0.0]);
        let u = LayersUniform::new(&lava, true, None, false, None, [0.0; 4], [0.0; 4]);
        assert_eq!(u.diffuse1, [180.0 / 255.0, 30.0 / 255.0, 0.0, 1.0]);
        assert_eq!(u.ambient1, [0.0, 47.0 / 255.0, 0.0, 0.0]);
        assert_eq!((u.diffuse2[3], u.ambient2[3]), (0.0, 0.0), "no second material");
        let over = look([1.0; 3], [0.0; 3]);
        let u = LayersUniform::new(&lava, false, Some(&over), true, None, [0.0; 4], [0.0; 4]);
        assert_eq!((u.diffuse1[3], u.diffuse2, u.ambient2[3], u.alpha[0]), (0.0, [1.0; 4], 1.0, 1.0));
        assert_eq!(u.liquid_micro[3], 0.0, "no liquid's microtexture");
    }

    /// A liquid's microtexture is its twin material whole: `ENV_NLAVA_M`'s diffuse and ambient,
    /// both (255, 255, 0), light it, where the ground's second stage takes the texture alone.
    #[test]
    fn a_liquids_microtexture_is_lit_by_its_twins_own_colours() {
        use parkan_world::textures::{Look, Phase};
        let look = |diffuse: [f32; 3], ambient: [f32; 3]| Look {
            material: "M".into(),
            blend_mode: 0,
            still: Phase { diffuse, ambient, ..Phase::PLAIN },
            animation: None,
        };
        let lava = look([180.0 / 255.0, 30.0 / 255.0, 0.0], [0.0, 47.0 / 255.0, 0.0]);
        let twin = look([1.0, 1.0, 0.0], [1.0, 1.0, 0.0]);
        let u = LayersUniform::new(&lava, false, None, false, Some(&twin), [0.0; 4], [0.0; 4]);
        assert_eq!(u.diffuse1[3], 0.0, "no second stage on the liquid's own surface");
        assert_eq!((u.liquid_micro, u.liquid_micro_ambient), ([1.0, 1.0, 0.0, 1.0], [1.0, 1.0, 0.0, 0.0]));
    }

    /// In the mirror a liquid's face goes over what it mirrors at a tenth of itself,
    /// `SRCALPHA`/`INVSRCALPHA` (`Terrain.dll:0x100447d9`, `0x100447e6`): over a mirrored hill
    /// the texel keeps nine tenths of the hill. Its microtexture goes over the liquid
    /// `DESTCOLOR`/`SRCCOLOR`, twice its colour times what is there, and a texel of 127 leaves it
    /// all but as it was.
    #[test]
    fn the_mirror_keeps_nine_tenths_of_what_lies_behind_a_liquid_and_the_microtexture_doubles() {
        let mix = mirrored_liquid_blend().color;
        assert_eq!(
            (mix.src_factor, mix.dst_factor, mix.operation),
            (wgpu::BlendFactor::SrcAlpha, wgpu::BlendFactor::OneMinusSrcAlpha, wgpu::BlendOperation::Add)
        );
        let (hill, liquid) = (0.6_f32, 0.2_f32);
        let texel = liquid * MIRRORED_LIQUID_ALPHA + hill * (1.0 - MIRRORED_LIQUID_ALPHA);
        assert!((texel - 0.56).abs() < 1e-6, "{texel}");
        let double = liquid_micro_blend().color;
        assert_eq!(
            (double.src_factor, double.dst_factor, double.operation),
            (wgpu::BlendFactor::Dst, wgpu::BlendFactor::Src, wgpu::BlendOperation::Add)
        );
        let there = 0.5_f32;
        assert!((LIQUID_MICRO_FOG * there + there * LIQUID_MICRO_FOG - there).abs() < 0.002);
        assert_eq!(
            liquid_micro_blend().alpha.dst_factor,
            wgpu::BlendFactor::One,
            "the target keeps its alpha"
        );
    }

    /// The mirror's frame is a mirror: its handedness is the scene camera's turned round. So a
    /// face lying on the shore, seen from above by the scene and from beneath by the mirror,
    /// winds the same way in both, and a cull mode that kept it in the scene would keep its
    /// underside in the mirror. The game sets none for either -- the landscape's draws carry
    /// flag 4, culling off -- and every ground pass here culls nothing.
    #[test]
    fn the_ground_is_drawn_from_both_sides_in_the_scene_and_in_the_mirror() {
        let eye = Vec3::new(700.0, 600.0, 30.0);
        let scene = Mat4::perspective_infinite_reverse_rh(1.0, 4.0 / 3.0, 0.5)
            * Mat4::look_at_rh(eye, Vec3::new(900.0, 1000.0, TUT_1.level), Vec3::Z);
        let mirror = reflection_view_proj(eye, &TUT_1).unwrap();
        let handedness = |m: Mat4| {
            let r = m.transpose();
            glam::Mat3::from_cols(r.x_axis.truncate(), r.y_axis.truncate(), r.w_axis.truncate()).determinant()
        };
        assert!(handedness(scene) * handedness(mirror) < 0.0, "a mirror");
        let face =
            [Vec3::new(880.0, 980.0, 2.0), Vec3::new(920.0, 980.0, 2.0), Vec3::new(900.0, 1010.0, 2.0)];
        let winding = |m: Mat4| {
            let [a, b, c] = face.map(|p| m.project_point3(p).truncate());
            (b - a).perp_dot(c - a)
        };
        assert!(winding(scene) * winding(mirror) > 0.0, "its top and its underside wind alike");
        assert_eq!(ground_primitive().cull_mode, None);
    }

    #[test]
    fn the_reflection_is_256_at_any_real_screen_and_a_power_of_two_below() {
        assert_eq!(
            [reflection_size(640, 480), reflection_size(1920, 1080), reflection_size(300, 200)],
            [256, 256, 128]
        );
    }

    #[test]
    fn a_point_of_the_water_lands_where_the_water_looks_it_up_and_a_point_above_where_its_line_crosses() {
        let eye = Vec3::new(700.0, 600.0, 30.0);
        let m = reflection_view_proj(eye, &TUT_1).unwrap();
        let uv = |p: Vec3| {
            let c = m * p.extend(1.0);
            let ndc = c.truncate() / c.w;
            ((ndc.x + 1.0) / 2.0, (1.0 - ndc.y) / 2.0)
        };
        let on_water = Vec3::new(900.0, 1000.0, TUT_1.level);
        let (u, v) = uv(on_water);
        let want = (1.0 - (1000.0 - 255.8) / (1531.7 - 255.8), 1.0 - (900.0 - 385.5) / (1480.5 - 385.5));
        assert!((u - want.0).abs() < 1e-4 && (v - want.1).abs() < 1e-4, "{u} {v} against {want:?}");
        // A treetop 20 above the water is seen through the water where the mirrored eye's
        // line to it crosses the plane.
        let top = Vec3::new(900.0, 1000.0, TUT_1.level + 20.0);
        let mirrored = Vec3::new(eye.x, eye.y, 2.0 * TUT_1.level - eye.z);
        let s = (TUT_1.level - mirrored.z) / (top.z - mirrored.z);
        let crossing = mirrored + (top - mirrored) * s;
        let (u2, v2) = uv(top);
        let (cu, cv) = uv(crossing.with_z(TUT_1.level));
        assert!((u2 - cu).abs() < 1e-4 && (v2 - cv).abs() < 1e-4);
        let depth = |p: Vec3| {
            let c = m * p.extend(1.0);
            c.z / c.w
        };
        assert!(depth(top) > depth(top + Vec3::Z * 50.0), "nearer is greater");
        assert!(
            reflection_view_proj(Vec3::new(700.0, 600.0, -5.0), &TUT_1).is_none(),
            "no reflection from under it"
        );
    }
}
