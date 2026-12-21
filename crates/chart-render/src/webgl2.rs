//! Draws a scene into a canvas with WebGL2. Only built for the browser.
//!
//! This is the path for browsers that have no WebGPU. It is written by hand
//! with the browser's own WebGL2 calls. The WebGL2 part of `wgpu` can draw
//! anything, so it is very big: it was more than half of the file a browser
//! had to download. A chart only draws filled rectangles, so a few calls are
//! enough.
//!
//! The picture is the same as the one from [`crate::Renderer`]: the area is
//! cleared with the background color, then one draw call stamps every
//! rectangle. The shader files `rects.vert` and `rects.frag` say the same as
//! `rects.wgsl`. Change them together.
//!
//! A frame is not drawn straight into the canvas. It is drawn into a hidden
//! picture first and then copied to the canvas. The WebGL2 part of `wgpu`
//! worked this way, and a chart must look the same as it did with `wgpu`.
//! The hidden picture differs from the canvas in two ways:
//!
//! - It is upside down. WebGL2 counts pixel rows from the bottom, WebGPU from
//!   the top. When the edge of a rectangle lies exactly on the middle of a
//!   pixel, the graphics card must pick one of two rows. Drawn upside down,
//!   it picks the same row as WebGPU does.
//! - It keeps colors in straight form, and the canvas keeps them in the
//!   curved web form. So a see-through rectangle is mixed with what is under
//!   it in straight form. The WebGPU path mixes in the curved form, so
//!   see-through fills look a little weaker there. That difference between
//!   the two paths is older than this file.

use chart_core::{Rect, Scene};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlFramebuffer, WebGlProgram,
    WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

/// The program that draws the rectangles into the hidden picture.
const RECTS: [&str; 2] = [include_str!("rects.vert"), include_str!("rects.frag")];
/// The program that copies the hidden picture to the canvas.
const SHOW: [&str; 2] = [include_str!("show.vert"), include_str!("show.frag")];

/// One `Rect` is eight numbers of four bytes each: position and size, then color.
const RECT_BYTES: i32 = size_of::<Rect>() as i32;

/// The hidden picture a frame is drawn into before it is copied to the canvas.
struct Picture {
    pixels: WebGlTexture,
    /// What WebGL2 needs to draw into `pixels` and to copy from it.
    target: WebGlFramebuffer,
}

/// Draws scenes into one canvas with WebGL2.
pub struct CanvasRenderer {
    gl: Gl,
    /// Draws the rectangles into the hidden picture.
    draw: WebGlProgram,
    /// Copies the hidden picture to the canvas.
    show: WebGlProgram,
    /// Remembers how the bytes of `rects` are split into position, size and color.
    layout: WebGlVertexArrayObject,
    /// The rectangles of the frame, on the graphics card.
    rects: WebGlBuffer,
    /// Where the drawing program keeps the size of the drawing area.
    size: Option<WebGlUniformLocation>,
    /// How many rectangles fit in `rects` right now.
    capacity: usize,
    /// `None` if the graphics card could not make a picture of this size.
    picture: Option<Picture>,
    width: u32,
    height: u32,
}

