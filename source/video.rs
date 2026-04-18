extern crate sdl2;
extern crate glad_gl;

use sdl2::video::GLProfile;
use glad_gl::gl;
use crate::render::Renderer;

pub struct Video {
	pub sdlCtx:   sdl2::Sdl,
	pub video:    sdl2::VideoSubsystem,
	pub window:   sdl2::video::Window,
	pub glCtx:    sdl2::video::GLContext,
	pub renderer: Renderer
}

impl Video {
	pub fn new() -> Video {
		let sdlCtx = sdl2::init().unwrap();
		let video  = sdlCtx.video().unwrap();

		let glAttr = video.gl_attr();
		glAttr.set_context_profile(GLProfile::Compatibility);
		glAttr.set_context_version(1, 5);

		let window = video.window("Platformer", 640, 480).opengl().build().unwrap();
		let glCtx  = window.gl_create_context().unwrap();
		gl::load(|name| video.gl_get_proc_address(name) as *const _);

		debug_assert_eq!(glAttr.context_profile(), GLProfile::Compatibility);
		debug_assert_eq!(glAttr.context_version(), (1, 5));

		let renderer = Renderer::new();

		return Video {sdlCtx, video, window, glCtx, renderer};
	}
}
