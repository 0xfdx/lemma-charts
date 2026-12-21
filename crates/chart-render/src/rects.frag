#version 300 es
// The WebGL2 form of the fragment part of rects.wgsl. Change both files together.
precision highp float;

in vec4 fill;

out vec4 pixel;

void main() {
    pixel = fill;
}
