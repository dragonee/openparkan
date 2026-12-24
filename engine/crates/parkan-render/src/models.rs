//! Drawing the placed objects built by `parkan_world::models`.
//!
//! One pipeline per blend mode the materials name, as `Ngi32.dll`'s mode table
//! gives them (`docs/07-objects.md`): 0 draws opaque; 1 `SRCALPHA/ZERO`; 2
//! `SRCALPHA/ONE`, additive; 3 `ZERO/SRCCOLOR`; 4 `SRCALPHA/INVSRCALPHA`; 5
//! `DESTCOLOR/SRCCOLOR`. Every mode but 0 also alpha-tests against 1, so it drops the
//! fragments whose alpha is 0. Each mode has two pipelines, one for the queue's first list,
//! which writes depth whatever it blends, and one for the translucent second list, drawn
//! after it without writing depth (docs/07, "What a blended batch writes"). The second list
//! is the queue's layer 5, which is sorted: its batches draw far to near, whatever each
//! blends with (docs/11, "Effect sprites are drawn far to near").

use std::cell::{Cell, RefCell};

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3};
use parkan_world::models::{Objects, PortalQuad};
use parkan_world::play::RoomLight;
use parkan_world::textures::{Animation, Phase};
use wgpu::util::DeviceExt;

use crate::DEPTH_FORMAT;
use crate::frame::{FrameUniform, PointBuffer};
use crate::textures::GpuTextures;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuVertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    lightmap: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LookUniform {
    diffuse: [f32; 4],
    ambient: [f32; 4],
    fog: [f32; 4],
    cell: [f32; 4],
    /// x 1: a lit batch, which its lightmap shades in place of the scene's lights; y 1: the
    /// alpha test, on for every blend mode but 0.
    lit: [f32; 4],
    /// A portal quad's first corner in the model's frame, and w 1 on a portal quad.
    portal: [f32; 4],
    /// Its fade under a field of one radian: where it starts, where it is whole, and z 1 where
    /// it runs on the square root of the distance (`parkan_world::models::Portal::range`).
    portal_range: [f32; 4],
    /// The specular colour, and its power word in w.
    specular: [f32; 4],
}

impl LookUniform {
    /// A phase as the shade takes it (docs/10, "The lit colour is the game's own"): diffuse
    /// with the ambient alpha, the ambient colour, the specular with its power, and the
    /// cell's rectangle. A lit batch keeps its diffuse, which the shader makes its
    /// self-light (docs/07, "How a lightmapped batch is drawn").
    ///
    /// A portal quad's alpha replaces the phase's by its distance from the eye
    /// (`Terrain.dll:0x1002c4d0`, docs/24, "A building is drawn cell by cell through its
    /// portals"); the shader takes it from `portal`.
    fn new(phase: &Phase, blend_mode: u8, lit: bool, portal: Option<PortalQuad>) -> Self {
        let [dr, dg, db] = phase.diffuse;
        let [ar, ag, ab] = phase.ambient;
        let [sr, sg, sb] = phase.specular;
        let (portal, portal_range) = match portal {
            Some(p) => {
                let [x, y, z] = p.anchor;
                let [near, far, root] = p.kind.range();
                ([x, y, z, 1.0], [near, far, root, 0.0])
            }
            None => ([0.0; 4], [0.0; 4]),
        };
        Self {
            diffuse: [dr, dg, db, phase.alpha],
            ambient: [ar, ag, ab, 1.0],
            fog: crate::frame::fog_toward(blend_mode),
            cell: phase.cell,
            lit: [f32::from(u8::from(lit)), f32::from(u8::from(blend_mode != 0)), 0.0, 0.0],
            portal,
            portal_range,
            specular: [sr, sg, sb, f32::from(phase.power)],
        }
    }
}

/// The objects' shader: the shade's functions, then the objects' own.
pub(crate) fn source() -> String {
    format!("{}\n{}", crate::shade::SHADE_WGSL, include_str!("model.wgsl"))
}

