// Draws one mipmap level by averaging blocks of 2x2 pixels of the level above.
// Must match `halve` in source.rs.

@group(0) @binding(0) var larger: texture_2d<f32>;

@vertex
fn vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    // One triangle that covers the whole target.
    let corner = vec2f(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4f(corner * 2.0 - 1.0, 0.0, 1.0);
}

fn load(position: vec2u) -> vec4f {
    let color = textureLoad(larger, position, 0);
    return vec4f(decode(color.rgb), color.a);
}

@fragment
fn fragment(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let first = vec2u(position.xy) * 2u;
    let last = min(first + 1u, textureDimensions(larger) - 1u);
    let average = (load(first)
        + load(vec2u(last.x, first.y))
        + load(vec2u(first.x, last.y))
        + load(last)) / 4.0;
    return vec4f(encode(average.rgb), average.a);
}