impl CanvasRenderer {
    /// Set up drawing for `canvas`. `width` and `height` are in real pixels.
    /// The canvas must already have this size.
    pub fn new(canvas: &HtmlCanvasElement, width: u32, height: u32) -> Result<Self, String> {
        let (width, height) = (width.max(1), height.max(1));
        // The browser must not smooth the edges. The WebGPU path does not
        // smooth them either, and both paths must give the same picture.
        let options = js_sys::Object::new();
        js_sys::Reflect::set(&options, &"antialias".into(), &JsValue::FALSE)
            .map_err(|_| "could not set the WebGL2 options")?;
        let gl = canvas
            .get_context_with_context_options("webgl2", &options)
            .ok()
            .flatten()
            .and_then(|context| context.dyn_into::<Gl>().ok())
            .ok_or("this browser can not draw with WebGL2 into the canvas")?;

        let draw = link(&gl, RECTS)?;
        let show = link(&gl, SHOW)?;
        let size = gl.get_uniform_location(&draw, "size");

        let layout = gl
            .create_vertex_array()
            .ok_or("WebGL2 could not make a vertex array")?;
        let rects = gl.create_buffer().ok_or("WebGL2 could not make a buffer")?;
        let capacity = 4096;
        gl.bind_vertex_array(Some(&layout));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&rects));
        gl.buffer_data_with_i32(
            Gl::ARRAY_BUFFER,
            capacity as i32 * RECT_BYTES,
            Gl::DYNAMIC_DRAW,
        );
        // Input 0 is position and size. Input 1 is the color. Each is four
        // numbers, and each rectangle uses its own values (the "1" below).
        for (input, start) in [(0, 0), (1, RECT_BYTES / 2)] {
            gl.enable_vertex_attrib_array(input);
            gl.vertex_attrib_pointer_with_i32(input, 4, Gl::FLOAT, false, RECT_BYTES, start);
            gl.vertex_attrib_divisor(input, 1);
        }

        // A see-through rectangle is mixed with what is under it.
        gl.enable(Gl::BLEND);
        gl.blend_func_separate(
            Gl::SRC_ALPHA,
            Gl::ONE_MINUS_SRC_ALPHA,
            Gl::ONE,
            Gl::ONE_MINUS_SRC_ALPHA,
        );

        let picture = make_picture(&gl, width, height);
        if picture.is_none() {
            return Err("WebGL2 could not make a picture to draw into".into());
        }
        Ok(CanvasRenderer {
            gl,
            draw,
            show,
            layout,
            rects,
            size,
            capacity,
            picture,
            width,
            height,
        })
    }

    /// The drawing area changed size. Sizes are in real pixels. The page
    /// sets the size of the canvas itself before it calls this.
    pub fn resize(&mut self, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        if let Some(old) = self.picture.take() {
            self.gl.delete_framebuffer(Some(&old.target));
            self.gl.delete_texture(Some(&old.pixels));
        }
        self.picture = make_picture(&self.gl, width, height);
    }

    /// Draw `scene` and show it. Returns false if the caller should try
    /// this frame again.
    pub fn render(&mut self, scene: &Scene) -> bool {
        let gl = &self.gl;
        let Some(picture) = &self.picture else {
            // There is nothing to draw into, and trying again on every frame
            // would not help. So this says "done" and the chart waits for
            // the next change. The same goes for a lost graphics card below.
            return true;
        };
        if gl.is_context_lost() {
            return true;
        }
        let (width, height) = (self.width as i32, self.height as i32);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&picture.target));
        gl.viewport(0, 0, width, height);
        // The hidden picture keeps colors in straight form.
        let [red, green, blue, opacity] = scene.background;
        gl.clear_color(
            crate::web_to_linear(red) as f32,
            crate::web_to_linear(green) as f32,
            crate::web_to_linear(blue) as f32,
            opacity,
        );
        gl.clear(Gl::COLOR_BUFFER_BIT);

        let count = scene.rects.len();
        if count > 0 {
            gl.use_program(Some(&self.draw));
            gl.uniform2f(self.size.as_ref(), self.width as f32, self.height as f32);
            gl.bind_vertex_array(Some(&self.layout));
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.rects));
            if count > self.capacity {
                // Grow in big steps so this happens rarely.
                self.capacity = count.next_power_of_two();
                gl.buffer_data_with_i32(
                    Gl::ARRAY_BUFFER,
                    self.capacity as i32 * RECT_BYTES,
                    Gl::DYNAMIC_DRAW,
                );
            }
            gl.buffer_sub_data_with_i32_and_u8_array(
                Gl::ARRAY_BUFFER,
                0,
                bytemuck::cast_slice(&scene.rects),
            );
            // Four corners make one rectangle. It is stamped `count` times.
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, count as i32);
        }

        // Copy the hidden picture to the canvas: one big triangle that covers
        // the canvas, and for every pixel the program in `show.frag` reads
        // the hidden picture. Nothing is mixed here, so mixing is off.
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, width, height);
        gl.disable(Gl::BLEND);
        gl.use_program(Some(&self.show));
        gl.bind_vertex_array(None);
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&picture.pixels));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        gl.bind_texture(Gl::TEXTURE_2D, None);
        gl.enable(Gl::BLEND);
        true
    }
}

/// Make the hidden picture that frames are drawn into.
fn make_picture(gl: &Gl, width: u32, height: u32) -> Option<Picture> {
    let pixels = gl.create_texture()?;
    gl.bind_texture(Gl::TEXTURE_2D, Some(&pixels));
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::NEAREST as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::NEAREST as i32);
    // "SRGB8" means: the picture hands out and takes colors in straight form.
    gl.tex_storage_2d(
        Gl::TEXTURE_2D,
        1,
        Gl::SRGB8_ALPHA8,
        width as i32,
        height as i32,
    );
    let target = gl.create_framebuffer()?;
    gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&target));
    gl.framebuffer_texture_2d(
        Gl::FRAMEBUFFER,
        Gl::COLOR_ATTACHMENT0,
        Gl::TEXTURE_2D,
        Some(&pixels),
        0,
    );
    gl.bind_texture(Gl::TEXTURE_2D, None);
    let usable = gl.check_framebuffer_status(Gl::FRAMEBUFFER) == Gl::FRAMEBUFFER_COMPLETE;
    gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
    if usable {
        Some(Picture { pixels, target })
    } else {
        gl.delete_framebuffer(Some(&target));
        gl.delete_texture(Some(&pixels));
        None
    }
}

/// Build one program for the graphics card from its two shader texts.
fn link(gl: &Gl, [vertex, fragment]: [&str; 2]) -> Result<WebGlProgram, String> {
    let vertex = compile(gl, Gl::VERTEX_SHADER, vertex)?;
    let fragment = compile(gl, Gl::FRAGMENT_SHADER, fragment)?;
    let program = gl
        .create_program()
        .ok_or("WebGL2 could not make a drawing program")?;
    gl.attach_shader(&program, &vertex);
    gl.attach_shader(&program, &fragment);
    gl.link_program(&program);
    // The program keeps what it needs. The two parts can go.
    gl.delete_shader(Some(&vertex));
    gl.delete_shader(Some(&fragment));
    let linked = gl
        .get_program_parameter(&program, Gl::LINK_STATUS)
        .as_bool()
        .unwrap_or(false);
    if linked {
        Ok(program)
    } else {
        let why = gl.get_program_info_log(&program).unwrap_or_default();
        Err(format!("WebGL2 could not join the shaders: {why}"))
    }
}

/// Turn the text of one shader into something the graphics card can run.
fn compile(gl: &Gl, kind: u32, source: &str) -> Result<WebGlShader, String> {
    let shader = gl
        .create_shader(kind)
        .ok_or("WebGL2 could not make a shader")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    let compiled = gl
        .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false);
    if compiled {
        Ok(shader)
    } else {
        let why = gl.get_shader_info_log(&shader).unwrap_or_default();
        Err(format!("WebGL2 could not read a shader: {why}"))
    }
}
