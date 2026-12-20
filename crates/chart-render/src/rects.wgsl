// Draws filled rectangles. Every rectangle is the same four-corner shape,
// stamped once per rectangle with its own position, size and color.

struct Globals {
    // Size of the drawing area in pixels.
    size: vec2<f32>,
    // 1.0 when the target stores colors in linear form and converts them itself.
    to_linear: f32,
    unused: f32,
};

@group(0) @binding(0) var<uniform> globals: Globals;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

// Web colors are stored in a curved form. Some targets want the straight form.
fn web_to_linear(c: vec3<f32>) -> vec3<f32> {
    let low = c / 12.92;
    let high = pow((c + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, c <= vec3<f32>(0.04045));
}

@vertex
fn vs(
    @builtin(vertex_index) index: u32,
    @location(0) rect: vec4<f32>,
    @location(1) color: vec4<f32>,
) -> VertexOut {
    // The four corners: (0,0), (1,0), (0,1), (1,1).
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u));
    let pixel = rect.xy + corner * rect.zw;

    var out: VertexOut;
    // Pixels have (0,0) at the top left. The graphics card wants -1..1 with up as positive.
    out.position = vec4<f32>(
        pixel.x / globals.size.x * 2.0 - 1.0,
        1.0 - pixel.y / globals.size.y * 2.0,
        0.0,
        1.0,
    );
    var rgb = color.rgb;
    if (globals.to_linear > 0.5) {
        rgb = web_to_linear(rgb);
    }
    out.color = vec4<f32>(rgb, color.a);
    return out;
}

@fragment
fn fs(in: VertexOut) -> @location(0) vec4<f32> {
    return in.color;
}
