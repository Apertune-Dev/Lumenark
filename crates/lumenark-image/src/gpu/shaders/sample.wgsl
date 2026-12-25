// Copies the visible part of the photo at output size, in linear light.
// Must match `corrected`, `sample`, and `sample_sharp` in cpu/mod.rs, and `Warp::source`.

struct Params {
    // Position of the first pixel in the photo, and steps for one pixel to the right and down.
    origin: vec2f,
    across: vec2f,
    down: vec2f,
    // Pixels of the chosen mipmap level per photo pixel.
    level_scale: vec2f,
    // Size of the whole photo at the chosen level.
    level_size: vec2u,
    // Size of one tile at the chosen level.
    tile_size: vec2u,
    level: u32,
    // Number of tiles in each row of tiles.
    columns: u32,
    // Whether to read 4 x 4 pixels for each one instead of 2 x 2.
    is_sharp: u32,

    // Correction of the lens. See `Warp` in lens/warp.rs.
    has_lens: u32,
    distortion: vec4f,
    red: vec3f,
    has_fringes: u32,
    blue: vec3f,
    radius: f32,
    vignetting: vec3f,
    vignetting_amount: f32,
    center: vec2f,
    scale: f32,
    corners: f32,
    // Positions are divided by this: its value at the first pixel, and steps like those above.
    // It is 1 everywhere if the perspective is not corrected. See `Frame::to_photo`.
    weight: vec3f,
}

// Limits how much corners are brightened.
const LEAST_LIGHT = 0.1;
const LEAST_WEIGHT = 1e-3;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var tiles: texture_2d_array<f32>;
@group(0) @binding(2) var output: texture_storage_2d<rgba16float, write>;
@group(0) @binding(3) var<storage, read_write> lens_error: atomic<u32>;

fn load(position: vec2i) -> vec4f {
    let pixel = vec2u(clamp(position, vec2i(0), vec2i(params.level_size) - 1));
    let tile = pixel / params.tile_size;
    let layer = tile.y * params.columns + tile.x;
    return textureLoad(tiles, pixel % params.tile_size, layer, i32(params.level));
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let pixel = vec2f(id.xy) + 0.5;
    let weight = max(dot(params.weight, vec3f(1.0, pixel)), LEAST_WEIGHT);
    let position = params.origin + pixel.x * params.across + pixel.y * params.down;
    textureStore(output, id.xy, corrected(position / weight));
}

// WGSL comparisons are false for NaN, and infinity is above every finite f32 value.
fn finite(value: f32) -> bool {
    return abs(value) <= 3.4028235e+38;
}

fn supported_coordinate(value: f32) -> bool {
    return finite(value) && abs(value) <= 1.0e9;
}

fn supported_position(value: vec2f) -> bool {
    return supported_coordinate(value.x) && supported_coordinate(value.y);
}

// Read the color of a position after correcting the lens.
fn corrected(position: vec2f) -> vec4f {
    if params.has_lens == 0u {
        return sample(position);
    }
    let offset = (position - params.center) * params.scale;
    let input_r = length(offset) / params.radius;
    let d = params.distortion;
    let bend = 1.0 + input_r * (d.x + input_r * (d.y + input_r * (d.z + input_r * d.w)));
    let green = offset * bend;
    // From here on, distances are those in the original photo. Keep the operation order in
    // sync with Warp::calculate; actual f32 validity is reported through lens_error below.
    let corrected_r = input_r * bend;
    let square = corrected_r * corrected_r;
    let v = params.vignetting;
    let light = 1.0 + square * (v.x + square * (v.y + square * v.z));
    let base_gain = 1.0 + params.vignetting_amount * (1.0 / max(light, LEAST_LIGHT) - 1.0);
    let gain = base_gain * exp2(params.corners * square);

    let red_factor = params.red.x + corrected_r * (params.red.y + corrected_r * params.red.z);
    let blue_factor = params.blue.x + corrected_r * (params.blue.y + corrected_r * params.blue.z);
    let red_position = params.center + green * red_factor;
    let green_position = params.center + green;
    let blue_position = params.center + green * blue_factor;
    let valid = finite(input_r) && finite(corrected_r) && finite(bend) && finite(square)
        && finite(light) && finite(gain) && gain >= 0.0
        && supported_position(red_position) && supported_position(green_position)
        && supported_position(blue_position);
    if !valid {
        atomicStore(&lens_error, 1u);
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }

    var color = sample(green_position);
    if params.has_fringes != 0u {
        color.r = sample(red_position).r;
        color.b = sample(blue_position).b;
    }
    let corrected = color.rgb * gain;
    return vec4f(clamp(corrected, vec3f(-65504.0), vec3f(65504.0)), color.a);
}

fn sample(position: vec2f) -> vec4f {
    let texel = position * params.level_scale - 0.5;
    let first = floor(texel);
    let weight = texel - first;
    let corner = vec2i(first);
    if params.is_sharp != 0u {
        return sample_sharp(corner, weight);
    }

    let top = mix(load(corner), load(corner + vec2i(1, 0)), weight.x);
    let bottom = mix(load(corner + vec2i(0, 1)), load(corner + vec2i(1, 1)), weight.x);
    return mix(top, bottom, weight.y);
}

// Keeps details (Catmull-Rom).
fn sample_sharp(corner: vec2i, weight: vec2f) -> vec4f {
    let columns = cubic(weight.x);
    let rows = cubic(weight.y);
    var total = vec4f(0.0);
    for (var y = 0; y < 4; y++) {
        for (var x = 0; x < 4; x++) {
            total += load(corner + vec2i(x - 1, y - 1)) * columns[x] * rows[y];
        }
    }
    // The weights at the sides are negative.
    return vec4f(max(total.rgb, vec3f(0.0)), clamp(total.a, 0.0, 1.0));
}

fn cubic(t: f32) -> vec4f {
    return vec4f(
        t * (-0.5 + t * (1.0 - 0.5 * t)),
        1.0 + t * t * (-2.5 + 1.5 * t),
        t * (0.5 + t * (2.0 - 1.5 * t)),
        t * t * (-0.5 + 0.5 * t),
    );
}
