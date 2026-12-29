use crate::pentomino::Pentomino;
use crate::types::PentoType;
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
    grid: [[PentoType; GRID_X_COUNT as usize]; GRID_Y_COUNT as usize],
    deck: Vec<Pentomino>,
}

impl Application {
    pub fn new() -> Self {
        let opengl = OpenGL::V3_2;
        let mut app = Application {
            gl: GlGraphics::new(opengl),
            grid: [[PentoType::X; GRID_X_COUNT as usize]; GRID_Y_COUNT as usize],
            deck: Vec::new(),
        };

        for element in PentoType::iterator3x3() {
            let pentomino = Pentomino::new(*element);
            app.deck.push(pentomino);
        }

        for element in PentoType::iterator4x4() {
            let pentomino = Pentomino::new(*element);
            app.deck.push(pentomino);
        }

        let pentomino = Pentomino::new(PentoType::T);
        app.deck.push(pentomino);
        app
    }

    pub fn render(&mut self, args: &RenderArgs) {
        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen.
            //clear(BACKGROUND_COLOR, gl);

            // Iterate grid
            for y in 0..GRID_Y_COUNT as usize {
                for x in 0..GRID_X_COUNT as usize {
                    // Select color
                    let color = Pentomino::create_color(self.grid[y][x]);

                    // Draw cell
                    let rect = [
                        (x as u32 * CELL_SIZE) as f64,
                        (y as u32 * CELL_SIZE) as f64,
                        (CELL_SIZE - 1) as f64,
                        (CELL_SIZE - 1) as f64,
                    ];
                    rectangle(color, rect, c.transform, gl);
                }
            }
        });
    }

    pub fn update(&mut self, args: &UpdateArgs) {
        self.grid[1][5] = PentoType::P;
        self.grid[2][8] = PentoType::T;
        self.grid[3][10] = PentoType::Z;
    }
}
