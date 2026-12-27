// The color mixer and color grading, used by combine.wgsl. Must match grade.rs.

const RADIANS = 0.017453293;

fn to_lab(wide: vec3f) -> vec3f {
    let cones = max(vec3f(0.0), vec3f(
        dot(wide, vec3f(0.6167558, 0.3601984, 0.0230458)),
        dot(wide, vec3f(0.2651331, 0.6358394, 0.0990276)),
        dot(wide, vec3f(0.1001026, 0.2039065, 0.6959908)),
    ));
    let roots = pow(cones, vec3f(1.0 / 3.0));
    return vec3f(
        dot(roots, vec3f(0.2104543, 0.7936178, -0.004072)),
        dot(roots, vec3f(1.9779985, -2.4285922, 0.4505937)),
        dot(roots, vec3f(0.025904, 0.7827718, -0.8086758)),
    );
}

// Position of a color of the photo for color ranges.
fn range_position(light: vec3f) -> vec3f {
    let lab = to_lab(to_wide(clip(light)));
    return vec3f(lab.x * 0.25, lab.yz / (lab.x + 0.1)) / 0.3;
}

const SOFT_HUE = 60.0;
const SOFT_SATURATION = 0.5;
const GREY_SATURATION = 0.02;

// Hue in degrees and saturation of a color of the photo in the color wheel.
fn wheel_place(light: vec3f) -> vec2f {
    let color = range_position(light).yz;
    let chroma = length(color);
    if chroma <= 1e-6 {
        return vec2f(0.0);
    }
    let edge = 0.17 / (0.7 + 0.1) / 0.3;
    return vec2f(turn(atan2(color.y, color.x) / RADIANS), min(chroma / edge, 1.0));
}

fn mix_colors(wide: vec3f) -> vec3f {
    let before = to_lab(wide);
    let lightness = before.x;
    let color = before.yz;
    let chroma = length(color);
    if chroma <= 1e-6 {
        return wide;
    }
    let change = mixer_change(turn(atan2(color.y, color.x) / RADIANS));
    let colored = smooth_part(chroma / (0.1 * lightness));
    let brightness = exp2(change.z * colored / 3.0);
    let sine = sin(change.x);
    let cosine = cos(change.x);
    let turned = vec2f(color.x * cosine - color.y * sine, color.x * sine + color.y * cosine);
    let lab = brightness * vec3f(lightness, turned * (1.0 + change.y));
    return from_lab_in_range(lab);
}

fn from_lab(lab: vec3f) -> vec3f {
    let roots = vec3f(
        dot(lab, vec3f(1.0, 0.3963378, 0.2158038)),
        dot(lab, vec3f(1.0, -0.1055613, -0.0638542)),
        dot(lab, vec3f(1.0, -0.0894842, -1.2914855)),
    );
    let cones = roots * roots * roots;
    return vec3f(
        dot(cones, vec3f(2.139907, -1.2463896, 0.1064828)),
        dot(cones, vec3f(-0.8847359, 2.163231, -0.2784951)),
        dot(cones, vec3f(-0.0485738, -0.4545031, 1.5030769)),
    );
}

fn is_in_range(wide: vec3f) -> bool {
    return all(wide >= vec3f(-1e-4));
}

// Less saturated if values were negative otherwise.
fn from_lab_in_range(lab: vec3f) -> vec3f {
    var wide = from_lab(lab);
    if !is_in_range(wide) {
        var part = 0.0;
        var step = 0.5;
        for (var i = 0; i < 8; i++) {
            if is_in_range(from_lab(vec3f(lab.x, lab.yz * (part + step)))) {
                part += step;
            }
            step *= 0.5;
        }
        wide = from_lab(vec3f(lab.x, lab.yz * part));
    }
    return max(wide, vec3f(0.0));
}

// Hue in radians, saturation, and stops. Fades between the two nearest colors.
fn mixer_change(hue: f32) -> vec3f {
    var result = vec3f(0.0);
    for (var i = 0u; i < 8u; i++) {
        let color = params.mixer[i];
        let next = params.mixer[(i + 1u) % 8u];
        let width = turn(next.x - color.x);
        let position = turn(hue - color.x);
        if position < width {
            result = mix(color.yzw, next.yzw, smooth_part(position / width));
        }
    }
    return result;
}

// Degrees from 0 to 360.
fn turn(degrees: f32) -> f32 {
    return degrees - 360.0 * floor(degrees / 360.0);
}

fn smooth_part(part: f32) -> f32 {
    let t = clamp(part, 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn grade_tones(color: vec3f) -> vec3f {
    let brightness = clamp(wide_luminance(color), 0.0, 1.0);
    let tone = pow(brightness, params.exponent);
    let width = 2.0 * params.transition;
    let shadows = 1.0 - smooth_part((tone - 1.0 / 3.0 + params.transition) / width);
    let highlights = smooth_part((tone - 2.0 / 3.0 + params.transition) / width);
    let tint = params.tones[0] * shadows
        + params.tones[1] * (1.0 - shadows - highlights)
        + params.tones[2] * highlights;
    let darkness = 1.0 - brightness;
    let strength = 1.0 - darkness * darkness * darkness * darkness;
    return max(color * (1.0 + tint.w) + tint.rgb * strength, vec3f(0.0));
}
