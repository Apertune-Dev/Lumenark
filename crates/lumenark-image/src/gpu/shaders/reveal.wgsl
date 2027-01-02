// Changes light as much as it differs between the photo and its sharp version. Must match ai_sharpen.rs.

// Keeps noise in almost black places from becoming large factors.
const DARKEST = 1e-3;

@group(0) @binding(0) var edited: texture_2d<f32>;
@group(0) @binding(1) var soft: texture_2d<f32>;
@group(0) @binding(2) var sharp: texture_2d<f32>;
@group(0) @binding(3) var output: texture_storage_2d<rgba16float, write>;
@group(0) @binding(4) var<uniform> amount: f32;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let color = textureLoad(edited, id.xy, 0);
    let before = max(luminance(textureLoad(soft, id.xy, 0).rgb), 0.0) + DARKEST;
    let after = max(luminance(textureLoad(sharp, id.xy, 0).rgb), 0.0) + DARKEST;
    let light = color.rgb * pow(after / before, amount);
    textureStore(output, id.xy, vec4f(clamp(light, vec3f(-65504.0), vec3f(65504.0)), color.a));
}
