// Shared by all shaders. Must match color.rs.

fn decode(value: vec3f) -> vec3f {
    let low = value / 12.92;
    let high = pow((value + 0.055) / 1.055, vec3f(2.4));
    return select(high, low, value <= vec3f(0.04045));
}

fn encode(light: vec3f) -> vec3f {
    let low = light * 12.92;
    let high = 1.055 * pow(light, vec3f(1.0 / 2.4)) - 0.055;
    return select(high, low, light <= vec3f(0.0031308));
}

fn clip(color: vec3f) -> vec3f {
    return clamp(color, vec3f(0.0), vec3f(1.0));
}

// Linear sRGB to Rec. 2020.
fn to_wide(color: vec3f) -> vec3f {
    return vec3f(
        dot(color, vec3f(0.6274039, 0.32928304, 0.04331307)),
        dot(color, vec3f(0.06909729, 0.9195404, 0.01136232)),
        dot(color, vec3f(0.01639144, 0.08801331, 0.89559525)),
    );
}

fn from_wide(color: vec3f) -> vec3f {
    return vec3f(
        dot(color, vec3f(1.660491, -0.58764114, -0.07284986)),
        dot(color, vec3f(-0.12455047, 1.1328999, -0.00834942)),
        dot(color, vec3f(-0.01815076, -0.1005789, 1.11872966)),
    );
}

// Perceived brightness of linear light (Rec. 709).
fn luminance(light: vec3f) -> f32 {
    return dot(light, vec3f(0.2126, 0.7152, 0.0722));
}

// The same for a color with the primaries of Rec. 2020.
fn wide_luminance(light: vec3f) -> f32 {
    return dot(light, vec3f(0.2627, 0.6780, 0.0593));
}
