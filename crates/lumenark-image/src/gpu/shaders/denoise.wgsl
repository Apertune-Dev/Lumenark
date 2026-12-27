// Reduces noise, or makes skin more even, in several passes. Splits a photo into structures of different sizes, and
// makes those weaker that are not stronger than noise (wavelet shrinkage).
// Must match `weaken` in cpu/filter.rs.

struct Params {
    // Squared differences that count as noise, for brightness, red, and blue.
    noise: vec3f,
    // See `main`.
    pass_kind: u32,
    // Step between the pixels to read.
    spacing: vec2i,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var fine: texture_2d<f32>;
@group(0) @binding(2) var smooth_texture: texture_2d<f32>;
@group(0) @binding(3) var kept: texture_2d<f32>;
@group(0) @binding(4) var output: texture_storage_2d<rgba16float, write>;

const MAX_LIGHT = 65504.0;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let position = vec2i(id.xy);
    var result: vec4f;
    switch params.pass_kind {
        case 0u: {
            let color = textureLoad(fine, position, 0);
            result = vec4f(separate(encode(to_wide(color.rgb))), color.a);
        }
        case 1u: {
            result = blur(position);
        }
        case 2u: {
            result = vec4f(keep_structures(position), 0.0);
        }
        // Like 2, and add what was kept before.
        case 3u: {
            let before = textureLoad(kept, position, 0).rgb;
            result = vec4f(before + keep_structures(position), 0.0);
        }
        default: {
            let coarse = textureLoad(smooth_texture, position, 0);
            let color = decode(join(textureLoad(kept, position, 0).rgb + coarse.rgb));
            result = vec4f(min(from_wide(color), vec3f(MAX_LIGHT)), coarse.a);
        }
    }
    textureStore(output, id.xy, result);
}

fn near(position: vec2i) -> vec2i {
    return clamp(position, vec2i(0), vec2i(textureDimensions(fine)) - 1);
}

// Average pixels in one direction (cubic B-spline).
fn blur(position: vec2i) -> vec4f {
    let middle = textureLoad(fine, position, 0);
    var sum = middle.rgb * 0.375;
    sum += (load(position - params.spacing) + load(position + params.spacing)) * 0.25;
    sum += (load(position - 2 * params.spacing) + load(position + 2 * params.spacing)) * 0.0625;
    return vec4f(sum, middle.a);
}

fn load(position: vec2i) -> vec3f {
    return textureLoad(fine, near(position), 0).rgb;
}

// Structures of one size, without noise (Wiener filter).
fn keep_structures(position: vec2i) -> vec3f {
    var energy = vec3f(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let value = detail(near(position + vec2i(x, y) * params.spacing));
            energy += value * value / 9.0;
        }
    }
    let share = (energy - params.noise) / max(energy, vec3f(1e-12));
    return detail(position) * max(share, vec3f(0.0));
}

fn detail(position: vec2i) -> vec3f {
    return textureLoad(fine, position, 0).rgb - textureLoad(smooth_texture, position, 0).rgb;
}

// Brightness, and the difference of red and blue to it.
fn separate(color: vec3f) -> vec3f {
    let brightness = dot(color, vec3f(0.25, 0.5, 0.25));
    return vec3f(brightness, color.r - brightness, color.b - brightness);
}

fn join(values: vec3f) -> vec3f {
    return values.x + vec3f(values.y, -0.5 * (values.y + values.z), values.z);
}
