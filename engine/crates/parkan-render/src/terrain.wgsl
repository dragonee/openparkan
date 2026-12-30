// The ground: a face's material and its microtexture, and its second material over the first,
// lit and fogged a vertex at a time as the game's shade does it (shade.wgsl is prepended).

// A point light as the shade's lighter takes it (Terrain.dll:0x1004eacc-0x1004ecc9): where it
// stands and its range; its colour, as the files give it, and the owner it lights alone; its
// constant, linear and quadratic attenuation.
struct PointLight {
    position: vec4<f32>,
    colour: vec4<f32>,
    attenuation: vec4<f32>,
};

struct Frame {
    view_proj: mat4x4<f32>,
    // The sun object's two directional lights: the direction each travels, and its
    // colour as the files give it (docs/10-sky/).
    light_direction: vec4<f32>,
    light_colour: vec4<f32>,
    second_direction: vec4<f32>,
    second_colour: vec4<f32>,
    // The floor under every lit colour (sky slot 20).
    scene_colour: vec4<f32>,
    // As the files give it.
    fog_colour: vec4<f32>,
    // x start, y end of the fog, from the eye (docs/10-sky/, "Fog"); z the height
    // nothing below draws at where w is 1, a reflection's clip plane.
    fog: vec4<f32>,
    eye: vec4<f32>,
    paint: vec4<f32>,
    // x: how many of the point lights light every surface in their range, which come first;
    // y: how many there are.
    point_counts: vec4<f32>,
};

// Every point light of the scene, one list for all of a frame's views.
struct PointLights {
    points: array<PointLight, 1024>,
};

// What the frame's point lights give a landscape vertex: the landscape's draw item carries the
// cell's light list as a mesh's does (Terrain.dll:0x1004482a), less the owner-only lights
// (0x10047c96), and the shade's lighter lights its vertices with it -- the colour times the
// cosine at the vertex times a0 + a1 x + a2 x^2, x the share of the range left, nothing past
// the range (Ngi32.dll:0x100164f0).
fn point_lights(world: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    if dot(normal, normal) <= 0.0 {
        return sum;
    }
    let n = normalize(normal);
    let everyones = i32(frame.point_counts.x);
    for (var i = 0; i < everyones; i++) {
        let light = lights.points[i];
        let to = light.position.xyz - world;
        let d = length(to);
        if d > light.position.w || d <= 0.0 {
            continue;
        }
        let facing = dot(n, to / d);
        if facing <= 0.0 {
            continue;
        }
        // The share of the range left, and the three terms on it.
        let x = (light.position.w - d) / light.position.w;
        let fall = light.attenuation.x + (light.attenuation.y + light.attenuation.z * x) * x;
        sum += light.colour.rgb * (facing * fall);
    }
    return sum;
}

