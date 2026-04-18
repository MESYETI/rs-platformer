extern crate glad_gl;

use std::ffi::c_void;
use glad_gl::gl;
use glad_gl::gl::GLuint;
use glad_gl::gl::GLenum;

macro_rules! call {
	($statement:stmt) => {
		$statement;

		let mut error: GLenum = 0;

		unsafe {
			error = gl::GetError();
		}

		if error != gl::NO_ERROR {
			Renderer::error_string(gl::GetError(), file!(), line!());
		}
	}
}

pub struct Colour {
	r: u8,
	g: u8,
	b: u8,
	a: u8
}

impl Colour {
	pub fn new(r: u8, g: u8, b: u8, a: u8) -> Colour {
		return Colour {r: r, g: g, b: b, a: a};
	}

	pub fn as_floats(&self) -> [f32; 4] {
		return [
			(self.r as f32) / 255.0,
			(self.g as f32) / 255.0,
			(self.b as f32) / 255.0,
			(self.a as f32) / 255.0
		];
	}
}

pub struct Texture {
	name:   GLuint,
	width:  u32,
	height: u32
}

impl Texture {
	pub fn new(data: &[u8], width: u32, height: u32, channels: u32) -> Texture {
		let mut tex: GLuint = 0;

		unsafe {
			call!(gl::GenTextures(1, &mut tex));
			call!(gl::BindTexture(gl::TEXTURE_2D, tex));
			call!(gl::TexImage2D(
				gl::TEXTURE_2D, 0, channels as i32, width as i32, height as i32, 0,
				if channels == 3 {gl::RGB} else {gl::RGBA}, gl::UNSIGNED_BYTE,
				data.as_ptr() as *const c_void
			));
			call!(gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32));
			call!(gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32));
			call!(gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S,     gl::REPEAT as i32));
			call!(gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T,     gl::REPEAT as i32));

			call!(gl::BindTexture(gl::TEXTURE_2D, 0));
		}

		return Texture {name: tex, width: width, height: height};
	}
}

pub struct Renderer {
	textures: Vec<Texture>,
	viewWidth: u32,
	viewHeight: u32
}

impl Renderer {
	pub fn new() -> Renderer {
		return Renderer {textures: Vec::new(), viewWidth: 640, viewHeight: 480};
	}

	pub fn error_string(error: GLenum, file: &str, line: u32) {
		let errorStr = match error {
			gl::INVALID_ENUM      => "Invalid enum",
			gl::INVALID_VALUE     => "Invalid value",
			gl::INVALID_OPERATION => "Invalid operation",
			gl::STACK_OVERFLOW    => "Stack overflow",
			gl::STACK_UNDERFLOW   => "Stack underflow",
			gl::OUT_OF_MEMORY     => "Out of memory",
			_                     => "???"
		};

		panic!("{}:{}: OpenGL error: {}", file, line, errorStr);
	}

	pub fn begin(&mut self) {
		unsafe {
			call!(gl::Disable(gl::DEPTH_TEST));
			call!(gl::Disable(gl::CULL_FACE));
			call!(gl::MatrixMode(gl::MODELVIEW));
			call!(gl::LoadIdentity());
			call!(gl::MatrixMode(gl::PROJECTION));
			call!(gl::LoadIdentity());
			call!(gl::Ortho(
				0.0, self.viewWidth as f64, self.viewHeight as f64, 0.0, -1.0, 1.0
			));
		}
	}

	pub fn clear(&mut self, colour: Colour) {
		let values = colour.as_floats();

		unsafe {
			call!(gl::ClearColor(values[0], values[1], values[2], values[3]));
			call!(gl::Clear(gl::COLOR_BUFFER_BIT));
		}
	}

	pub fn update_view_size(&mut self, viewWidth: u32, viewHeight: u32) {
		self.viewWidth  = viewWidth;
		self.viewHeight = viewHeight;
	}
}