/// An instance's uniform: its matrix, the colour a view paints it in, whose it is, and the six
/// lights its building shines on it.
const INSTANCE_FLOATS: usize = 72;
/// Where the uniform keeps the paint and the owner, in bytes.
const INSTANCE_PAINT_AT: u64 = 64;
const INSTANCE_OWNER_AT: u64 = 80;
/// Where it keeps whether the instance takes the sun's two lights: the word after the owner.
const INSTANCE_SUNLESS_AT: u64 = 84;
/// Whether the six lights are on, the word after that, and the lights.
const INSTANCE_ROOM_ON_AT: u64 = 88;
const INSTANCE_ROOM_AT: u64 = 96;

/// The blend modes a pipeline exists for, opaque first.
pub const BLEND_MODES: [u8; 6] = [0, 1, 2, 3, 4, 5];

/// The pipelines in draw order: every mode of the queue's first list, then every mode of the
/// translucent second list (`Terrain.dll:0x10032f10`).
fn passes() -> impl Iterator<Item = (u8, bool)> {
    [false, true].into_iter().flat_map(|translucent| BLEND_MODES.map(|mode| (mode, translucent)))
}

fn blend_state(mode: u8) -> Option<wgpu::BlendState> {
    use wgpu::BlendFactor as F;
    let colour = |src, dst| wgpu::BlendComponent {
        src_factor: src,
        dst_factor: dst,
        operation: wgpu::BlendOperation::Add,
    };
    let (src, dst) = match mode {
        1 => (F::SrcAlpha, F::Zero),
        2 => (F::SrcAlpha, F::One),
        3 => (F::Zero, F::Src),
        4 => (F::SrcAlpha, F::OneMinusSrcAlpha),
        5 => (F::Dst, F::Src),
        _ => return None,
    };
    Some(wgpu::BlendState { color: colour(src, dst), alpha: colour(F::One, F::OneMinusSrcAlpha) })
}

struct DrawGroup {
    start: u32,
    count: u32,
    mode: u8,
    lit: bool,
    /// Filed in the queue's second list: drawn last, writing no depth.
    translucent: bool,
    /// The first vertex its index list names, in the model's frame: what the sorted layer
    /// measures its distance from the camera to ([`see_through_distance`]).
    anchor: Vec3,
    portal: Option<PortalQuad>,
    look: wgpu::Buffer,
    /// A bind group for each texture the material's phases draw, and the one drawn now.
    bind_groups: Vec<(Option<usize>, wgpu::BindGroup)>,
    current: Cell<usize>,
    animation: Option<Animation>,
}

/// A model's batches as they draw: each one's look in a uniform of its own, and a bind group
/// for each texture its material's phases take.
fn draw_groups(
    device: &wgpu::Device,
    look_layout: &wgpu::BindGroupLayout,
    textures: &GpuTextures,
    m: &parkan_world::models::Model,
) -> Vec<DrawGroup> {
    m.groups
        .iter()
        .map(|g| {
            // A lit batch draws opaque, with no alpha test (docs/07, "How a
            // lightmapped batch is drawn").
            let lit = g.lightmap.is_some();
            let mode = if lit { 0 } else { g.look.blend_mode };
            // Display space: the shader forms the lit colour from them, then decodes it.
            let uniform = LookUniform::new(&g.look.still, mode, lit, g.portal);
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&g.look.material),
                contents: bytemuck::bytes_of(&uniform),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            let mut bind_groups: Vec<(Option<usize>, wgpu::BindGroup)> = Vec::new();
            let phases = std::iter::once(&g.look.still)
                .chain(g.look.animation.iter().flat_map(|a| a.keys.iter().map(|k| &k.0)));
            for phase in phases {
                if bind_groups.iter().any(|(t, _)| *t == phase.texture) {
                    continue;
                }
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(&g.look.material),
                    layout: look_layout,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(textures.view(phase.texture)),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&textures.sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(textures.view(g.lightmap)),
                        },
                    ],
                });
                bind_groups.push((phase.texture, bind_group));
            }
            let anchor = m
                .indices
                .get(g.start as usize)
                .and_then(|&v| m.vertices.get(v as usize))
                .map_or(Vec3::ZERO, |v| Vec3::from_array(v.position));
            DrawGroup {
                start: g.start,
                count: g.count,
                mode,
                lit,
                // A batch is filed translucent by its phase's ambient alpha below
                // 1, or its word's 8 or `0x100` (`Terrain.dll:0x1004555e`-
                // `0x10045598`).
                translucent: g.look.translucent() || g.portal.is_some() || g.see_through,
                anchor,
                portal: g.portal,
                look: buffer,
                bind_groups,
                current: Cell::new(0),
                animation: g.look.animation.clone(),
            }
        })
        .collect()
}

