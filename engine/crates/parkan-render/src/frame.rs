//! What every lit pipeline reads once a frame: the camera, the lights and the fog.
//!
//! Every colour here is the value the files hold. The game's device multiplies, adds and
//! blends the values its textures and its frame store, with no decoding between, and so does
//! this renderer: the scene is drawn into the frame read without sRGB decoding, from textures
//! read the same way (docs/10-sky.md, "The frame holds what the files hold").

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};

/// The scene colour before any sky has sent one: the shader component's state block, one for
/// the whole game (`CID_SHADER` is `terrain.dll CreateShader`, a singleton), is built with
/// (0.2, 0.2, 0.2) (`Terrain.dll:0x1004bbcd`), and only the sky's mask-`0x10` message changes
/// it (docs/10-sky.md, "The scene colour is added to every material").
pub const SHADER_SCENE_COLOUR: [f32; 3] = [0.2; 3];

/// A directional light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// The direction light travels.
    pub direction: Vec3,
    /// In the files' display space; it may pass 1, as a lifted sun does.
    pub colour: [f32; 3],
}

impl Light {
    pub const OFF: Light = Light { direction: Vec3::NEG_Z, colour: [0.0; 3] };
}

/// The most point lights the shaders have room for, 48 bytes each in the 64 KiB every device
/// binds. The game has no such number: it gathers a list for each draw item, every light whose
/// reach meets the object's sphere or the landscape cell's box (`Terrain.dll:0x100479c0`,
/// `0x10047bb0`), and its lighter walks all of it. A light gives nothing past its range, so one
/// list of all of them lights each vertex the same. The missions' own lights come to 215 at most.
pub const MAX_POINT_LIGHTS: usize = 1024;

/// A point light as the shade's lighter takes it (docs/11, "What a light does to a surface"):
/// its colour times the cosine at a vertex times a₀ + a₁ x + a₂ x², x the share of its range
/// left, and nothing past its range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLight {
    pub position: Vec3,
    pub range: f32,
    /// In the files' display space; an effect's light starts as high as 13.
    pub colour: [f32; 3],
    /// Constant, linear and quadratic, on the share of the range left.
    pub attenuation: [f32; 3],
    /// The instances it lights, by the owner they carry, or 0 for every surface in its range:
    /// an owner-only light (`0x80000000`) reaches its owner alone (`Terrain.dll:0x10047a52`).
    pub owner: u32,
}

/// A frame's point lights: those that light everything first, then the owners' own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Points {
    lights: std::sync::Arc<[PointLight]>,
    shared: usize,
}

impl Points {
    /// The lights of `all` a frame seen from `eye` carries, at most [`MAX_POINT_LIGHTS`]: those
    /// that light everything first, then the owners' own, each kind by how near its reach
    /// comes to the eye. One whose reach ends past `sight`, where the fog is whole, lights
    /// nothing that shows, and is left out.
    pub fn nearest(all: &[PointLight], eye: Vec3, sight: f32) -> Self {
        let reach = |l: &PointLight| (l.position.distance(eye) - l.range).max(0.0);
        let mut kept: Vec<PointLight> =
            all.iter().filter(|l| l.range > 0.0 && reach(l) <= sight).copied().collect();
        kept.sort_by(|a, b| (a.owner != 0).cmp(&(b.owner != 0)).then(reach(a).total_cmp(&reach(b))));
        kept.truncate(MAX_POINT_LIGHTS);
        Self { shared: kept.iter().filter(|l| l.owner == 0).count(), lights: kept.into() }
    }

    pub fn as_slice(&self) -> &[PointLight] {
        &self.lights
    }

    /// The lights in the layout the shaders read.
    pub fn uniforms(&self) -> Vec<PointUniform> {
        let uniform = |p: &PointLight| PointUniform {
            position: [p.position.x, p.position.y, p.position.z, p.range],
            colour: [p.colour[0], p.colour[1], p.colour[2], p.owner as f32],
            attenuation: [p.attenuation[0], p.attenuation[1], p.attenuation[2], 0.0],
        };
        self.lights.iter().map(uniform).collect()
    }
}

/// The scene's point lights on the device, which every view of a frame reads: a view that is
/// lit by none says so in its own [`FrameUniform::point_counts`].
#[derive(Clone)]
pub struct PointBuffer(wgpu::Buffer);

