#![allow(unused)]
#![allow(bad_style)]

extern crate sdl2;
extern crate glad_gl;

mod video;
use crate::video::Video;

mod render;

use std::ffi::c_void;

use glad_gl::gl;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use crate::render::Colour;
use crate::render::Rect;

fn main() {
	let mut video = Video::new();

	unsafe {
		gl::Ortho(-1.0, 1.0, -1.0, 1.0, -1.0, 1.0);
	}

	let mut eventPump = video.sdlCtx.event_pump().unwrap();
	let mut running   = true;

	while (running) {
		video.renderer.clear(Colour::new(0, 0, 0, 255));
		video.renderer.fill_rect(
			Rect::new(10, 10, 100, 100), Colour::new(255, 255, 255, 255)
		);

		video.window.gl_swap_window();

		for event in eventPump.poll_iter() {
			match event {
				Event::Quit {..} => {
					running = false;
				},
				_ => {}
			}
		}
	}

	std::thread::sleep(std::time::Duration::new(0, 1_000_000_000u32 / 60));
}
