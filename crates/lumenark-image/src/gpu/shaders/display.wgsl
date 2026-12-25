// Prepares the linear result for the screen. egui expects colors that were multiplied by
// alpha while encoded, and shows them without a change. Must match display.rs.

struct Params {
    red: vec4f,
    green: vec4f,
    blue: vec4f,
    // How many times brighter than white the light of the window can be. 0 if it has the usual
    // range, whose colors come from the table.
    headroom: vec4f,
}

@group(0) @binding(0) var linear_texture: texture_2d<f32>;
@group(0) @binding(1) var output: texture_storage_2d<rgba16float, write>;
// Linear sRGB to the linear light of the screen.
@group(0) @binding(2) var<uniform> params: Params;
// Values for the screen, for light with evenly spaced square roots.
@group(0) @binding(3) var<storage, read> table: array<vec4f>;

fn look_up(light: f32) -> vec3f {
    let last = arrayLength(&table) - 1u;
    let position = sqrt(clamp(light, 0.0, 1.0)) * f32(last);
    let index = min(u32(position), last - 1u);
    return mix(table[index].rgb, table[index + 1u].rgb, position - f32(index));
}

// Must match hdr.rs.
fn limit_light(light: vec3f, headroom: f32) -> vec3f {
    let highest = max(light.r, max(light.g, light.b));
    let start = (1.0 + headroom) / 2.0;
    if highest <= start {
        return light;
    }
    let rest = max(headroom - start, 1e-6);
    return light * (start + rest * (1.0 - exp(-(highest - start) / rest))) / highest;
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let color = textureLoad(linear_texture, id.xy, 0);
    if params.headroom.x > 0.0 {
        let light = limit_light(color.rgb, params.headroom.x);
        let encoded = sign(light) * encode(abs(light));
        textureStore(output, id.xy, vec4f(encoded * color.a, color.a));
        return;
    }
    let red = look_up(dot(color.rgb, params.red.xyz)).r;
    let green = look_up(dot(color.rgb, params.green.xyz)).g;
    let blue = look_up(dot(color.rgb, params.blue.xyz)).b;
    textureStore(output, id.xy, vec4f(vec3f(red, green, blue) * color.a, color.a));
}
