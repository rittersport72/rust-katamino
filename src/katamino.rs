use crate::pentomino::Pentomino;
use crate::types::PentoType;
use graphics::{clear, rectangle};
use opengl_graphics::{GlGraphics, OpenGL};
use piston::input::{RenderArgs, UpdateArgs};
use piston::{Button, MouseButton};

// Window dimensions
pub const CELL_SIZE: u32 = 60;
pub const GRID_X_COUNT: u32 = 12;
pub const GRID_Y_COUNT: u32 = 5;

const BACKGROUND_COLOR: [f32; 4] = [0.1, 0.1, 0.1, 1.0]; // black

pub struct Application {
    gl: GlGraphics,
    grid: [[PentoType; GRID_X_COUNT as usize]; GRID_Y_COUNT as usize],
    deck: Vec<Pentomino>,
    mouse_posit: Option<[usize; 2]>, // as grid cell
    selected: Option<Pentomino>,     // TODO make it &
}

impl Application {
    pub fn new() -> Self {
        let opengl = OpenGL::V3_2;
        let mut app = Application {
            gl: GlGraphics::new(opengl),
            grid: [[PentoType::E; GRID_X_COUNT as usize]; GRID_Y_COUNT as usize],
            deck: Vec::new(),
            mouse_posit: None,
            selected: None,
        };

        for element in PentoType::iterator() {
            let pentomino = Pentomino::new(*element);
            app.deck.push(pentomino);
        }
        app
    }

    pub fn render(&mut self, args: &RenderArgs) {
        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen.
            clear(BACKGROUND_COLOR, gl);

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

    pub fn mouse_pressed(&mut self, button: Button) {
        match button {
            Button::Mouse(MouseButton::Left) => println!("left pressed"),
            Button::Mouse(MouseButton::Middle) => println!("middle pressed"),
            Button::Mouse(MouseButton::Right) => println!("right pressed"),
            _ => (),
        }
    }
    pub fn mouse_scrolled(&mut self, scroll: [f64; 2]) {
        println!("scrolled: {:?}", scroll);

        // TODO make it &
        let pentomino = self.deck.get(0);
        if pentomino.is_some() {
            let pent = pentomino.unwrap();
            self.selected = Some(pent.clone());
        }
    }

    pub fn mouse_moved(&mut self, position: [f64; 2]) {
        let mut x = (position[0] / CELL_SIZE as f64).floor() as u32;
        let mut y = (position[1] / CELL_SIZE as f64).floor() as u32;

        // Check bounds
        if x >= GRID_X_COUNT {
            x = GRID_X_COUNT - 1;
        }
        if y >= GRID_Y_COUNT {
            y = GRID_Y_COUNT - 1;
        }

        self.mouse_posit = Some([x as usize, y as usize]);
        println!("mouse moved x{} y{}", x, y);
    }
}