impl PointBuffer {
    pub fn new(device: &wgpu::Device) -> Self {
        Self(device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("point lights"),
            size: (MAX_POINT_LIGHTS * std::mem::size_of::<PointUniform>()) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }))
    }

    pub fn write(&self, queue: &wgpu::Queue, points: &Points) {
        queue.write_buffer(&self.0, 0, bytemuck::cast_slice(&points.uniforms()));
    }

    /// A view's bind group: its own frame, then the lights.
    pub fn bind(
        &self,
        device: &wgpu::Device,
        label: &str,
        layout: &wgpu::BindGroupLayout,
        frame: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: frame.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: self.0.as_entire_binding() },
            ],
        })
    }
}

/// The lights and fog a frame is drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct Lighting {
    /// The sun object's two directional lights (`docs/10-sky.md`, "What the sun does
    /// with its seven values").
    pub lights: [Light; 2],
    /// The floor under every lit colour (sky slot 20), as the file gives it: a vertex the
    /// lights leave darker is held up to it, and nothing is added to one they leave brighter
    /// ([`crate::shade::lit`]).
    pub scene_colour: [f32; 3],
    /// As the file gives it: the horizon the camera looks along.
    pub fog_colour: [f32; 3],
    /// The fog's range from the eye, none at `fog_start` and whole at `fog_end`, linear in
    /// the squared distance between ([`crate::shade::fog`]).
    pub fog_start: f32,
    pub fog_end: f32,
    pub eye: Vec3,
    /// The eye's field of view across, radians, which a portal quad's fade is scaled by
    /// (docs/24, "A building is drawn cell by cell through its portals").
    pub field: f32,
    /// The world clock, ms, that material tracks play on.
    pub clock_ms: f64,
    /// The effects' point lights, which the device lights every lit surface with beside the
    /// sun's two (docs/11, "What a light does to a surface").
    pub points: Points,
    /// The camera's infrared, the view's flag `0x20`, which `CCamera::Render` hands the shader
    /// component for the length of its own render (`Terrain.dll:0x10084514`-`0x1008456a`, and
    /// off again at `0x1008481a`): every lit item's material colours and the scene colour go
    /// through [`crate::shade::infrared`]. The colours the sky and the sprites put through
    /// slot 5 -- the fog colour here among them -- come already filtered.
    pub infrared: bool,
}

impl Lighting {
    /// A material's colour as the shade takes it this frame.
    pub fn material(&self, c: [f32; 3]) -> [f32; 3] {
        if self.infrared { crate::shade::infrared(c) } else { c }
    }

    /// The floor under every lit colour as the shade takes it this frame.
    pub fn scene(&self) -> [f32; 3] {
        self.material(self.scene_colour)
    }
}

impl Default for Lighting {
    /// A fixed light and no fog, for a world drawn without an atmosphere. Every mission
    /// directory has a `sky.ske` (`docs/10-sky.md`), so this lights a scene only when
    /// the file fails to load.
    fn default() -> Self {
        Self {
            lights: [
                Light { direction: Vec3::new(-0.35, -0.45, -0.82), colour: [0.85, 0.85, 0.8] },
                Light::OFF,
            ],
            scene_colour: SHADER_SCENE_COLOUR,
            fog_colour: [0.05, 0.06, 0.08],
            fog_start: 0.0,
            fog_end: f32::MAX,
            eye: Vec3::ZERO,
            field: parkan_world::models::PORTAL_FIELD,
            clock_ms: 0.0,
            points: Points::default(),
            infrared: false,
        }
    }
}

/// A point light in the layout the shaders read: the position and the range, the colour and the
/// owner, the three attenuation terms.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PointUniform {
    pub position: [f32; 4],
    pub colour: [f32; 4],
    pub attenuation: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FrameUniform {
    pub view_proj: [f32; 16],
    pub light_direction: [f32; 4],
    pub light_colour: [f32; 4],
    pub second_direction: [f32; 4],
    pub second_colour: [f32; 4],
    pub scene_colour: [f32; 4],
    pub fog_colour: [f32; 4],
    /// Start, end; then the height nothing below draws at, where w is 1 (a reflection's clip
    /// plane).
    pub fog: [f32; 4],
    /// The eye, and in w its field of view across.
    pub eye: [f32; 4],
    /// x 1 where the instances draw in their paint, as a HUD panel's view does; y 1 while the
    /// camera's infrared is on.
    pub paint: [f32; 4],
    /// x how many of the point lights light every surface, which come first; y how many
    /// there are.
    pub point_counts: [f32; 4],
}

