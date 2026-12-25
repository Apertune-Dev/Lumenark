// Multiplies a finished photo with its gain map. Must match glow.rs.

struct Params {
    weight: f32,
    is_gray: u32,
    padding: vec2u,
}

@group(0) @binding(0) var photo: texture_2d<f32>;
@group(0) @binding(1) var map: texture_2d<f32>;
@group(0) @binding(2) var output: texture_storage_2d<rgba16float, write>;
@group(0) @binding(3) var<uniform> params: Params;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let color = textureLoad(photo, id.xy, 0);
    var factors = max(textureLoad(map, id.xy, 0).rgb, vec3f(0.0));
    if params.is_gray != 0u {
        factors = vec3f(luminance(factors));
    }
    let light = color.rgb * pow(factors, vec3f(params.weight));
    textureStore(output, id.xy, vec4f(min(light, vec3f(65504.0)), color.a));
}
