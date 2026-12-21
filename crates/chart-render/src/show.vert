#version 300 es
// Used by webgl2.rs to copy the hidden picture to the canvas.
// One big triangle that covers the whole canvas.
void main() {
    vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
