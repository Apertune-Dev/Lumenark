// Runs one step of a render plan: adjusts a color, blends it with the color below,
// and mixes the result in by opacity and mask.
// Must match adjust.rs, look.rs, color_table.rs, hue_table.rs, cpu/mod.rs, cpu/blend.rs and cpu/mask.rs.

struct Params {
    // Position of the first pixel in the photo, and steps for one pixel to the right and down.
    origin: vec2f,
    across: vec2f,
    down: vec2f,
    image_size: vec2f,
    opacity: f32,
    blend_mode: u32,
    has_mask: u32,
    inverted: u32,
    component_count: u32,
    feather: f32,
    density: f32,
    // 0: only `gain` and `tint`, 1: only `gain` with the primaries of Rec. 2020,
    // 2: the look of a RAW photo, 3: like 1, with tone and color, 4: vignette and grain,
    // 5: a table of colors, 6: the correction of a camera profile.
    kind: u32,
    vibrance: f32,
    saturation: f32,
    // 5: steps per channel. 6: number of entries.
    table_size: u32,
    // 5: whether light above white stays brighter. 6: whether the brightness is encoded before it
    // is looked up.
    is_encoded: u32,
    // Brighter light is reduced to `limit` before `gain` and `tint`.
    gain: vec3f,
    limit: f32,
    tint: vec3f,
    has_table: u32,
    has_mixer: u32,
    has_grading: u32,
    transition: f32,
    exponent: f32,
    // 5: the first two are the colors of the first and the last entry.
    mixer: array<vec4f, 8>,
    // 6: the rows of a matrix, with the steps of hue, saturation, and brightness.
    tones: array<vec4f, 3>,
    // Positions are divided by this: its value at the first pixel, and steps like those above.
    // It is 1 everywhere if the perspective is not corrected. See `Frame::to_photo`.
    weight: vec3f,
    // The rest is for effects.wgsl. Lengths are in photo pixels, seen from the corner of the crop.
    grain: f32,
    // Position of the first pixel, and the distance between pixels.
    place_origin: vec2f,
    place_step: vec2f,
    vignette: vec4f,
    vignette_axes: vec2f,
    crop_center: vec2f,
    grain_cell: f32,
    grain_roughness: f32,
}

struct Component {
    combine: u32,
    shape: u32,
    first_piece: u32,
    piece_count: u32,
    a: vec4f,
    b: vec4f,
    // Colors of a brush that selects similar ones. Color ranges use the pieces instead.
    first_color: u32,
    color_count: u32,
    padding: vec2u,
}

// Part of a brush stroke. Lengths are in pixels of the full image.
struct Piece {
    low: vec2f,
    high: vec2f,
    first_point: u32,
    point_count: u32,
    radius: f32,
    hardness: f32,
    strength: f32,
    // 0 replaces weaker paint, 1 erases, and 2 adds to it.
    change: u32,
    ends_stroke: u32,
    // Whether the parts of radius and strength at each point follow after the points.
    has_factors: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> components: array<Component>;
@group(0) @binding(2) var below_texture: texture_2d<f32>;
@group(0) @binding(3) var adjusted_texture: texture_2d<f32>;
@group(0) @binding(4) var original_texture: texture_2d<f32>;
@group(0) @binding(5) var output: texture_storage_2d<rgba16float, write>;
@group(0) @binding(6) var<storage, read> pieces: array<Piece>;
@group(0) @binding(7) var<storage, read> points: array<vec2f>;
// For tone: encoded values after the tone settings, for evenly spaced values before them.
// For a look: light after it, for values before it with evenly spaced square roots.
@group(0) @binding(8) var<storage, read> table: array<vec4f>;

// Table entries for a range of 1.
const TABLE_STEPS = 256.0;
// The same for a look, whose entries have evenly spaced square roots.
const LOOK_STEPS = 1024.0;
const LEAST_WEIGHT = 1e-3;

// Largest value of a half float. Clipping avoids infinity, and NaN after it.
const MAX_LIGHT = 65504.0;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(output)) {
        return;
    }
    let below = textureLoad(below_texture, id.xy, 0);
    let input = min(textureLoad(adjusted_texture, id.xy, 0).rgb, vec3f(params.limit));
    let pixel = vec2f(id.xy) + 0.5;
    let adjusted = adjust(input, pixel);

    var amount = params.opacity;
    if params.has_mask != 0u {
        let position = params.origin + pixel.x * params.across + pixel.y * params.down;
        let weight = max(dot(params.weight, vec3f(1.0, pixel)), LEAST_WEIGHT);
        amount *= mask_strength(position / weight, textureLoad(original_texture, id.xy, 0).rgb);
    }

    var color = below.rgb;
    if amount > 0.0 {
        color += (blend(below.rgb, adjusted) - below.rgb) * amount;
    }
    textureStore(output, id.xy, vec4f(min(color, vec3f(MAX_LIGHT)), below.a));
}

