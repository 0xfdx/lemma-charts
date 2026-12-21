#version 300 es
// The WebGL2 form of the vertex part of rects.wgsl. Change both files together.
//
// Every rectangle is the same four-corner shape, stamped once per rectangle
// with its own position, size and color.
precision highp float;

// Size of the drawing area in pixels.
uniform vec2 size;

layout(location = 0) in vec4 rect;
layout(location = 1) in vec4 color;

out vec4 fill;

// Web colors are stored in a curved form. The hidden picture this is drawn
// into wants the straight form. See webgl2.rs.
vec3 web_to_linear(vec3 c) {
    vec3 low = c / 12.92;
    vec3 high = pow((c + vec3(0.055)) / 1.055, vec3(2.4));
    return mix(high, low, lessThanEqual(c, vec3(0.04045)));
}

void main() {
    // The four corners: (0,0), (1,0), (0,1), (1,1).
    vec2 corner = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1));
    vec2 pixel = rect.xy + corner * rect.zw;
    // Pixels have (0,0) at the top left. The graphics card wants -1..1 with up as positive.
    gl_Position = vec4(
        pixel.x / size.x * 2.0 - 1.0,
        1.0 - pixel.y / size.y * 2.0,
        0.0,
        1.0
    );
    // Turn the picture upside down. It is turned back when it is copied to
    // the canvas. The reason is at the top of webgl2.rs.
    gl_Position.y = -gl_Position.y;
    fill = vec4(web_to_linear(color.rgb), color.a);
}
