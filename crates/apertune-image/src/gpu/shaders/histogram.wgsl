// Counts how often each 8-bit sRGB value occurs. Must match `Histogram` in
// histogram.rs, which also defines the order of the counters.

struct Histogram {
    red: array<atomic<u32>, 256>,
    green: array<atomic<u32>, 256>,
    blue: array<atomic<u32>, 256>,
    luminosity: array<atomic<u32>, 256>,
    clipped_shadows: atomic<u32>,
    clipped_highlights: atomic<u32>,
    pixel_count: atomic<u32>,
}

@group(0) @binding(0) var linear_texture: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> histogram: Histogram;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(linear_texture)) {
        return;
    }
    let color = textureLoad(linear_texture, id.xy, 0);
    if color.a == 0.0 {
        return; // invisible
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