// ---- Adjustments ----

fn adjust(light: vec3f, pixel: vec2f) -> vec3f {
    if params.kind == 0u {
        return light * params.gain + params.tint;
    }
    if params.kind == 2u {
        return apply_look(light);
    }
    if params.kind == 4u {
        return apply_effects(light, pixel);
    }
    if params.kind == 5u {
        if params.is_encoded != 0u {
            let factor = max(highest(light), 1.0);
            return apply_color_table(light / factor) * factor;
        }
        return apply_color_table(light);
    }
    if params.kind == 6u {
        return apply_hue_table(light);
    }
    let wide = to_wide(light) * params.gain;
    if params.kind == 1u {
        return from_wide(wide);
    }
    var color = encode(wide);
    if params.has_table != 0u {
        color = vec3f(look_up(color.r).r, look_up(color.g).g, look_up(color.b).b);
    }
    if params.has_mixer != 0u {
        color = encode(mix_colors(decode(color)));
    }
    color = saturate_color(color);
    if params.has_grading != 0u {
        color = grade_tones(color);
    }
    return from_wide(decode(color));
}

// ---- Tables of colors ----

fn color_entry(corner: vec3u) -> vec3f {
    let size = params.table_size;
    return table[corner.r + size * (corner.g + size * corner.b)].rgb;
}

// Divides each cell into tetrahedra, and goes from its first to its last corner along the
// channel with the largest part first.
fn apply_color_table(light: vec3f) -> vec3f {
    let low = params.mixer[0].rgb;
    let high = params.mixer[1].rgb;
    let value = encode(clamp(light, vec3f(0.0), vec3f(1.0)));
    let last = f32(params.table_size - 1u);
    let position = clamp((value - low) / (high - low), vec3f(0.0), vec3f(1.0)) * last;
    let cell = min(vec3u(position), vec3u(params.table_size - 2u));
    let part = position - vec3f(cell);

    let most = highest(part);
    let least = lowest(part);
    let middle = part.r + part.g + part.b - most - least;
    var first = vec3u(0u, 0u, 1u);
    if part.r >= part.g && part.r >= part.b {
        first = vec3u(1u, 0u, 0u);
    } else if part.g >= part.b {
        first = vec3u(0u, 1u, 0u);
    }
    // The other two, without the smaller one.
    var third = vec3u(1u, 0u, 0u);
    if part.b <= part.g && part.b <= part.r && first.b == 0u {
        third = vec3u(0u, 0u, 1u);
    } else if part.g <= part.r && first.g == 0u {
        third = vec3u(0u, 1u, 0u);
    }
    let start = color_entry(cell);
    let one = color_entry(cell + first);
    let two = color_entry(cell + vec3u(1u) - third);
    let end = color_entry(cell + vec3u(1u));
    return decode(start + (one - start) * most + (two - one) * middle + (end - two) * least);
}

// ---- Camera profiles ----

fn apply_hue_table(light: vec3f) -> vec3f {
    var wide = vec3f(
        dot(params.tones[0].xyz, light),
        dot(params.tones[1].xyz, light),
        dot(params.tones[2].xyz, light),
    );
    if params.table_size > 0u {
        wide = change_hues(max(wide, vec3f(0.0)));
    }
    return vec3f(
        dot(wide, vec3f(2.034218, -0.7275364, -0.30668155)),
        dot(wide, vec3f(-0.228798, 1.2317303, -0.00293224)),
        dot(wide, vec3f(-0.0085555, -0.1532865, 1.161842)),
    );
}

