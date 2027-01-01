mod katamino;
mod pentomino;
mod transpose;
mod types;

use glutin_window::GlutinWindow as Window;
use opengl_graphics::OpenGL;
use piston::event_loop::{EventSettings, Events};
use piston::input::mouse::MouseCursorEvent;
use piston::input::{RenderEvent, UpdateEvent};
use piston::window::WindowSettings;
use piston::{MouseScrollEvent, PressEvent};

fn main() {
    // Change this to OpenGL::V2_1 if not working.
    let opengl = OpenGL::V3_2;

    // Create a Glutin window.
    let mut window: Window = WindowSettings::new(
        "katamino",
        [
            katamino::GRID_X_COUNT * katamino::CELL_SIZE,
            katamino::GRID_Y_COUNT * katamino::CELL_SIZE,
        ],
    )
    .graphics_api(opengl)
    .exit_on_esc(true)
    .build()
    .unwrap();

    // Create a new game and run it.
    let mut app = katamino::Application::new();

    let mut events = Events::new(EventSettings::new());
    while let Some(e) = events.next(&mut window) {
        if let Some(args) = e.render_args() {
            app.render(&args);
        }
        if let Some(args) = e.update_args() {
            app.update(&args);
        }
        if e.press_args().is_some() {
            app.mouse_pressed(e.press_args().unwrap());
        }
        if let Some(scroll) = e.mouse_scroll_args() {
            app.mouse_scrolled(scroll);
        }
        if let Some(position) = e.mouse_cursor_args() {
            app.mouse_moved(position);
        }
    }
}