/// A pass's own near and far planes, which it puts over the camera's for its length
/// (`Terrain.dll:0x1003d760`; docs/10, "A pass carries its own near plane, far plane and depth
/// range").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassPlanes {
    pub near: f32,
    pub far: f32,
}

impl PassPlanes {
    /// Every pass of the world, its ground, its objects and its effects: nothing nearer than half
    /// a metre is drawn and nothing past 700, where the sky's layers show.
    pub const WORLD: PassPlanes = PassPlanes { near: 0.5, far: 700.0 };
    /// Group 1's layers 9 and 10, the fifth slots a unit's own view draws, its cockpit among them
    /// (docs/07, "A layer is a pass, and the cockpit's two are a frustum of their own").
    pub const OWN_VIEW: PassPlanes = PassPlanes { near: 0.05, far: 10.0 };

    /// The camera `view_proj` with these planes in place of its own: depth 1 at the near one to 0
    /// at the far one, and where a point lies on the picture as it was. A camera without
    /// perspective, the map from above, has no distance in it and is left alone.
    pub fn over(self, view_proj: Mat4) -> Mat4 {
        let along = view_proj.row(3);
        if along.truncate() == Vec3::ZERO {
            return view_proj;
        }
        let share = self.near / (self.far - self.near);
        let depth = Vec4::W * (share * self.far) - along * share;
        Mat4::from_cols(view_proj.row(0), view_proj.row(1), depth, along).transpose()
    }
}

impl FrameUniform {
    pub fn new(view_proj: Mat4, l: &Lighting) -> Self {
        let direction = |light: &Light| {
            let d = light.direction.normalize_or(Vec3::NEG_Z);
            [d.x, d.y, d.z, 0.0]
        };
        let rgb = |c: [f32; 3]| [c[0], c[1], c[2], 1.0];
        let [a, b] = &l.lights;
        Self {
            view_proj: view_proj.to_cols_array(),
            light_direction: direction(a),
            light_colour: rgb(a.colour),
            second_direction: direction(b),
            second_colour: rgb(b.colour),
            scene_colour: rgb(l.scene_colour),
            fog_colour: rgb(l.fog_colour),
            fog: [l.fog_start, l.fog_end, 0.0, 0.0],
            eye: [l.eye.x, l.eye.y, l.eye.z, l.field],
            paint: [0.0, if l.infrared { 1.0 } else { 0.0 }, 0.0, 0.0],
            point_counts: [l.points.shared as f32, l.points.lights.len() as f32, 0.0, 0.0],
        }
    }

    /// The same frame, drawing nothing below `height`.
    pub fn clipped_below(mut self, height: f32) -> Self {
        self.fog[2] = height;
        self.fog[3] = 1.0;
        self
    }
}

/// A stored colour as the value an sRGB decode makes of it. Nothing the scene draws wants
/// this: it is what the effect sprites' shader is handed, which still samples its textures
/// decoded and encodes its result back (`sprite.wgsl`'s `display`).
pub fn linear(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) })
}

/// The lit colour's knee (`Terrain.dll:0x1004f25a`-`0x1004f3cd`): as it is up to 1, a sixth of
/// it and five sixths up to 7, and 2 past that.
pub fn knee(c: f32) -> f32 {
    crate::shade::knee(c)
}

/// The specular's knee (`0x1004f4c3`-`0x1004f648`): 0.8 of it up to 1, a tenth of it and 0.7
/// up to 3, and 1 past that.
pub fn specular_knee(s: f32) -> f32 {
    crate::shade::spill(s)
}

/// One vertex as the software shade colours it (`CShade::ShadeIndexedStrided`,
/// `Terrain.dll:0x1004df70`, docs/35, "The unit in the middle"): the lights' sum on the
/// material's diffuse, plus the material's self-light, **held up to the scene colour** channel
/// by channel (`Ngi32.dll:0x100248a0`: the two added, then the larger of that and the scene
/// colour), through the knee; what passes 1 is cut off the diffuse and goes on to the
/// specular, which the device adds after the texture stage. Stored values; returns the
/// vertex's diffuse and its specular. [`crate::shade::lit`] is the same arithmetic, with a
/// highlight besides, and what the world's pipelines follow.
pub fn shade(self_light: [f32; 3], lit: [f32; 3], scene: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let shaded = crate::shade::lit(lit, [0.0; 3], self_light, scene);
    (shaded.diffuse, shaded.specular)
}

