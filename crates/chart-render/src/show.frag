#version 300 es
// Used by webgl2.rs to copy the hidden picture to the canvas.
precision highp float;

uniform sampler2D picture;

out vec4 pixel;

void main() {
    // The hidden picture is upside down. Read the row that is as far from
    // the bottom as this pixel is from the top.
    ivec2 at = ivec2(gl_FragCoord.xy);
    at.y = textureSize(picture, 0).y - 1 - at.y;
    pixel = texelFetch(picture, at, 0);
}
