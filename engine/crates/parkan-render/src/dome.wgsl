// The sky's cap: the nebula on it, the gradient over that, and the clouds on a copy of it
// lowered below the camera. One pipeline draws all three; the uniform says which. Every
// colour is the stored value, as the frame holds it.

struct Layer {
    view_proj: mat4x4<f32>,
    // The clouds: the fog colour their own fog draws toward. The nebula: its vertices'
    // constant colour. Unused by the gradient.
    tint: vec4<f32>,
    uv_scale: f32,
    // 0 the gradient, 1 a texture as it is, 3 the clouds.
    mode: u32,
    // What the sky's update adds to the layer's coordinates this takt: the nebula slides along
    // both, the clouds along their first (`Terrain.dll:0x1007b96a`-`0x1007bbab`).
    uv_offset: vec2<f32>,
    // The stars the nebula's draw lays over it (render phase 4, `Terrain.dll:0x100795e4`):
    // their scale, their offset on both coordinates, and 1 where they are drawn.
    stars: vec4<f32>,
    // The height, in the cap's own frame, that nothing below draws at, where y is 1: the clip
    // plane of a mirror drawn into the frame.
    floor: vec4<f32>,
};

@group(0) @binding(0) var<uniform> layer: Layer;
@group(1) @binding(0) var skin: texture_2d<f32>;
@group(1) @binding(1) var skin_sampler: sampler;
@group(2) @binding(0) var star_skin: texture_2d<f32>;
@group(2) @binding(1) var star_sampler: sampler;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    // The vertex's diffuse colour: the gradient's own, or the clouds' lit colour.
    @location(2) colour: vec4<f32>,
    // The clouds' specular colour, and in w what their fog keeps.
    @location(3) spill: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
    @location(2) spill: vec4<f32>,
    @location(3) star_uv: vec2<f32>,
    @location(4) height: f32,
};

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip = layer.view_proj * vec4<f32>(v.position, 1.0);
    out.uv = v.uv * layer.uv_scale + layer.uv_offset;
    out.star_uv = v.uv * layer.stars.x + vec2<f32>(layer.stars.y, layer.stars.y);
    out.colour = v.colour;
    out.spill = v.spill;
    out.height = v.position.z;
    return out;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    if layer.floor.y > 0.5 && v.height < layer.floor.x {
        discard;
    }
    if layer.mode == 0u {
        return v.colour;
    }
    let texel = textureSample(skin, skin_sampler, v.uv);
    let star = textureSample(star_skin, star_sampler, v.star_uv);
    if layer.mode == 3u {
        // The clouds are a lit item (flags 0x14, `Terrain.dll:0x1007aaf1`): the texture by the
        // vertex's diffuse colour, its specular added, and the layer's own fog taken from the
        // specular's alpha, toward the frame's fog colour. The alpha is the texture's by the
        // material's ambient alpha, which the vertex colour carries.
        let lit = min(texel.rgb * v.colour.rgb + v.spill.rgb, vec3<f32>(1.0));
        return vec4<f32>(mix(layer.tint.rgb, lit, v.spill.w), texel.a * v.colour.a);
    }
    // The nebula's vertices carry one constant colour and a specular of 0xff000000
    // (`0x100792bc`): its texture by that colour, and no fog. The colour is white
    // (`0x100792f5`), and 0xff00ff00 while the camera's infrared is on (`0x100797a8`).
    // Phase 4's second stage blends the star over the nebula by the star's own alpha
    // (`D3DTOP_BLENDTEXTUREALPHA`), and its third multiplies by the vertex colour.
    let starred = mix(texel.rgb, star.rgb, star.a * layer.stars.z);
    return vec4<f32>(starred, texel.a) * layer.tint;
}
