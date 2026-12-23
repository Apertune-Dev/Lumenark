// Increases the difference to a blurred copy (unsharp mask) in two passes. Changes only the
// brightness. Must match `sharpen` in cpu/filter.rs.

struct Params {
    // For the middle and for the pixels on one side.
    weights: array<vec4f, 3>,
    strength: f32,
    threshold: f32,
    reach: i32,
    // 0: calculate the brightness and blur it horizontally, 1: finish.
    pass_kind: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var photo: texture_2d<f32>;
// Brightness, and its horizontal blur.
@group(0) @binding(2) var values: texture_2d<f32>;
@group(0) @binding(3) var output: texture_storage_2d<rgba16float, write>;

const MOST_CHANGE = 0.2;
const DARK = 0.001;
const MAX_LIGHT = 65504.0;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let position = vec2i(id.xy);
    if params.pass_kind == 0u {
        var sum = 0.0;
        for (var x = -params.reach; x <= params.reach; x++) {
            sum += brightness(near(position + vec2i(x, 0))) * weight(abs(x));
        }
        textureStore(output, id.xy, vec4f(brightness(position), sum, 0.0, 0.0));
        return;
    }

    let color = textureLoad(photo, position, 0);
    let before = brightness(position);
    var blurred = 0.0;
    for (var y = -params.reach; y <= params.reach; y++) {
        blurred += textureLoad(values, near(position + vec2i(0, y)), 0).g * weight(abs(y));
    }
    var change = params.strength * (before - blurred);
    if params.threshold > 0.0 {
        let t = clamp(contrast(position) / params.threshold - 1.0, 0.0, 1.0);
        change *= t * t * (3.0 - 2.0 * t);
    }
    change /= 1.0 + abs(change) / MOST_CHANGE;
    let light = decode(vec3f(before, max(before + change, 0.0), 0.0));
    let factor = (light.y + DARK) / (light.x + DARK);
    textureStore(output, id.xy, vec4f(min(color.rgb * factor, vec3f(MAX_LIGHT)), color.a));
}

fn near(position: vec2i) -> vec2i {
    return clamp(position, vec2i(0), vec2i(textureDimensions(photo)) - 1);
}

fn weight(distance: i32) -> f32 {
    return params.weights[distance / 4][distance % 4];
}

fn brightness(position: vec2i) -> f32 {
    let light = luminance(textureLoad(photo, position, 0).rgb);
    return encode(vec3f(max(light, 0.0))).x;
}

// Standard deviation of the brightness around a pixel.
fn contrast(position: vec2i) -> f32 {
    let middle = textureLoad(values, position, 0).r;
    var sum = 0.0;
    var squares = 0.0;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let value = textureLoad(values, near(position + vec2i(x, y)), 0).r - middle;
            sum += value;
            squares += value * value;
        }
    }
    let mean = sum / 25.0;
    return sqrt(max(squares / 25.0 - mean * mean, 0.0));
}
