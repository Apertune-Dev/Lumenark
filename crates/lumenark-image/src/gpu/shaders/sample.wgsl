// Copies the visible part of the photo at output size, in linear light.
// Must match `sample` in cpu/mod.rs.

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
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var tiles: texture_2d_array<f32>;
@group(0) @binding(2) var output: texture_storage_2d<rgba16float, write>;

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
    let position = params.origin + pixel.x * params.across + pixel.y * params.down;
    let texel = position * params.level_scale - 0.5;
    let first = floor(texel);
    let weight = texel - first;
    let corner = vec2i(first);

    let top = mix(load(corner), load(corner + vec2i(1, 0)), weight.x);
    let bottom = mix(load(corner + vec2i(0, 1)), load(corner + vec2i(1, 1)), weight.x);
    textureStore(output, id.xy, mix(top, bottom, weight.y));
}
