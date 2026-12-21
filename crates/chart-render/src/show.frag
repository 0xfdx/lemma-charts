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
    vec4 straight = texelFetch(picture, at, 0);
    // The hidden picture gives colors in straight form. The canvas wants the
    // curved web form. These are the numbers the WebGL2 part of wgpu used,
    // so the picture stays the same as it was with wgpu.
    vec3 low = 12.92 * straight.rgb;
    vec3 high = 1.055 * pow(straight.rgb, vec3(0.41666)) - 0.055;
    pixel = vec4(mix(low, high, greaterThan(straight.rgb, vec3(0.0031308))), straight.a);
}