fn change_hues(color: vec3f) -> vec3f {
    let value = highest(color);
    let range = value - lowest(color);
    var hue = 0.0;
    var saturation = 0.0;
    if range > 0.0 {
        saturation = range / value;
        if value == color.r {
            hue = (color.g - color.b) / range;
            if hue < 0.0 {
                hue += 6.0;
            }
        } else if value == color.g {
            hue = (color.b - color.r) / range + 2.0;
        } else {
            hue = (color.r - color.g) / range + 4.0;
        }
    }
    var brightness = value;
    if params.is_encoded != 0u {
        brightness = encode(vec3f(value)).r;
    }
    let change = look_up_hue(hue, saturation, brightness);
    brightness = max(brightness * change.z, 0.0);
    if params.is_encoded != 0u {
        brightness = decode(vec3f(brightness)).r;
    }
    hue = hue + change.x / 60.0;
    hue -= floor(hue / 6.0) * 6.0;
    saturation = clamp(saturation * change.y, 0.0, 1.0);

    // How far each channel is from the highest one.
    var k = vec3f(5.0, 3.0, 1.0) + hue;
    k -= floor(k / 6.0) * 6.0;
    let distance = clamp(min(k, 4.0 - k), vec3f(0.0), vec3f(1.0));
    return brightness - brightness * saturation * distance;
}

// The first and last step for a value from 0 to 1.
fn table_steps(position: f32, steps: u32) -> vec2u {
    let first = min(u32(position), max(steps, 2u) - 2u);
    return vec2u(first, min(first + 1u, steps - 1u));
}

fn look_up_hue(hue: f32, saturation: f32, brightness: f32) -> vec3f {
    let hue_steps = u32(params.tones[0].w);
    let saturation_steps = u32(params.tones[1].w);
    let value_steps = u32(params.tones[2].w);
    let hue_position = hue / 6.0 * f32(hue_steps);
    let hue_first = min(u32(hue_position), hue_steps - 1u);
    // The last hue is followed by the first one.
    let hues = vec2u(hue_first, (hue_first + 1u) % hue_steps);
    let saturation_position = clamp(saturation, 0.0, 1.0) * f32(saturation_steps - 1u);
    let saturations = table_steps(saturation_position, saturation_steps);
    let value_position = clamp(brightness, 0.0, 1.0) * f32(value_steps - 1u);
    let values = table_steps(value_position, value_steps);
    let part = vec3f(
        saturation_position - f32(saturations.x),
        hue_position - f32(hue_first),
        value_position - f32(values.x),
    );

    var result = vec3f(0.0);
    for (var corner = 0u; corner < 8u; corner++) {
        let side = vec3u(corner & 1u, (corner >> 1u) & 1u, (corner >> 2u) & 1u);
        let weights = select(1.0 - part, part, side == vec3u(1u));
        let index = (values[side.z] * hue_steps + hues[side.y]) * saturation_steps
            + saturations[side.x];
        result += table[index].xyz * weights.x * weights.y * weights.z;
    }
    return result;
}

// ---- Tone and color ----

// The brightest and darkest channel follow the curve, and the one between them keeps
// its relative position. The curve is applied to ProPhoto primaries.
fn apply_look(light: vec3f) -> vec3f {
    let wide = max(vec3f(0.0), vec3f(
        dot(light, vec3f(0.5293125, 0.3301362, 0.1405513)),
        dot(light, vec3f(0.09836175, 0.8734701, 0.02816816)),
        dot(light, vec3f(0.016875, 0.1176715, 0.8654535)),
    ));
    let bright = highest(wide);
    let dark = lowest(wide);
    let bright_result = look_curve(bright);
    let dark_result = look_curve(dark);
    var factor = 0.0;
    if bright > dark {
        factor = (bright_result - dark_result) / (bright - dark);
    }
    return dark_result + (light - dark) * factor;
}

fn look_curve(value: f32) -> f32 {
    return look_up_at(sqrt(value) * LOOK_STEPS).x;
}

fn look_up(value: f32) -> vec3f {
    return look_up_at(value * TABLE_STEPS);
}

