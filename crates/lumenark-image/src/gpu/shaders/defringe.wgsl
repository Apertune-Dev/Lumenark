// Removes the color of purple and green fringes near edges in two passes.
// Must match `defringe` in cpu/filter.rs.

struct Params {
    // How much of the color to remove, from 0 to 1.
    purple: f32,
    green: f32,
    // How much an edge counts less for each pixel of distance.
    falloff: f32,
    reach: i32,
    // 0: compare the brightness horizontally, 1: finish.
    pass_kind: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var photo: texture_2d<f32>;
// Highest and lowest brightness of each row.
@group(0) @binding(2) var values: texture_2d<f32>;
@group(0) @binding(3) var output: texture_storage_2d<rgba16float, write>;

const PURPLE = vec4f(3.9, 4.3, 5.4, 5.8);
const GREEN = vec4f(1.5, 1.9, 2.9, 3.3);
const CONTRAST = vec2f(0.15, 0.35);

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let position = vec2i(id.xy);
    var highest = 0.0;
    var lowest = 1e4;
    for (var distance = -params.reach; distance <= params.reach; distance++) {
        var found: vec2f;
        if params.pass_kind == 0u {
            found = vec2f(brightness(near(position + vec2i(distance, 0))));
        } else {
            found = textureLoad(values, near(position + vec2i(0, distance)), 0).rg;
        }
        let less = params.falloff * f32(abs(distance));
        highest = max(highest, found.x - less);
        lowest = min(lowest, found.y + less);
    }
    if params.pass_kind == 0u {
        textureStore(output, id.xy, vec4f(highest, lowest, 0.0, 0.0));
        return;
    }

    let color = textureLoad(photo, position, 0);
    let hue = hue_of(encode(max(to_wide(color.rgb), vec3f(0.0))));
    let edge = rise(CONTRAST.x, CONTRAST.y, highest - lowest);
    let share = edge * (params.purple * band(PURPLE, hue) + params.green * band(GREEN, hue));
    let gray = vec3f(luminance(color.rgb));
    textureStore(output, id.xy, vec4f(mix(color.rgb, gray, share), color.a));
}

fn near(position: vec2i) -> vec2i {
    return clamp(position, vec2i(0), vec2i(textureDimensions(photo)) - 1);
}

fn brightness(position: vec2i) -> f32 {
    let light = luminance(textureLoad(photo, position, 0).rgb);
    return encode(vec3f(max(light, 0.0))).x;
}

fn rise(start: f32, end: f32, value: f32) -> f32 {
    return clamp((value - start) / (end - start), 0.0, 1.0);
}

fn band(limits: vec4f, hue: f32) -> f32 {
    return rise(limits.x, limits.y, hue) * (1.0 - rise(limits.z, limits.w, hue));
}

// From 0 to 6, where red is 0, green 2, and blue 4. Gray counts as red.
fn hue_of(color: vec3f) -> f32 {
    let most = max(color.r, max(color.g, color.b));
    let range = most - min(color.r, min(color.g, color.b));
    if range <= 0.0 {
        return 0.0;
    }
    if most == color.g {
        return 2.0 + (color.b - color.r) / range;
    }
    if most == color.b {
        return 4.0 + (color.r - color.g) / range;
    }
    let hue = (color.g - color.b) / range;
    return select(hue, hue + 6.0, hue < 0.0);
}