/// The colour of a light's disc on the ground, whose own colour over its length is `light`: the
/// disc is an item of the shade's light template with no light of its own (flags `0x14`, its
/// list empty, `Terrain.dll:0x1002acd9`-`0x1002acf3`), so the lighter gives each of its vertices
/// the template's ambient, which is that colour, **held up to the scene colour** and not added to
/// it (`0x1004f225`, `maxps` at `Ngi32.dll:0x1001d98d`; docs/11, "What a light does to a
/// surface").
pub fn light_disc(lighting: &Lighting, light: [f32; 3]) -> crate::shade::Shaded {
    let s = crate::shade::lit([0.0; 3], [0.0; 3], lighting.material(light), lighting.scene());
    crate::shade::Shaded {
        diffuse: s.diffuse.map(crate::shade::byte),
        specular: s.specular.map(crate::shade::byte),
    }
}

/// What the directional lights lay on a vertex of diffuse `diffuse` whose unit normal is
/// `normal` (`Ngi32.dll:0x10018260`): each light's colour on the diffuse, times how far the
/// normal faces against the light's travel. The game does not normalise a light's direction
/// there, so a light's `colour` here carries its direction's length.
pub fn lit(normal: Vec3, diffuse: [f32; 3], lights: &[Light; 2]) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for light in lights {
        let facing = normal.dot(-light.direction.normalize_or(Vec3::NEG_Z)).max(0.0);
        for k in 0..3 {
            sum[k] += light.colour[k] * diffuse[k] * facing;
        }
    }
    sum
}

/// A material entry's colours as the shade's lighter takes them: the diffuse the lights
/// multiply, the ambient added to their sum, the specular their highlights multiply, and the
/// power those highlights are raised by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colours {
    pub diffuse: [f32; 3],
    pub ambient: [f32; 3],
    pub specular: [f32; 3],
    pub power: u8,
}

/// One vertex lit on the CPU as `model.wgsl` lights a mesh's: the sun's two lights on the
/// material's diffuse, the first leaving its highlight on the specular and the second, flagged
/// against one, not (`Terrain.dll:0x1007d03b`); each of `points` by its cosine and its falloff on
/// the share of its range left, and its highlight (`Ngi32.dll:0x100164f0`); the material's
/// ambient added and the scene colour a floor under the sum, through the knee, what passes 1
/// going over to the specular; and both colours as bytes (`g_FastProc` slot `0x54`). The infrared
/// greys the material and the scene colour first (`Terrain.dll:0x1004c6bd`–`0x1004c849` in the
/// lighter's slot 3).
///
/// This is what a type-10 lump's corner takes at its first draw, through the shade's slot 32
/// and the shader component's slot 3 (`Terrain.dll:0x100290a0`, `0x1004c480`), which walks the
/// list by type as slot 8 does (docs/11, "Type 10 is a lump of geometry").
pub fn lit_vertex(
    lighting: &Lighting,
    points: &[PointLight],
    at: Vec3,
    normal: Vec3,
    m: &Colours,
) -> crate::shade::Shaded {
    use crate::shade::{byte, cosine, highlight, point};
    let n = normal.normalize_or_zero();
    let to_eye = (lighting.eye - at).normalize_or_zero();
    let [first, second] = &lighting.lights;
    let travel = |l: &Light| l.direction.normalize_or(Vec3::NEG_Z);
    let (a, b) = (cosine(n, travel(first)), cosine(n, travel(second)));
    let shine = highlight(n, travel(first), to_eye, m.power);
    let mut lights = [0.0; 3];
    let mut highlights = [0.0; 3];
    for c in 0..3 {
        lights[c] = first.colour[c] * a + second.colour[c] * b;
        highlights[c] = first.colour[c] * shine;
    }
    for p in points {
        let (d, h) = point(n, p.position - at, p.range, p.attenuation, to_eye, m.power);
        for c in 0..3 {
            lights[c] += p.colour[c] * d;
            highlights[c] += p.colour[c] * h;
        }
    }
    let (diffuse, ambient, specular) =
        (lighting.material(m.diffuse), lighting.material(m.ambient), lighting.material(m.specular));
    let shaded = crate::shade::lit(
        std::array::from_fn(|c| diffuse[c] * lights[c]),
        std::array::from_fn(|c| specular[c] * highlights[c]),
        ambient,
        lighting.scene(),
    );
    crate::shade::Shaded { diffuse: shaded.diffuse.map(byte), specular: shaded.specular.map(byte) }
}