fn look_up_at(wanted: f32) -> vec3f {
    let last = arrayLength(&table) - 1u;
    let position = clamp(wanted, 0.0, f32(last));
    let index = min(u32(position), last - 1u);
    return mix(table[index].rgb, table[index + 1u].rgb, position - f32(index));
}

fn saturate_color(color: vec3f) -> vec3f {
    let brightest = highest(color);
    if brightest <= 0.0 {
        return color;
    }
    let muted = lowest(color) / brightest;
    let factor = (1.0 + params.saturation) * (1.0 + params.vibrance * muted);
    let grey = wide_luminance(color);
    return max(grey + (color - grey) * factor, vec3f(0.0));
}

// ---- Masks ----

fn mask_strength(position: vec2f, original: vec3f) -> f32 {
    var selected = 0.0;
    for (var i = 0u; i < params.component_count; i++) {
        let component = components[i];
        let shape = shape_strength(component, position, original);
        switch component.combine {
            case 0u: { selected = max(selected, shape); }
            case 1u: { selected *= 1.0 - shape; }
            default: { selected *= shape; }
        }
    }
    if params.inverted != 0u {
        selected = 1.0 - selected;
    }
    return selected * params.density;
}

fn shape_strength(component: Component, position: vec2f, original: vec3f) -> f32 {
    let a = component.a;
    let feather = params.feather;
    let offset = position - a.xy * params.image_size;

    switch component.shape {
        case 0u: { // linear gradient: a = start, end
            let direction = (a.zw - a.xy) * params.image_size;
            let length_squared = dot(direction, direction);
            if length_squared == 0.0 {
                return 0.0;
            }
            let along = dot(offset, direction) / length_squared;
            return fade(-feather / 2.0, 1.0 + feather / 2.0, along);
        }
        case 1u: { // radial gradient: a = center, radius; b = sine, cosine
            if any(a.zw <= vec2f(0.0)) {
                return 0.0;
            }
            let sine = component.b.x;
            let cosine = component.b.y;
            let rotated = vec2f(
                offset.x * cosine + offset.y * sine,
                offset.y * cosine - offset.x * sine,
            );
            let distance = length(rotated / (a.zw * params.image_size));
            return fade(1.0 - feather, 1.0 + feather, distance);
        }
        case 2u: { // luminance range: a = minimum, maximum, smoothness
            let encoded = encode(vec3f(luminance(clip(original)))).x;
            let soft = a.z + feather;
            return fade(-a.x, soft - a.x, -encoded) * fade(a.y, a.y + soft, encoded);
        }
        case 3u: { // color range: a = tolerance, smoothness
            return color_strength(component, component.first_piece, component.piece_count, original);
        }
        case 4u: {
            return brush_strength(component, position);
        }
        case 5u: { // picture: a = width, height
            return picture_strength(component, position / params.image_size);
        }
        case 6u: { // hue range: a = hue, half of the width, saturation; b = smoothness
            let place = wheel_place(original);
            let away = abs(turn(place.x - a.x + 180.0) - 180.0);
            let soft = component.b.x + feather;
            let by_hue = fade(a.y, a.y + soft * SOFT_HUE, away);
            // Grey is in the middle, which belongs to every hue.
            let colored = min(place.y / GREY_SATURATION, 1.0);
            let soft_saturation = soft * SOFT_SATURATION;
            return mix(1.0, by_hue, colored)
                * fade(-a.z, soft_saturation - a.z, -place.y)
                * fade(a.w, a.w + soft_saturation, place.y);
        }
        case 7u: { // brush for similar colors: a = tolerance, smoothness
            let painted = brush_strength(component, position);
            if painted <= 0.0 {
                return 0.0;
            }
            let first = component.first_color;
            return painted * color_strength(component, first, component.color_count, original);
        }
        default: { // AI masks (255): nothing creates them yet
            return 0.0;
        }
    }
}

// How similar a color is to the nearest one of `count` colors, which begin at the point `start`.
fn color_strength(component: Component, start: u32, count: u32, original: vec3f) -> f32 {
    let place = range_position(original);
    var nearest = 1e6;
    for (var i = 0u; i < count; i++) {
        // Each color takes two points.
        let first = start + 2u * i;
        let color = vec3f(points[first], points[first + 1u].x);
        nearest = min(nearest, distance(place, color));
    }
    let tolerance = component.a.x;
    return fade(tolerance, tolerance + component.a.y + params.feather, nearest);
}