struct Layers {
    // The first material's diffuse; w 1 where its microtexture is drawn.
    diffuse1: vec4<f32>,
    // Its ambient, the self-light.
    ambient1: vec4<f32>,
    // The second material's diffuse; w 1 where the faces wear one.
    diffuse2: vec4<f32>,
    // Its ambient; w 1 where its microtexture is drawn.
    ambient2: vec4<f32>,
    // x the second material's ambient alpha, which scales the vertices' own.
    alpha: vec4<f32>,
    // The buildings' cut mask: its origin x and y, texels a unit, and w 1 when there is one;
    // then its width and height.
    cut: vec4<f32>,
    cut_size: vec4<f32>,
    // A liquid's microtexture's own material: its diffuse, w 1 where its pass is drawn; its
    // ambient.
    liquid_micro: vec4<f32>,
    liquid_micro_ambient: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<uniform> lights: PointLights;
@group(1) @binding(0) var<uniform> layers: Layers;
@group(1) @binding(1) var layer1: texture_2d<f32>;
@group(1) @binding(2) var layer2: texture_2d<f32>;
@group(1) @binding(3) var ground: sampler;
@group(1) @binding(4) var cuts: texture_2d<f32>;
@group(1) @binding(5) var micro1: texture_2d<f32>;
@group(1) @binding(6) var micro2: texture_2d<f32>;

// Whether a building has cut the landscape away here (docs/03, "Placing a building cuts the
// landscape").
fn cut_away(world: vec3<f32>) -> bool {
    if layers.cut.w < 0.5 {
        return false;
    }
    // The mask tells the distance to a contour at its texels' centres; between four of them it is
    // blended, which keeps the contour's sides straight.
    let t = (world.xy - layers.cut.xy) * layers.cut.z - 0.5;
    let last = vec2<i32>(layers.cut_size.xy) - 1;
    let i = vec2<i32>(floor(t));
    if any(i < vec2<i32>(0)) || any(i >= last) {
        return false;
    }
    let f = fract(t);
    let near = mix(textureLoad(cuts, i, 0).r, textureLoad(cuts, i + vec2<i32>(1, 0), 0).r, f.x);
    let far = mix(textureLoad(cuts, i + vec2<i32>(0, 1), 0).r, textureLoad(cuts, i + 1, 0).r, f.x);
    return mix(near, far, f.y) > 0.5;
}

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv1: vec2<f32>,
    @location(3) uv2: vec2<f32>,
    @location(4) blend: f32,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) uv1: vec2<f32>,
    @location(2) uv2: vec2<f32>,
    @location(3) blend: f32,
    // Each material's two vertex colours, and what the fog keeps.
    @location(4) lit1: vec3<f32>,
    @location(5) spill1: vec3<f32>,
    @location(6) lit2: vec3<f32>,
    @location(7) spill2: vec3<f32>,
    @location(8) keep: f32,
    // A liquid's microtexture's two, lit by the twin material's own colours.
    @location(9) lit_micro: vec3<f32>,
    @location(10) spill_micro: vec3<f32>,
};

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip = frame.view_proj * vec4<f32>(v.position, 1.0);
    out.world = v.position;
    out.uv1 = v.uv1;
    out.uv2 = v.uv2;
    out.blend = v.blend;
    // The landscape's item is lit (flags 0x414, `Terrain.dll:0x10044627`) with the stream's
    // normals as they are, which are unit. No ground material carries a
    // specular colour, so no highlight is taken.
    // The effects' point lights are in the item's list beside the sun's two, summed with them.
    let light = frame.light_colour.rgb * shade_cosine(v.normal, frame.light_direction.xyz)
        + frame.second_colour.rgb * shade_cosine(v.normal, frame.second_direction.xyz)
        + point_lights(v.position, v.normal);
    // The camera's infrared greys each material and the scene colour into green before the
    // lights are summed (`0x1004e0ad`-`0x1004e236`, docs/10).
    let ir = frame.paint.y;
    let scene = shade_infrared(frame.scene_colour.rgb, ir);
    let first = shade_lit(
        light * shade_infrared(layers.diffuse1.rgb, ir),
        vec3<f32>(0.0),
        shade_infrared(layers.ambient1.rgb, ir),
        scene,
    );
    let second = shade_lit(
        light * shade_infrared(layers.diffuse2.rgb, ir),
        vec3<f32>(0.0),
        shade_infrared(layers.ambient2.rgb, ir),
        scene,
    );
    // The shade hands the device each vertex's two colours as bytes (`g_FastProc` slot 0x54,
    // `Terrain.dll:0x1004f69f`), the fog's share in the second's alpha.
    out.lit1 = shade_bytes(first.diffuse);
    out.spill1 = shade_bytes(first.specular);
    out.lit2 = shade_bytes(second.diffuse);
    out.spill2 = shade_bytes(second.specular);
    // A liquid's microtexture is an item of its own whose material is the twin's whole
    // (`Terrain.dll:0x1002b988`), so the shade lights it with the twin's colours.
    let twin = shade_lit(
        light * shade_infrared(layers.liquid_micro.rgb, ir),
        vec3<f32>(0.0),
        shade_infrared(layers.liquid_micro_ambient.rgb, ir),
        scene,
    );
    out.lit_micro = shade_bytes(twin.diffuse);
    out.spill_micro = shade_bytes(twin.specular);
    out.keep = shade_byte(shade_fog(distance(v.position, frame.eye.xyz), frame.fog.x, frame.fog.y));
    return out;
}

// One material's surface: its texture by the vertex's diffuse colour, by its microtexture
// doubled where it has one -- render phase 9, `MODULATE2X` over the second texture stage
// (`Terrain.dll:0x1002b4c2`-`0x1002b505`) -- and the specular colour added. The device holds
// each step to 1.
fn surface(base: vec3<f32>, micro: vec3<f32>, detailed: bool, lit: vec3<f32>, spill: vec3<f32>) -> vec3<f32> {
    var colour = base * lit;
    if detailed {
        colour = min(colour * micro * 2.0, vec3<f32>(1.0));
    }
    return min(colour + spill, vec3<f32>(1.0));
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    if (frame.fog.w > 0.5 && v.world.z < frame.fog.z) || cut_away(v.world) {
        discard;
    }
    // Both materials take stream 5's coordinates and both microtextures stream 18's: the
    // second material's item is a copy of the first's (`0x1002c02d`-`0x1002c044`).
    let base1 = textureSample(layer1, ground, v.uv1).rgb;
    let detail1 = textureSample(micro1, ground, v.uv2).rgb;
    let base2 = textureSample(layer2, ground, v.uv1).rgb;
    let detail2 = textureSample(micro2, ground, v.uv2).rgb;
    var colour = surface(base1, detail1, layers.diffuse1.w > 0.5, v.lit1, v.spill1);
    if layers.diffuse2.w > 0.5 {
        // The second material goes over the first, `SRCALPHA`/`INVSRCALPHA` on the vertex
        // alpha of stream 14 (`0x1002c0d7`-`0x1002c0f2`). Both are fogged alike, so mixing
        // them before the fog is the same as blending one fogged surface over the other.
        let over = surface(base2, detail2, layers.ambient2.w > 0.5, v.lit2, v.spill2);
        colour = mix(colour, over, clamp(v.blend * layers.alpha.x, 0.0, 1.0));
    }
    return vec4<f32>(mix(frame.fog_colour.rgb, colour, v.keep), 1.0);
}

