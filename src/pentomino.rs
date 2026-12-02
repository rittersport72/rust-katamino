use crate::pentomino::Piece::{Piece3x3, Piece4x4, Piece5x1};
use crate::types::*;
use crate::transpose::rotate_positive;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Piece {
    Piece3x3([[PentoType; 3]; 3]),
    Piece4x4([[PentoType; 4]; 4]),
    Piece5x1([[PentoType; 5]; 1]),
}

#[derive(Debug, Clone)]
pub struct Pentomino {
    forms: Vec<Piece>,
    pento: PentoType,
    color: [f32; 4],
}

impl Pentomino {
    pub fn new(pento: PentoType) -> Self {
        Pentomino {
            forms: Self::create_forms(pento),
            pento,
            color: Self::create_color(pento),
        }
    }

    pub fn create_forms(pento: PentoType) -> Vec<Piece> {
        let mut hs = Vec::new();

        // Start from the base shape for `pento`
        match pento {
            PentoType::F => hs.push(Piece3x3(PENTOMINO_F)),
            PentoType::I => hs.push(Piece5x1(PENTOMINO_I)),
            PentoType::L => hs.push(Piece4x4(PENTOMINO_L)),
            PentoType::N => hs.push(Piece4x4(PENTOMINO_N)),
            PentoType::P => hs.push(Piece3x3(PENTOMINO_P)),
            PentoType::T => hs.push(Piece3x3(PENTOMINO_T)),
            PentoType::U => hs.push(Piece3x3(PENTOMINO_U)),
            PentoType::V => hs.push(Piece3x3(PENTOMINO_V)),
            PentoType::W => hs.push(Piece3x3(PENTOMINO_W)),
            PentoType::X => hs.push(Piece3x3(PENTOMINO_X)),
            PentoType::Y => hs.push(Piece4x4(PENTOMINO_Y)),
            PentoType::Z => hs.push(Piece3x3(PENTOMINO_Z)),
            _ => hs.push(Piece3x3(PENTOMINO_P)),
        }

        hs
    }

    fn create_color(pento: PentoType) -> [f32; 4] {
        match pento {
            PentoType::N | PentoType::Y => DARK_GREY_COLOR,
            PentoType::V | PentoType::W => BROWN_COLOR,
            PentoType::F | PentoType::Z => DARK_BROWN_COLOR,
            PentoType::L | PentoType::P => RED_BROWN_COLOR,
            PentoType::T | PentoType::U => OCHRE_COLOR,
            _ => GREY_COLOR,
        }
    }
}