// Reads the values between the brush points, two in each. Must match `Picture::at`.
fn picture_strength(component: Component, position: vec2f) -> f32 {
    let last = component.a.xy - 1.0;
    let place = clamp(position * component.a.xy - 0.5, vec2f(0.0), last);
    let low = vec2u(place);
    let high = min(low + 1u, vec2u(last));
    let part = place - vec2f(low);
    let top = mix(
        picture_value(component, low.x, low.y),
        picture_value(component, high.x, low.y),
        part.x,
    );
    let bottom = mix(
        picture_value(component, low.x, high.y),
        picture_value(component, high.x, high.y),
        part.x,
    );
    return mix(top, bottom, part.y);
}

fn picture_value(component: Component, x: u32, y: u32) -> f32 {
    let index = y * u32(component.a.x) + x;
    return points[component.first_piece + index / 2u][index % 2u];
}

// Paints the strokes one after another. Erasing only affects earlier strokes.
fn brush_strength(component: Component, position: vec2f) -> f32 {
    let feather = params.feather;
    var painted = 0.0;
    // Strongest piece of the current stroke, so that it is even along its path.
    var stroke = 0.0;
    for (var i = 0u; i < component.piece_count; i++) {
        let piece = pieces[component.first_piece + i];
        let outer = piece.radius * (1.0 + feather);
        let inner = piece.radius * piece.hardness * max(1.0 - feather, 0.0);
        if all(position >= piece.low - outer) && all(position <= piece.high + outer) {
            if piece.has_factors != 0u {
                stroke = max(stroke, pressed_strength(piece, inner, outer, position));
            } else {
                stroke = max(stroke, fade(inner, outer, distance_to_path(piece, position)));
            }
        }
        if piece.ends_stroke != 0u {
            let amount = stroke * piece.strength;
            if piece.change == 1u {
                painted = painted * (1.0 - amount);
            } else if piece.change == 2u {
                painted = painted + (1.0 - painted) * amount;
            } else {
                painted = max(painted, amount);
            }
            stroke = 0.0;
        }
    }
    return painted;
}

// Strength of a piece whose radius and strength change along the path. `inner` and `outer` belong to
// the full radius. The points are checked as well, because a large one can reach further than the
// closest part of the path.
fn pressed_strength(piece: Piece, inner: f32, outer: f32, position: vec2f) -> f32 {
    let last = piece.point_count - 1u;
    var strongest = 0.0;
    for (var i = 0u; i <= last; i++) {
        let next = min(i + 1u, last);
        let start = points[piece.first_point + i];
        let path = points[piece.first_point + next] - start;
        let from_factors = points[piece.first_point + piece.point_count + i];
        let to_factors = points[piece.first_point + piece.point_count + next];
        let offset = position - start;
        let length_squared = dot(path, path);
        var along = 0.0;
        if length_squared > 0.0 {
            along = clamp(dot(offset, path) / length_squared, 0.0, 1.0);
        }
        let between = from_factors + (to_factors - from_factors) * along;
        let on_path = fade(inner * between.x, outer * between.x, length(offset - along * path));
        let at_start = fade(inner * from_factors.x, outer * from_factors.x, length(offset));
        strongest = max(strongest, max(on_path * between.y, at_start * from_factors.y));
    }
    return strongest;
}

fn distance_to_path(piece: Piece, position: vec2f) -> f32 {
    let last = piece.point_count - 1u;
    var closest_squared = 3.4e38;
    for (var i = 0u; i < max(last, 1u); i++) {
        let start = points[piece.first_point + i];
        let end = points[piece.first_point + min(i + 1u, last)];
        let path = end - start;
        let offset = position - start;
        let length_squared = dot(path, path);
        var along = 0.0;
        if length_squared > 0.0 {
            along = clamp(dot(offset, path) / length_squared, 0.0, 1.0);
        }
        let away = offset - along * path;
        closest_squared = min(closest_squared, dot(away, away));
    }
    return sqrt(closest_squared);
}

