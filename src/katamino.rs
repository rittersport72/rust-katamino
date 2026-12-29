use graphics::{clear, rectangle};
use opengl_graphics::{GlGraphics, OpenGL};
use piston::input::{RenderArgs, UpdateArgs};

// Window dimensions
pub const CELL_SIZE: u32 = 60;
pub const GRID_X_COUNT: u32 = 12;
pub const GRID_Y_COUNT: u32 = 5;

const BACKGROUND_COLOR: [f32; 4] = [0.1, 0.1, 0.1, 1.0]; // black

pub struct Application {
    gl: GlGraphics,
    grid: [[bool; GRID_X_COUNT as usize]; GRID_Y_COUNT as usize],
}

impl Application {
    pub fn new() -> Self {
        let opengl = OpenGL::V3_2;
        let mut app = Application {
            gl: GlGraphics::new(opengl),
            grid: [[false; GRID_X_COUNT as usize]; GRID_Y_COUNT as usize],
        };
        app
    }

    pub fn render(&mut self, args: &RenderArgs) {
        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen.
            clear(BACKGROUND_COLOR, gl);
        });
    }

    pub fn update(&mut self, args: &UpdateArgs) {}
}
