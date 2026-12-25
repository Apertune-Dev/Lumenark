// Lumenark: the last pass for windows with a high dynamic range. Not part of the original crate.

// Brightness of white in the window. See `HdrOutput`.
override white: f32;

@group(0) @binding(0) var drawn: texture_2d<f32>;

// One triangle that covers the whole window.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    let x = f32(index & 1u) * 4.0 - 1.0;
    let y = f32(index >> 1u) * 4.0 - 1.0;
    return vec4f(x, y, 0.0, 1.0);
}

// Linear light with the primaries of sRGB, where 1 is white.
fn light_at(position: vec4f) -> vec3f {
    let color = textureLoad(drawn, vec2i(position.xy), 0).rgb;
    let value = abs(color);
    let low = value / 12.92;
    let high = pow((value + 0.055) / 1.055, vec3f(2.4));
    return sign(color) * select(high, low, value <= vec3f(0.04045));
}

@fragment
fn fs_linear(@builtin(position) position: vec4f) -> @location(0) vec4f {
    return vec4f(light_at(position) * white, 1.0);
}

// SMPTE ST 2084 with the primaries of Rec. 2020.
@fragment
fn fs_pq(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let light = light_at(position);
    let wide = vec3f(
        dot(light, vec3f(0.6274039, 0.32928304, 0.04331307)),
        dot(light, vec3f(0.06909729, 0.9195404, 0.01136232)),
        dot(light, vec3f(0.01639144, 0.08801331, 0.89559525)),
    );
    let power = pow(clamp(wide * white / 10000.0, vec3f(0.0), vec3f(1.0)), vec3f(0.15930176));
    let encoded = pow((0.8359375 + 18.851563 * power) / (1.0 + 18.6875 * power), vec3f(78.84375));
    return vec4f(encoded, 1.0);
}
