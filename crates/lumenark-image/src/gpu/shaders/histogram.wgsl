// Counts how often each 8-bit sRGB value occurs, and light above white. Must match `Histogram` in
// histogram.rs, which also defines the order of the counters.

const PER_STOP: u32 = 64u;
const VALUES: u32 = 448u;

struct Histogram {
    red: array<atomic<u32>, VALUES>,
    green: array<atomic<u32>, VALUES>,
    blue: array<atomic<u32>, VALUES>,
    luminosity: array<atomic<u32>, VALUES>,
    clipped_shadows: atomic<u32>,
    clipped_highlights: atomic<u32>,
    pixel_count: atomic<u32>,
    is_bright: atomic<u32>,
}

@group(0) @binding(0) var linear_texture: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> histogram: Histogram;

// How many times brighter than white light can be. 0 if everything above white is lost.
@group(0) @binding(2) var<uniform> headroom: vec4f;

fn value_of(light: f32) -> u32 {
    if light <= 1.0 {
        return u32(encode(vec3f(light)).x * 255.0 + 0.5);
    }
    return min(256u + u32(log2(light) * f32(PER_STOP)), VALUES - 1u);
}

fn count_bright(light: vec3f) {
    let value = vec3u(value_of(light.r), value_of(light.g), value_of(light.b));
    atomicAdd(&histogram.red[value.r], 1u);
    atomicAdd(&histogram.green[value.g], 1u);
    atomicAdd(&histogram.blue[value.b], 1u);
    atomicAdd(&histogram.luminosity[value_of(luminance(light))], 1u);
    if any(value == vec3u(0u)) {
        atomicAdd(&histogram.clipped_shadows, 1u);
    }
    if any(light > vec3f(headroom.x)) {
        atomicAdd(&histogram.clipped_highlights, 1u);
    }
    atomicAdd(&histogram.pixel_count, 1u);
    atomicOr(&histogram.is_bright, 1u);
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(linear_texture)) {
        return;
    }
    let color = textureLoad(linear_texture, id.xy, 0);
    if color.a == 0.0 {
        return; // invisible
    }
    if headroom.x > 0.0 {
        count_bright(max(color.rgb, vec3f(0.0)));
        return;
    }
    let light = clip(color.rgb);
    let value = vec3u(encode(light) * 255.0 + 0.5);
    let luminosity = u32(encode(vec3f(luminance(light))).x * 255.0 + 0.5);

    atomicAdd(&histogram.red[value.r], 1u);
    atomicAdd(&histogram.green[value.g], 1u);
    atomicAdd(&histogram.blue[value.b], 1u);
    atomicAdd(&histogram.luminosity[min(luminosity, 255u)], 1u);
    if any(value == vec3u(0u)) {
        atomicAdd(&histogram.clipped_shadows, 1u);
    }
    if any(value == vec3u(255u)) {
        atomicAdd(&histogram.clipped_highlights, 1u);
    }
    atomicAdd(&histogram.pixel_count, 1u);
}