/// The grey a mode-5 batch fogs toward, `0x7f7f7f` (`Terrain.dll:0x1009a9d0`).
pub const FOG_GREY: f32 = 127.0 / 255.0;

/// The fog colour a blend mode draws toward (`Terrain.dll:0x1002ffea`): additive to black,
/// mode 3 to white, mode 5 to grey `0x7f7f7f`; `w` 1 where it overrides the scene's.
pub fn fog_toward(mode: u8) -> [f32; 4] {
    match mode {
        2 => [0.0, 0.0, 0.0, 1.0],
        3 => [1.0, 1.0, 1.0, 1.0],
        5 => [FOG_GREY, FOG_GREY, FOG_GREY, 1.0],
        _ => [0.0; 4],
    }
}

/// [`fog_toward`] through [`linear`], for the effect sprites' shader, which encodes it back.
pub fn fog_override(mode: u8) -> [f32; 4] {
    let [r, g, b, w] = fog_toward(mode);
    let [r, g, b] = linear([r, g, b]);
    [r, g, b, w]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_carries_both_lights_in_the_layout_the_shaders_read() {
        let mut l = Lighting::default();
        l.lights[1] = Light { direction: Vec3::new(0.0, 0.0, -2.0), colour: [0.3, 0.3, 0.4] };
        let u = FrameUniform::new(Mat4::IDENTITY, &l);
        // A mat4 and ten vec4s, no padding: what `Frame` in model.wgsl and terrain.wgsl is.
        assert_eq!(std::mem::size_of::<FrameUniform>(), 64 + 10 * 16);
        assert_eq!(u.point_counts, [0.0; 4], "no point light until a scene hands one over");
        assert_eq!(u.paint, [0.0; 4], "the scene does not paint");
        assert_eq!(u.second_direction, [0.0, 0.0, -1.0, 0.0], "normalised");
        assert_eq!(u.second_colour, [0.3, 0.3, 0.4, 1.0]);
        assert_eq!(u.light_colour, [0.85, 0.85, 0.8, 1.0], "display space, as given");
    }

    /// The world is drawn from 0.5 to 700 along the view and a cockpit from 0.05 to 10, whatever the
    /// camera's own planes are, and each point stays where it was on the picture (docs/10, "A pass
    /// carries its own near plane, far plane and depth range").
    #[test]
    fn a_pass_puts_its_planes_over_the_cameras_and_moves_nothing() {
        let eye = Vec3::new(700.0, 200.0, 30.0);
        let view = Mat4::look_to_rh(eye, Vec3::new(0.6, 0.8, 0.0), Vec3::Z);
        let camera = Mat4::perspective_infinite_reverse_rh(1.0, 4.0 / 3.0, 0.1) * view;
        let at = |m: Mat4, along: f32| {
            let p = eye + Vec3::new(0.6, 0.8, 0.0) * along + Vec3::new(-0.8, 0.6, 0.5) * along * 0.1;
            m.project_point3(p)
        };
        for (planes, drawn, cut) in [
            (PassPlanes::WORLD, [0.51, 40.0, 699.0], [0.49, 701.0]),
            (PassPlanes::OWN_VIEW, [0.051, 0.4, 9.9], [0.049, 10.1]),
        ] {
            let pass = planes.over(camera);
            for along in drawn {
                assert!((0.0..=1.0).contains(&at(pass, along).z), "{planes:?} draws at {along}");
                assert!((at(pass, along) - at(camera, along)).truncate().length() < 1e-5, "{along}");
            }
            assert!(cut.iter().all(|&along| !(0.0..=1.0).contains(&at(pass, along).z)), "{planes:?}");
            assert!(at(pass, drawn[0]).z > at(pass, drawn[1]).z, "the nearer is the greater");
        }
        let above = Mat4::orthographic_rh(-1.0, 1.0, -1.0, 1.0, 0.0, 5000.0);
        assert_eq!(PassPlanes::WORLD.over(above), above, "the map from above has no distance in it");
    }

    /// Both shaders have the room the buffer has, and it is one every device binds.
    #[test]
    fn the_shaders_have_room_for_every_light_the_buffer_holds() {
        let room = format!("array<PointLight, {MAX_POINT_LIGHTS}>");
        for shader in [include_str!("model.wgsl"), include_str!("terrain.wgsl")] {
            assert!(shader.contains(&room), "{room}");
        }
        assert!(MAX_POINT_LIGHTS * std::mem::size_of::<PointUniform>() <= 64 << 10);
    }

    #[test]
    fn with_no_sky_the_scene_colour_is_the_shaders_own_grey() {
        // `Terrain.dll:0x1004bbcd` stores 0x3e4ccccd three times into the block's colour.
        assert_eq!(f32::from_bits(0x3e4c_cccd), 0.2);
        assert_eq!(Lighting::default().scene_colour, [0.2; 3]);
    }

    #[test]
    fn a_lifted_light_keeps_its_colour_past_1() {
        let l = Lighting {
            lights: [Light { direction: Vec3::NEG_Z, colour: [2.5, 1.0, 0.0] }, Light::OFF],
            ..Lighting::default()
        };
        assert_eq!(FrameUniform::new(Mat4::IDENTITY, &l).light_colour, [2.5, 1.0, 0.0, 1.0]);
    }

    /// The frame carries the lights whose reach comes nearest the eye, those that light
    /// everything ahead of the owners' own, each with its range, owner and attenuation where
    /// the shaders read them.
    #[test]
    fn the_frame_carries_the_nearest_point_lights_the_shared_ones_first() {
        let light = |x: f32, owner: u32| PointLight {
            position: Vec3::new(x, 0.0, 0.0),
            range: 7.0,
            colour: [0.0, 0.0, 0.9],
            attenuation: [1.0, 1.0, 0.0],
            owner,
        };
        let dark = PointLight { range: 0.0, ..light(1.0, 0) };
        let all = [light(50.0, 3), light(30.0, 0), dark, light(10.0, 5), light(900.0, 0)];
        let points = Points::nearest(&all, Vec3::ZERO, f32::MAX);
        let order: Vec<(f32, u32)> = points.as_slice().iter().map(|l| (l.position.x, l.owner)).collect();
        assert_eq!(order, [(30.0, 0), (900.0, 0), (10.0, 5), (50.0, 3)], "a light of no range is left out");
        let third = points.uniforms()[2];
        let u = FrameUniform::new(Mat4::IDENTITY, &Lighting { points, ..Lighting::default() });
        assert_eq!(u.point_counts, [2.0, 4.0, 0.0, 0.0]);
        assert_eq!(third.position, [10.0, 0.0, 0.0, 7.0]);
        assert_eq!(third.colour, [0.0, 0.0, 0.9, 5.0]);
        assert_eq!(third.attenuation, [1.0, 1.0, 0.0, 0.0]);

        // The most any mission has: every one is carried.
        let mission: Vec<PointLight> = (0..215).map(|i| light(i as f32 * 20.0, 0)).collect();
        assert_eq!(Points::nearest(&mission, Vec3::ZERO, f32::MAX).as_slice().len(), 215);

        let most = MAX_POINT_LIGHTS;
        let many: Vec<PointLight> = (0..most + 50).map(|i| light(i as f32 * 20.0, 0)).collect();
        let kept = Points::nearest(&many, Vec3::ZERO, f32::MAX);
        assert_eq!(kept.as_slice().len(), most);
        assert!(kept.as_slice().iter().all(|l| l.position.x < most as f32 * 20.0), "the nearest are kept");
        // A lamp's own light never crowds out one that lights everything.
        let mut crowded: Vec<PointLight> = (0..most + 50).map(|i| light(i as f32, 7)).collect();
        crowded.push(light(5000.0, 0));
        let kept = Points::nearest(&crowded, Vec3::ZERO, f32::MAX);
        assert_eq!((kept.shared, kept.as_slice()[0].position.x), (1, 5000.0));
        // One that reaches back out of the whole fog is kept.
        let fogged = [light(306.0, 0), light(308.0, 0)];
        let kept = Points::nearest(&fogged, Vec3::ZERO, 300.0);
        assert_eq!(kept.as_slice().iter().map(|l| l.position.x).collect::<Vec<_>>(), [306.0]);
    }

    #[test]
    fn the_knees_bend_at_1_and_flatten_at_7_and_3() {
        // 0x3e2aaaab and 0x3f555555 at `Terrain.dll:0x100a2354` and `0x100a2360`; 7 at
        // `0x1009b35c`; 0.8, 0.1 and 0.7 at `0x100a2374`, `0x100a2378` and `0x100a2384`; 3 at
        // `0x1009b354`.
        assert_eq!(f32::from_bits(0x3e2a_aaab), 1.0 / 6.0);
        assert_eq!(f32::from_bits(0x3f55_5555), 5.0 / 6.0);
        assert_eq!((knee(0.4), knee(1.0)), (0.4, 1.0));
        assert!((knee(4.0) - 1.5).abs() < 1e-6 && (knee(7.0) - 2.0).abs() < 1e-6);
        assert_eq!(knee(30.0), 2.0);
        assert!((specular_knee(0.5) - 0.4).abs() < 1e-6 && (specular_knee(1.0) - 0.8).abs() < 1e-6);
        assert!((specular_knee(2.0) - 0.9).abs() < 1e-6);
        assert_eq!(specular_knee(5.0), 1.0);
    }

    /// A lump's corner as the lighter leaves it (docs/11, "Type 10 is a lump of geometry"): the
    /// sun's light on the diffuse by the corner's own normal, the ambient added, the scene colour
    /// a floor under it, and a light in reach by its cosine and the share of its range left.
    #[test]
    fn a_lumps_corner_takes_the_sun_by_its_normal_over_its_ambient_and_a_light_in_reach() {
        use crate::shade::byte;
        let l = Lighting {
            lights: [Light { direction: Vec3::NEG_Z, colour: [0.5; 3] }, Light::OFF],
            scene_colour: [0.1; 3],
            eye: Vec3::new(0.0, -10.0, 0.0),
            ..Default::default()
        };
        // `NE_Gibs_Stn`: a grey diffuse and ambient of 128, no specular.
        let stone = Colours { diffuse: [0.5; 3], ambient: [0.5; 3], specular: [0.0; 3], power: 0 };
        let at = |normal: Vec3, points: &[PointLight]| lit_vertex(&l, points, Vec3::ZERO, normal, &stone);
        assert_eq!(at(Vec3::Z, &[]).diffuse, [byte(0.75); 3], "0.5 + 0.5 × 0.5 facing the sun");
        assert_eq!(at(Vec3::NEG_Z, &[]).diffuse, [byte(0.5); 3], "its ambient alone turned away");
        assert_eq!(at(Vec3::X, &[]).specular, [0.0; 3]);
        // A flash of (2, 2, 2), (0, 1, 0), 10 m of range, 5 m off along x: half its range left.
        let flash = PointLight {
            position: Vec3::new(5.0, 0.0, 0.0),
            range: 10.0,
            colour: [2.0; 3],
            attenuation: [0.0, 1.0, 0.0],
            owner: 0,
        };
        assert_eq!(at(Vec3::X, &[flash]).diffuse, [byte(1.0); 3], "0.5 + 0.5 × 2 × 0.5");
        assert_eq!(at(Vec3::NEG_X, &[flash]).diffuse, [byte(0.5); 3], "turned away from it");
        // Past 1 the knee holds the diffuse and spills the rest into the specular.
        let bright = PointLight { colour: [6.0; 3], ..flash };
        let over = at(Vec3::X, &[bright]);
        assert_eq!(over.diffuse, [1.0; 3]);
        assert!(over.specular[0] > 0.0, "{:?}", over.specular);
        // `NE_Gibs_Aln`: a black diffuse under a red self-light is the same on every side.
        let gib = Colours { diffuse: [0.0; 3], ambient: [1.0, 0.0, 0.0], specular: [0.0; 3], power: 0 };
        let red = |n: Vec3| lit_vertex(&l, &[flash], Vec3::ZERO, n, &gib).diffuse;
        assert_eq!(red(Vec3::Z), red(Vec3::NEG_X));
        assert_eq!(red(Vec3::Z), [1.0, byte(0.1), byte(0.1)], "the scene colour a floor under it");
    }

    /// Mission 01's dummies blow up with a light of (2, 1, 0) under a scene colour of 40/255. Its
    /// disc is (0.89, 0.45, 0.16): the light's own red and green, the scene's blue. Three
    /// explosions in training mission 1 lay 0.86 to 0.88 of the red, 0.75 to 0.79 of the green and
    /// about all of the blue that the two added together would (docs/11, "What a light does to a
    /// surface").
    #[test]
    fn a_lights_disc_has_the_scene_colour_under_it_and_not_in_it() {
        use crate::shade::byte;
        let scene = 40.0 / 255.0;
        let day = Lighting { scene_colour: [scene; 3], ..Default::default() };
        let light = [2.0 / 5.0f32.sqrt(), 1.0 / 5.0f32.sqrt(), 0.0];
        let disc = light_disc(&day, light);
        assert_eq!(disc.diffuse, [byte(light[0]), byte(light[1]), scene]);
        assert_eq!(disc.specular, [0.0; 3]);
        let added = light.map(|c| (c + scene).min(1.0));
        let share: [f32; 3] = std::array::from_fn(|c| disc.diffuse[c] / added[c]);
        assert!((share[0] - 0.89).abs() < 0.01 && (share[1] - 0.74).abs() < 0.01, "{share:?}");
        assert!((share[2] - 1.0).abs() < 0.01, "{share:?}");
        // The camera's infrared greys the light and the floor apart, as it does any lit item's.
        let seen = light_disc(&Lighting { infrared: true, ..day }, light).diffuse;
        assert_eq!((seen[0], seen[2]), (0.0, 0.0));
        assert_eq!(seen[1], byte(crate::shade::infrared(light)[1].min(1.0)));
    }

    #[test]
    fn a_building_being_placed_is_its_colour_over_the_scene_colour_and_no_more() {
        // Part 6.5, 8:13.0 and 8:15.5: the ghost is one flat (253, 23, 42) and then one flat
        // (129, 253, 42), under C03 M02's scene colour (129, 23, 42). A colour's 1 is not
        // lifted by the scene's share of that channel, so nothing passes 1 and nothing reaches
        // the specular: the other two channels are the scene's to the unit.
        let scene = [129.0 / 255.0, 23.0 / 255.0, 42.0 / 255.0];
        let (red, gloss) = shade([1.0, 0.0, 0.0], [0.0; 3], scene);
        assert_eq!((red, gloss), ([1.0, scene[1], scene[2]], [0.0; 3]));
        let (green, gloss) = shade([0.0, 1.0, 0.0], [0.0; 3], scene);
        assert_eq!((green, gloss), ([scene[0], 1.0, scene[2]], [0.0; 3]));
    }

    #[test]
    fn a_whole_node_out_of_the_light_keeps_its_own_green_over_the_scenes_red_and_blue() {
        // Part 6, 1:52.5, the hero's own panel: a patch of its back the light does not reach
        // is (151, 127, 57) under a scene colour of (156, 40, 59) -- the node's 0.5 of green
        // alone, where the scene's 40 added would make 167.
        let scene = [156.0 / 255.0, 40.0 / 255.0, 59.0 / 255.0];
        let (colour, gloss) = shade([0.0, 0.5, 0.0], [0.0; 3], scene);
        assert_eq!(colour, [scene[0], 0.5, scene[2]]);
        assert_eq!(gloss, [0.0; 3]);
    }

    #[test]
    fn light_past_1_goes_to_the_specular() {
        // 0.5 of green and a light of 0.8 on a white diffuse: 1.3 through the knee is 1.05,
        // the diffuse holds at 1 and 0.8 of the 0.05 over is added to every channel's... own
        // specular: green's alone here, red and blue being under 1.
        let (colour, gloss) = shade([0.0, 0.5, 0.0], [0.8; 3], [0.2; 3]);
        assert_eq!(colour, [0.8, 1.0, 0.8]);
        assert!(gloss[0] == 0.0 && gloss[2] == 0.0 && (gloss[1] - 0.04).abs() < 1e-6, "{gloss:?}");
    }

    #[test]
    fn a_lights_colour_falls_on_the_diffuse_by_how_far_the_normal_faces_it() {
        let lights = [
            Light { direction: Vec3::new(0.0, 0.0, -2.0), colour: [0.5; 3] },
            Light { direction: Vec3::new(0.0, 0.0, 1.0), colour: [0.1; 3] },
        ];
        // Facing up, the first reaches it whole and the second, travelling up, not at all.
        assert_eq!(lit(Vec3::Z, [1.0, 0.5, 0.0], &lights), [0.5, 0.25, 0.0]);
        // Facing down it is the other way round.
        assert_eq!(lit(Vec3::NEG_Z, [1.0; 3], &lights), [0.1; 3]);
        // Side on, neither.
        assert_eq!(lit(Vec3::X, [1.0; 3], &lights), [0.0; 3]);
    }

    #[test]
    fn linear_is_the_srgb_decode() {
        let [black, mid, white] = linear([0.0, 0.5, 1.0]);
        assert_eq!(black, 0.0);
        assert!((mid - 0.214).abs() < 1e-3 && (white - 1.0).abs() < 1e-6);
    }
}