struct GpuModel {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    groups: Vec<DrawGroup>,
    /// Where this model's played materials stand, 0..1, in place of the world clock: what a
    /// `CHANNEL_MATERIAL` channel hands a unit's node (docs/28-chassis.md, "The belt is a
    /// material a channel plays"). `None` on everything else, which plays on the clock.
    phase: Cell<Option<f32>>,
}

struct GpuInstance {
    model: usize,
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    visible: bool,
    /// Where it stands, as its uniform has it: what carries a batch's first vertex into the
    /// world for the sorted layer.
    matrix: Cell<Mat4>,
    /// Whose it is, which an owner-only point light is matched against; 0 on what nobody owns.
    owner: Cell<u32>,
    /// It takes neither of the sun's two lights ([`ModelRenderer::set_instance_sunless`]).
    sunless: Cell<bool>,
    /// What its building's rooms shine on it ([`ModelRenderer::set_instance_room_light`]).
    room: Cell<Option<RoomLight>>,
    /// The doorway batches its draw passes over ([`ModelRenderer::set_passed_over`]).
    passed_over: RefCell<Vec<usize>>,
    /// The water's mirror draws it too: its class is in the mirror's object mask
    /// (`parkan_world::models::MIRROR_CLASSES`).
    in_mirror: bool,
    /// The mirror drawn into the frame draws it: as the scene does, unless
    /// [`ModelRenderer::set_mirrored`] says otherwise.
    mirrored: bool,
    /// A fifth slot, drawn by [`ModelRenderer::draw_own_view`] and not with the scene.
    own_view: bool,
}

/// The frame uniforms of a second look at some instances, as [`ModelRenderer::view_frame`]
/// makes them.
pub struct ViewFrame {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// The view's eye, which its see-through batches are sorted from.
    eye: Cell<Vec3>,
}

pub struct ModelRenderer {
    /// Blend mode, translucent, pipeline, in draw order.
    pipelines: Vec<(u8, bool, wgpu::RenderPipeline)>,
    frame_layout: wgpu::BindGroupLayout,
    /// The scene's point lights, which every view of the instances reads.
    points: PointBuffer,
    look_layout: wgpu::BindGroupLayout,
    frame: wgpu::Buffer,
    frame_bind_group: wgpu::BindGroup,
    /// The scene's eye, which its see-through batches are sorted from.
    eye: Cell<Vec3>,
    models: Vec<GpuModel>,
    instances: Vec<GpuInstance>,
}

/// How far a see-through batch stands from the camera, as the sorted layer asks its item
/// (slot 5, `Terrain.dll:0x1003c340`): the distance from the camera's place to the **first
/// vertex the batch's index list names** (slot 6, `0x1003c4e0`), carried into the world by the
/// item's matrix. Not the batch's middle, nor its object's: a long batch is filed by one
/// corner.
pub fn see_through_distance(eye: Vec3, matrix: Mat4, first_vertex: Vec3) -> f32 {
    matrix.transform_point3(first_vertex).distance(eye)
}

