// Prepares the linear result for display by egui, which expects colors that were
// multiplied by alpha while sRGB-encoded.

@group(0) @binding(0) var linear_texture: texture_2d<f32>;
@group(0) @binding(1) var output: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let color = textureLoad(linear_texture, id.xy, 0);
    let light = clip(color.rgb);
    let opaque = color.a >= 1.0;
    let shown = select(decode(encode(light) * color.a), light, opaque);
    textureStore(output, id.xy, vec4f(shown, color.a));
}
