// Vignette and grain, used by combine.wgsl. Must match effects.rs.

fn apply_effects(any_light: vec3f, pixel: vec2f) -> vec3f {
    let position = params.place_origin + pixel * params.place_step;
    var light = any_light;
    // x: stops, y: start, z: end, w: exponent
    let vignette = params.vignette;
    if vignette.x != 0.0 {
        let offset = max(abs((position - params.crop_center) / params.vignette_axes), vec2f(1e-6));
        let powers = pow(offset, vec2f(vignette.w));
        let distance = pow(powers.x + powers.y, 1.0 / vignette.w);
        light *= exp2(vignette.x * smooth_part((distance - vignette.y) / (vignette.z - vignette.y)));
    }
    if params.grain > 0.0 {
        let color = encode(to_wide(light));
        let brightness = clamp(wide_luminance(color), 0.0, 1.0);
        let change = params.grain * 4.0 * brightness * (1.0 - brightness) * noise_at(position);
        light = from_wide(decode(max(color + change, vec3f(0.0))));
    }
    return light;
}

fn noise_at(position: vec2f) -> f32 {
    let at = position / params.grain_cell;
    let fine = noise(at, 1u)
        + noise(vec2f(0.8 * at.x - 0.6 * at.y, 0.6 * at.x + 0.8 * at.y), 2u);
    let coarse = noise(vec2f(0.21 * at.x - 0.28 * at.y, 0.28 * at.x + 0.21 * at.y), 3u);
    let rough = params.grain_roughness;
    return (fine * 0.70710678 + rough * coarse) / sqrt(1.0 + rough * rough);
}

fn noise(at: vec2f, seed: u32) -> f32 {
    let low = floor(at);
    let cell = vec2i(low);
    let t = at - low;
    let part = t * t * (3.0 - 2.0 * t);
    let top = mix(random(cell, seed), random(cell + vec2i(1, 0), seed), part.x);
    let bottom = mix(random(cell + vec2i(0, 1), seed), random(cell + vec2i(1, 1), seed), part.x);
    return mix(top, bottom, part.y);
}

fn random(cell: vec2i, seed: u32) -> f32 {
    let at = bitcast<vec2u>(cell);
    var bits = (at.x * 0x9E3779B1u) ^ (at.y * 0x85EBCA77u) ^ (seed * 0xC2B2AE3Du);
    bits = (bits ^ (bits >> 15u)) * 0x2C1B3C6Du;
    bits = (bits ^ (bits >> 12u)) * 0x297A2D39u;
    bits ^= bits >> 15u;
    return f32((bits & 0xFFFFu) + (bits >> 16u)) / 65535.0 - 1.0;
}