/// An object's placement: `T(position) · Rz(rotation) · S(scale)`.
pub fn placement(position: [f32; 3], rotation: f32, scale: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(
        Vec3::splat(scale),
        Quat::from_rotation_z(rotation),
        Vec3::from(position),
    )
}

fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

impl ModelRenderer {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        objects: &Objects,
        textures: &GpuTextures,
        points: &PointBuffer,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("model.wgsl"),
            source: wgpu::ShaderSource::Wgsl(source().into()),
        });
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("model frame"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                uniform_entry(1, wgpu::ShaderStages::VERTEX),
            ],
        });
        let instance_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("model instance"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::VERTEX)],
        });
        let look_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("model look"),
            entries: &[
                // The vertex stage takes a portal quad's fade from it.
                uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("model"),
            bind_group_layouts: &[Some(&frame_layout), Some(&instance_layout), Some(&look_layout)],
            immediate_size: 0,
        });
        let pipelines = passes()
            .map(|(mode, translucent)| {
                let blend = blend_state(mode);
                let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("model"),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        compilation_options: Default::default(),
                        buffers: &[Some(wgpu::VertexBufferLayout {
                            array_stride: std::mem::size_of::<GpuVertex>() as u64,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![
                                0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x2
                            ],
                        })],
                    },
                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::TriangleList,
                        front_face: wgpu::FrontFace::Ccw,
                        // `Ngi32.dll:0x10007662`: a mesh batch's draw flags carry 4, culling
                        // off, so every batch is two-sided.
                        cull_mode: None,
                        ..Default::default()
                    },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        // The draw item's ZWRITEENABLE: 1, and 0 in the translucent layer 5
                        // (`Terrain.dll:0x10045b1e`); the blend mode leaves it alone.
                        depth_write_enabled: Some(!translucent),
                        depth_compare: Some(wgpu::CompareFunction::Greater),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some("fs_main"),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                });
                (mode, translucent, pipeline)
            })
            .collect();

        let frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("model frame"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_bind_group = points.bind(device, "model frame", &frame_layout, &frame);

        let models = objects
            .models
            .iter()
            .map(|m| {
                let vertices: Vec<GpuVertex> = m
                    .vertices
                    .iter()
                    .map(|v| GpuVertex {
                        position: v.position,
                        normal: v.normal,
                        uv: v.uv,
                        lightmap: v.lightmap,
                    })
                    .collect();
                let groups = draw_groups(device, &look_layout, textures, m);
                GpuModel {
                    vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(&m.name),
                        contents: bytemuck::cast_slice(&vertices),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                    indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(&m.name),
                        contents: bytemuck::cast_slice(&m.indices),
                        usage: wgpu::BufferUsages::INDEX,
                    }),
                    groups,
                    phase: Cell::new(None),
                }
            })
            .collect();

        let instances = objects
            .instances
            .iter()
            .map(|i| {
                let matrix = placement(i.position, i.rotation, i.scale);
                let mut contents = [0.0f32; INSTANCE_FLOATS];
                contents[..16].copy_from_slice(&matrix.to_cols_array());
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("instance"),
                    contents: bytemuck::cast_slice(&contents),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                });
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("instance"),
                    layout: &instance_layout,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }],
                });
                GpuInstance {
                    model: i.model,
                    buffer,
                    bind_group,
                    visible: !i.hidden,
                    matrix: Cell::new(matrix),
                    owner: Cell::new(0),
                    sunless: Cell::new(false),
                    room: Cell::new(None),
                    passed_over: RefCell::default(),
                    in_mirror: i.in_mirror,
                    mirrored: !i.hidden,
                    own_view: i.own_view,
                }
            })
            .collect();

        Self {
            pipelines,
            frame_layout,
            points: points.clone(),
            look_layout,
            frame,
            frame_bind_group,
            eye: Cell::new(Vec3::ZERO),
            models,
            instances,
        }
    }

    /// The batches of `models` taken again from `objects`, whose vertices and instances stand
    /// (`Renderer::redress`).
    pub fn redress(
        &mut self,
        device: &wgpu::Device,
        textures: &GpuTextures,
        objects: &Objects,
        models: &[usize],
    ) {
        for &i in models {
            if let (Some(model), Some(of)) = (self.models.get_mut(i), objects.models.get(i)) {
                model.groups = draw_groups(device, &self.look_layout, textures, of);
            }
        }
    }

    /// Move instance `index` to `matrix`, or hide it from the scene; a view still draws a
    /// hidden instance where it was last put.
    pub fn set_instance(&mut self, queue: &wgpu::Queue, index: usize, matrix: Mat4, visible: bool) {
        if let Some(i) = self.instances.get_mut(index) {
            (i.visible, i.mirrored) = (visible, visible);
            if visible {
                i.matrix.set(matrix);
                queue.write_buffer(&i.buffer, 0, bytemuck::bytes_of(&matrix.to_cols_array()));
            }
        }
    }

    /// Whether the mirror drawn into the frame draws instance `index`, which the scene draws or
    /// does not: a unit's own view is not the mirror camera's (docs/07-objects.md, "The fifth
    /// slot is what the unit's own view draws").
    pub fn set_mirrored(&mut self, index: usize, mirrored: bool) {
        if let Some(i) = self.instances.get_mut(index) {
            i.mirrored = mirrored;
        }
    }

    /// The portal quads of instance `index` that are not drawn, by their batch in its mesh: the
    /// doorways tied to a shut door (`parkan_world::play::Play::shut_doorways`).
    pub fn set_passed_over(&self, index: usize, batches: &[usize]) {
        if let Some(i) = self.instances.get(index)
            && *i.passed_over.borrow() != batches
        {
            i.passed_over.replace(batches.to_vec());
        }
    }

    /// Put instance `index` at `matrix` without showing or hiding it.
    pub fn move_instance(&self, queue: &wgpu::Queue, index: usize, matrix: Mat4) {
        if let Some(i) = self.instances.get(index) {
            i.matrix.set(matrix);
            queue.write_buffer(&i.buffer, 0, bytemuck::bytes_of(&matrix.to_cols_array()));
        }
    }

    /// The colour instance `index` is painted in where a view paints.
    pub fn paint_instance(&self, queue: &wgpu::Queue, index: usize, colour: [f32; 4]) {
        if let Some(i) = self.instances.get(index) {
            queue.write_buffer(&i.buffer, INSTANCE_PAINT_AT, bytemuck::cast_slice(&colour));
        }
    }

    /// Whose instance `index` is: the owner an owner-only point light lights alone
    /// (`Terrain.dll:0x10047a52`), 0 for what no light owns.
    pub fn set_instance_owner(&self, queue: &wgpu::Queue, index: usize, owner: u32) {
        if let Some(i) = self.instances.get(index)
            && i.owner.replace(owner) != owner
        {
            let word = [owner as f32];
            queue.write_buffer(&i.buffer, INSTANCE_OWNER_AT, bytemuck::cast_slice(&word));
        }
    }

    /// Whether instance `index` takes neither of the sun's two lights. The shade's gather passes
    /// over the light manager whose owner answers kind 7, the sky's, under bit 1 of the draw's
    /// mode (`Terrain.dll:0x10047633`-`0x10047653`), and the mesh's draw sets that bit where its
    /// agent's byte `+0x200` is set (`AniMesh.dll:0x10014d9d`): the agent hangs on a node of its
    /// parent whose stream-1 flags carry bit 0 (`0x10007300`-`0x10007367`), a building's
    /// interior (docs/11, "What a light does to a surface").
    pub fn set_instance_sunless(&self, queue: &wgpu::Queue, index: usize, sunless: bool) {
        if let Some(i) = self.instances.get(index)
            && i.sunless.replace(sunless) != sunless
        {
            let word = [if sunless { 1.0f32 } else { 0.0 }];
            queue.write_buffer(&i.buffer, INSTANCE_SUNLESS_AT, bytemuck::cast_slice(&word));
        }
    }

    /// What the rooms of the building instance `index`'s unit stands in shine on it, or `None`
    /// for nothing (docs/24, "A building's rooms light whoever stands in them").
    pub fn set_instance_room_light(&self, queue: &wgpu::Queue, index: usize, light: Option<RoomLight>) {
        let Some(i) = self.instances.get(index) else { return };
        if i.room.replace(light) == light {
            return;
        }
        let on = [if light.is_some() { 1.0f32 } else { 0.0 }];
        queue.write_buffer(&i.buffer, INSTANCE_ROOM_ON_AT, bytemuck::cast_slice(&on));
        if let Some(light) = light {
            let six: Vec<[f32; 4]> = light
                .ways
                .iter()
                .zip(&light.colours)
                .flat_map(|(way, colour)| [way.extend(0.0).to_array(), colour.extend(0.0).to_array()])
                .collect();
            queue.write_buffer(&i.buffer, INSTANCE_ROOM_AT, bytemuck::cast_slice(&six));
        }
    }

    /// Uniforms for a view of its own.
    pub fn view_frame(&self, device: &wgpu::Device) -> ViewFrame {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("model view frame"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = self.points.bind(device, "model view frame", &self.frame_layout, &buffer);
        ViewFrame { buffer, bind_group, eye: Cell::new(Vec3::ZERO) }
    }

    /// A view's uniforms for this frame.
    pub fn prepare_view(&self, queue: &wgpu::Queue, frame: &ViewFrame, uniform: &FrameUniform) {
        let [x, y, z, _] = uniform.eye;
        frame.eye.set(Vec3::new(x, y, z));
        queue.write_buffer(&frame.buffer, 0, bytemuck::bytes_of(uniform));
    }

    /// Where an instance's model's played materials stand, 0..1, in place of the world
    /// clock, or `None` to put them back on it. A unit is drawn one model a node, so this
    /// reaches that node alone; it is not for a model several instances share.
    pub fn set_model_phase(&self, instance: usize, phase: Option<f32>) {
        if let Some(i) = self.instances.get(instance) {
            self.models[i.model].phase.set(phase);
        }
    }

    /// The frame's uniforms, and every played material's phase at the lighting's clock --
    /// or, where its model carries one, at its own: its colours and cell, and the texture
    /// its key names.
    pub fn prepare(&self, queue: &wgpu::Queue, view_proj: Mat4, lighting: &crate::frame::Lighting) {
        self.eye.set(lighting.eye);
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&FrameUniform::new(view_proj, lighting)));
        for model in &self.models {
            let stands = model.phase.get();
            for g in &model.groups {
                let Some(animation) = &g.animation else { continue };
                let phase = match stands {
                    Some(f) => animation.by_fraction(f),
                    None => animation.at(lighting.clock_ms),
                };
                let uniform = LookUniform::new(&phase, g.mode, g.lit, g.portal);
                queue.write_buffer(&g.look, 0, bytemuck::bytes_of(&uniform));
                g.current.set(g.bind_groups.iter().position(|(t, _)| *t == phase.texture).unwrap_or(0));
            }
        }
    }

    /// Every group of the first list, mode by mode, then the translucent groups far to near.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.frame_bind_group, &[]);
        let scene = self.instances.iter().filter(|i| i.visible && !i.own_view);
        self.draw_instances(pass, scene, self.eye.get());
    }

    /// Whether a unit's own view shows anything of it this frame.
    pub fn shows_own_view(&self) -> bool {
        self.instances.iter().any(|i| i.visible && i.own_view)
    }

    /// The shown fifth slots, group 1's layers 9 and 10, through the uniforms of their own pass
    /// ([`crate::frame::PassPlanes::OWN_VIEW`]): over the finished scene, tested against each other
    /// alone.
    pub fn draw_own_view(&self, pass: &mut wgpu::RenderPass<'_>, frame: &ViewFrame) {
        pass.set_bind_group(0, &frame.bind_group, &[]);
        let own = self.instances.iter().filter(|i| i.visible && i.own_view);
        self.draw_instances(pass, own, frame.eye.get());
    }

    /// Every shown instance the water's mirror draws, through its uniforms: under
    /// `REFLECTION_SHIFTED` a building and a piece of scenery, and no unit or round, by that
    /// mirror's object mask (`parkan_world::models::MIRROR_CLASSES`); under `REFLECTION`, drawn
    /// `in_frame`, every class.
    ///
    /// The two lists apart, `see_through` the second: the mirror files a liquid's own face
    /// between them, after the solid batches and before the see-through ones, and its depth
    /// hides those (docs/03-terrain.md, "What the mirror draws").
    pub fn draw_through(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frame: &ViewFrame,
        in_frame: bool,
        see_through: bool,
    ) {
        pass.set_bind_group(0, &frame.bind_group, &[]);
        let drawn = move |i: &&GpuInstance| if in_frame { i.mirrored } else { i.visible && i.in_mirror };
        let instances = self.instances.iter().filter(drawn);
        if see_through {
            self.draw_see_through(pass, instances, frame.eye.get());
        } else {
            self.draw_solid(pass, instances);
        }
    }

    /// Only `indices`, shown or hidden, through a view's uniforms; a painted view draws every
    /// group opaque, as the game's panel view sets blend mode 0 (docs/35-hud.md).
    pub fn draw_view(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frame: &ViewFrame,
        indices: &[usize],
        painted: bool,
    ) {
        pass.set_bind_group(0, &frame.bind_group, &[]);
        let instances = indices.iter().filter_map(|&i| self.instances.get(i));
        if !painted {
            self.draw_instances(pass, instances, frame.eye.get());
            return;
        }
        let Some((_, _, opaque)) = self.pipelines.first() else { return };
        pass.set_pipeline(opaque);
        for instance in instances {
            let model = &self.models[instance.model];
            pass.set_bind_group(1, &instance.bind_group, &[]);
            pass.set_vertex_buffer(0, model.vertices.slice(..));
            pass.set_index_buffer(model.indices.slice(..), wgpu::IndexFormat::Uint32);
            for g in &model.groups {
                pass.set_bind_group(2, &g.bind_groups[g.current.get()].1, &[]);
                pass.draw_indexed(g.start..g.start + g.count, 0, 0..1);
            }
        }
    }

    /// The queue's two lists (`Terrain.dll:0x10032c60`): the first mode by mode, which is free
    /// to draw in any order because every item of it writes depth; then the second, layer 5,
    /// each batch an item of its own, far to near from `eye` ([`crate::order::far_to_near`]).
    /// Nothing in the second list writes depth, so its order is all that says which of two
    /// see-through batches lies over the other.
    fn draw_instances<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'_>,
        instances: impl Iterator<Item = &'a GpuInstance> + Clone,
        eye: Vec3,
    ) {
        self.draw_solid(pass, instances.clone());
        self.draw_see_through(pass, instances, eye);
    }

    /// The first list, mode by mode.
    fn draw_solid<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'_>,
        instances: impl Iterator<Item = &'a GpuInstance> + Clone,
    ) {
        for (mode, _, pipeline) in self.pipelines.iter().filter(|(_, translucent, _)| !translucent) {
            pass.set_pipeline(pipeline);
            for instance in instances.clone() {
                let model = &self.models[instance.model];
                let mut bound = false;
                for g in model.groups.iter().filter(|g| g.mode == *mode && !g.translucent) {
                    if !bound {
                        pass.set_bind_group(1, &instance.bind_group, &[]);
                        pass.set_vertex_buffer(0, model.vertices.slice(..));
                        pass.set_index_buffer(model.indices.slice(..), wgpu::IndexFormat::Uint32);
                        bound = true;
                    }
                    pass.set_bind_group(2, &g.bind_groups[g.current.get()].1, &[]);
                    pass.draw_indexed(g.start..g.start + g.count, 0, 0..1);
                }
            }
        }
    }

    /// The second list, far to near from `eye`.
    fn draw_see_through<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'_>,
        instances: impl Iterator<Item = &'a GpuInstance>,
        eye: Vec3,
    ) {
        // Filed as the objects draw: instance by instance, each batch in its model's order.
        let filed: Vec<(&GpuInstance, &DrawGroup)> = instances
            .flat_map(|i| self.models[i.model].groups.iter().filter(|g| g.translucent).map(move |g| (i, g)))
            .filter(|(i, g)| g.portal.is_none_or(|quad| !i.passed_over.borrow().contains(&quad.batch)))
            .collect();
        let distances: Vec<f32> =
            filed.iter().map(|(i, g)| see_through_distance(eye, i.matrix.get(), g.anchor)).collect();
        let mut drawn: Option<(u8, *const GpuInstance)> = None;
        for at in crate::order::far_to_near(&distances) {
            let (instance, g) = filed[at as usize];
            let model = &self.models[instance.model];
            if drawn.is_none_or(|(mode, _)| mode != g.mode) {
                let Some((_, _, pipeline)) =
                    self.pipelines.iter().find(|(mode, translucent, _)| *mode == g.mode && *translucent)
                else {
                    continue;
                };
                pass.set_pipeline(pipeline);
            }
            if drawn.is_none_or(|(_, last)| !std::ptr::eq(last, instance)) {
                pass.set_bind_group(1, &instance.bind_group, &[]);
                pass.set_vertex_buffer(0, model.vertices.slice(..));
                pass.set_index_buffer(model.indices.slice(..), wgpu::IndexFormat::Uint32);
            }
            drawn = Some((g.mode, instance));
            pass.set_bind_group(2, &g.bind_groups[g.current.get()].1, &[]);
            pass.draw_indexed(g.start..g.start + g.count, 0, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_placement_turns_about_z_then_moves() {
        let m = placement([10.0, 20.0, 5.0], std::f32::consts::FRAC_PI_2, 2.0);
        let p = m.transform_point3(Vec3::new(0.0, 1.0, 0.0));
        assert!((p - Vec3::new(8.0, 20.0, 5.0)).length() < 1e-5, "{p}");
    }

    /// Layer 5 files a batch by its first vertex, where its instance puts it: a pane whose
    /// first corner is the far one goes under a pane that stands behind its middle.
    #[test]
    fn see_through_batches_draw_far_to_near_by_their_first_vertex() {
        let eye = Vec3::new(0.0, -10.0, 0.0);
        // A long pane running away from the eye, its list starting at its far end.
        let long = see_through_distance(eye, Mat4::IDENTITY, Vec3::new(0.0, 40.0, 0.0));
        // A small pane 20 away, behind the long one's middle and before its far end.
        let small = see_through_distance(eye, placement([0.0, 10.0, 0.0], 0.0, 1.0), Vec3::ZERO);
        // A third, nearest, turned and scaled by its instance.
        let near = see_through_distance(
            eye,
            placement([0.0, -6.0, 0.0], std::f32::consts::FRAC_PI_2, 2.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        assert!((long - 50.0).abs() < 1e-5 && (small - 20.0).abs() < 1e-5 && (near - 6.0).abs() < 1e-5);
        // Filed nearest first, they draw farthest first.
        assert_eq!(crate::order::far_to_near(&[near, small, long]), [2, 1, 0]);
    }
}