// A liquid's face as the mirror's camera draws it (`Terrain.dll:0x10044781`-`0x100447e6`): its
// material as an ordinary surface with no microtexture (`0x1004480e`), its alpha overwritten
// with a tenth -- times stream 14, alpha mode 2 -- and blended `SRCALPHA`/`INVSRCALPHA` over what
// the mirror holds behind it.
@fragment
fn fs_mirrored_liquid(v: VertexOut) -> @location(0) vec4<f32> {
    if (frame.fog.w > 0.5 && v.world.z < frame.fog.z) || cut_away(v.world) {
        discard;
    }
    let base = textureSample(layer1, ground, v.uv1).rgb;
    let colour = min(base * v.lit1 + v.spill1, vec3<f32>(1.0));
    return vec4<f32>(mix(frame.fog_colour.rgb, colour, v.keep), MIRRORED_LIQUID_ALPHA * clamp(v.blend, 0.0, 1.0));
}

// A liquid's microtexture, the item `0x1002b470` builds over a liquid's batch: every triangle,
// at no distance limit (`0x1002b5f3`), on stream 18's coordinates, the twin's texture by its
// own lit colour with its specular added, fogged toward the 127 grey the item render sets
// for blend mode 5 (`0x10030012`). The blend, `DESTCOLOR`/`SRCCOLOR`, doubles it into the
// liquid drawn before it.
@fragment
fn fs_liquid_micro(v: VertexOut) -> @location(0) vec4<f32> {
    if (frame.fog.w > 0.5 && v.world.z < frame.fog.z) || cut_away(v.world) {
        discard;
    }
    let micro = textureSample(micro1, ground, v.uv2).rgb;
    let colour = min(micro * v.lit_micro + v.spill_micro, vec3<f32>(1.0));
    return vec4<f32>(mix(vec3<f32>(LIQUID_MICRO_FOG), colour, v.keep), 1.0);
}

// The water under `REFLECTION_SHIFTED` (`Terrain.dll:0x1002ca80`, render phase 10): the
// reflection texture over the water box, its lookup displaced by the environment bump map,
// times the face's lit colour.
struct Water {
    // The water box's corners, x0 y0 x1 y1.
    box_: vec4<f32>,
    // x the bump's drift, (clock ms mod EMBMBumpMove) / EMBMBumpMove; y EMBMBumpTile; z the
    // bump matrix's scale, EMBMCoeff00 and 11; w EMBMMaxVal.
    bump: vec4<f32>,
};

@group(2) @binding(0) var<uniform> water: Water;
@group(2) @binding(1) var reflection: texture_2d<f32>;
@group(2) @binding(2) var reflection_sampler: sampler;

// The 32 × 32 bump map `CShade` makes (`0x100491e0`), texel (i, j): du and dv are
// round(EMBMMaxVal × cos and sin of 4π(i/32 + j/32 − 1)), signed bytes, sampled nearest and
// tiled. It is `V8U8`, du the low byte (`Ngi32.dll:0x10007ef1`, `Terrain.dll:0x10049341`), and
// stage 0's bump matrix is `EMBMCoeff00` and `EMBMCoeff11` on its diagonal, 0 off it
// (`Terrain.dll:0x1002cd1e`-`0x1002cd66`, set at `Ngi32.dll:0x100087b1`-`0x10008887`): du moves
// u alone and dv v alone, by `water.bump.z` of what the byte stands for.
//
// STAND-IN: docs/03-terrain/README.md#what-isnt-known -- what a signed byte stands for on the device
// is not in the binary: here 1 at 127.
fn bump_at(uv: vec2<f32>) -> vec2<f32> {
    let cell = floor(fract(uv) * 32.0);
    let theta = 4.0 * 3.14159 * (cell.x / 32.0 + cell.y / 32.0 - 1.0);
    return vec2<f32>(round(water.bump.w * cos(theta)), round(water.bump.w * sin(theta))) / 127.0;
}

@fragment
fn fs_water(v: VertexOut) -> @location(0) vec4<f32> {
    if cut_away(v.world) {
        discard;
    }
    let size = water.box_.zw - water.box_.xy;
    let over = vec2<f32>(1.0 - (v.world.y - water.box_.y) / size.y, 1.0 - (v.world.x - water.box_.x) / size.x);
    let bumped = over + water.bump.z * bump_at(water.bump.y * over + vec2<f32>(water.bump.x));
    // The reflection holds the frame's own stored values, and the water's vertices carry the
    // material's shade like any ground's.
    let seen = textureSample(reflection, reflection_sampler, bumped).rgb;
    let colour = min(seen * v.lit1 + v.spill1, vec3<f32>(1.0));
    return vec4<f32>(mix(frame.fog_colour.rgb, colour, v.keep), 1.0);
}