// 1.0 up to `start`, 0.0 beyond `end`, with a smooth transition between.
fn fade(start: f32, end: f32, value: f32) -> f32 {
    if value <= start {
        return 1.0;
    }
    if value >= end {
        return 0.0;
    }
    let t = (value - start) / (end - start);
    return 1.0 - t * t * (3.0 - 2.0 * t);
}

// ---- Blend modes ----

fn blend(below_light: vec3f, above_light: vec3f) -> vec3f {
    if params.blend_mode == 0u {
        return above_light;
    }
    let below = encode(max(to_wide(below_light), vec3f(0.0)));
    let above = encode(max(to_wide(above_light), vec3f(0.0)));
    return from_wide(decode(max(blend_encoded(below, above), vec3f(0.0))));
}

// Numbers are assigned in `blend_mode_code` in gpu/params.rs.
fn blend_encoded(below: vec3f, above: vec3f) -> vec3f {
    // The brightest result of modes that keep the luminosity.
    let limit = max(1.0, max(highest(below), highest(above)));
    switch params.blend_mode {
        case 1u: { return below * above; }
        case 2u: { return screen(below, above); }
        case 3u: { return hard_light(above, below); } // overlay
        case 4u: { return soft_light(below, above); }
        case 5u: { return hard_light(below, above); }
        case 6u: { return set_luminosity(above, luminosity(below), limit); } // color
        case 7u: { return set_luminosity(below, luminosity(above), limit); } // luminosity
        case 8u: { // hue
            let color = set_saturation(above, saturation(below));
            return set_luminosity(color, luminosity(below), limit);
        }
        case 9u: { // saturation
            let color = set_saturation(below, saturation(above));
            return set_luminosity(color, luminosity(below), limit);
        }
        case 10u: { return abs(below - above); }
        case 11u: { return select(below, above, luminosity(above) > luminosity(below)); }
        case 12u: { return select(below, above, luminosity(above) < luminosity(below)); }
        default: { return above; }
    }
}

// Above white, the brighter value. The formula would get darker again.
fn screen(below: vec3f, above: vec3f) -> vec3f {
    let brighter = max(below, above);
    return select(below + above - below * above, brighter, brighter >= vec3f(1.0));
}

fn hard_light(below: vec3f, above: vec3f) -> vec3f {
    // The same at white, but not steeper above it.
    let lighter = screen(below, min(2.0 * above - 1.0, above));
    return select(lighter, below * 2.0 * above, above <= vec3f(0.5));
}

fn soft_light(below: vec3f, any_above: vec3f) -> vec3f {
    let above = min(any_above, vec3f(1.0));
    let darker = below - (1.0 - 2.0 * above) * below * (1.0 - below);
    let curve = select(
        sqrt(below),
        ((16.0 * below - 12.0) * below + 4.0) * below,
        below <= vec3f(0.25),
    );
    let lighter = below + (2.0 * above - 1.0) * (curve - below);
    let result = select(lighter, darker, above <= vec3f(0.5));
    // White does not change, and neither does brighter light.
    return select(result, below, below >= vec3f(1.0));
}

fn luminosity(color: vec3f) -> f32 {
    return dot(color, vec3f(0.3, 0.59, 0.11));
}

fn lowest(color: vec3f) -> f32 {
    return min(color.r, min(color.g, color.b));
}

fn highest(color: vec3f) -> f32 {
    return max(color.r, max(color.g, color.b));
}

fn saturation(color: vec3f) -> f32 {
    return highest(color) - lowest(color);
}

fn set_saturation(color: vec3f, wanted: f32) -> vec3f {
    let low = lowest(color);
    let high = highest(color);
    if high <= low {
        return vec3f(0.0);
    }
    return (color - low) * wanted / (high - low);
}

fn set_luminosity(color: vec3f, wanted: f32, limit: f32) -> vec3f {
    let moved = color + (wanted - luminosity(color));
    let low = lowest(moved);
    let high = highest(moved);
    if low < 0.0 {
        return wanted + (moved - wanted) * wanted / (wanted - low);
    }
    if high > limit {
        return wanted + (moved - wanted) * (limit - wanted) / (high - wanted);
    }
    return moved;
}
