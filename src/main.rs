mod katamino;
mod pentomino;
mod transpose;
mod types;

use glutin_window::GlutinWindow as Window;
use opengl_graphics::OpenGL;
use piston::event_loop::{EventSettings, Events};
use piston::input::mouse::MouseCursorEvent;
use piston::input::{Button, MouseButton, RenderEvent, UpdateEvent};
use piston::window::WindowSettings;
use piston::{MouseScrollEvent, PressEvent, ReleaseEvent};

use crate::pentomino::Pentomino;
use crate::types::*;

fn main() {
    let mut vec = Vec::new();

    for element in PentoType::iterator3x3() {
        let pentomino = Pentomino::new(*element);
        vec.push(pentomino);
    }

    for element in PentoType::iterator4x4() {
        let pentomino = Pentomino::new(*element);
        vec.push(pentomino);
    }

    let pentomino = Pentomino::new(PentoType::T);
    vec.push(pentomino);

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
            match e.press_args().unwrap() {
                Button::Mouse(MouseButton::Left) => println!("left pressed"),
                Button::Mouse(MouseButton::Middle) => println!("middle pressed"),
                Button::Mouse(MouseButton::Right) => println!("right pressed"),
                _ => (),
            }
        }
        if e.release_args().is_some() {
            match e.release_args().unwrap() {
                Button::Mouse(MouseButton::Left) => println!("left released"),
                Button::Mouse(MouseButton::Middle) => println!("middle released"),
                Button::Mouse(MouseButton::Right) => println!("right released"),
                _ => (),
            }
        }
        if let Some(scroll) = e.mouse_scroll_args() {
            println!("scrolled: {:?}", scroll);
        }
        if let Some(position) = e.mouse_cursor_args() {
            println!("pos: {:?}", position);
        }
    }
}
