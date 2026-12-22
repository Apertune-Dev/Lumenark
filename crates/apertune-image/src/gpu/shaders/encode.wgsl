// Converts the linear result to 8-bit sRGB for reading back.

@group(0) @binding(0) var linear_texture: texture_2d<f32>;
@group(0) @binding(1) var output: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let color = textureLoad(linear_texture, id.xy, 0);
    textureStore(output, id.xy, vec4f(encode(clip(color.rgb)), color.a));
}
