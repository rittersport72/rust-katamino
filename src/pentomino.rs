use crate::pentomino::Piece::*;
use crate::transpose::{reflect_horizontal, rotate_positive};
use crate::types::*;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Piece {
    Piece3x3([[PentoType; 3]; 3]),
    Piece4x4([[PentoType; 4]; 4]),
    Piece5x1([[PentoType; 5]; 1]),
}

#[derive(Debug, Clone, PartialEq)]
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

    fn create_forms(pento: PentoType) -> Vec<Piece> {
        let mut vec = Vec::new();

        // Add and all forms
        match pento {
            PentoType::F => Self::add_rotations(&mut vec, PENTOMINO_F, Piece3x3),
            PentoType::I => vec.push(Piece5x1(PENTOMINO_I)),
            PentoType::L => Self::add_rotations(&mut vec, PENTOMINO_L, Piece4x4),
            PentoType::N => Self::add_rotations(&mut vec, PENTOMINO_N, Piece4x4),
            PentoType::P => Self::add_rotations(&mut vec, PENTOMINO_P, Piece3x3),
            PentoType::T => Self::add_rotations(&mut vec, PENTOMINO_T, Piece3x3),
            PentoType::U => Self::add_rotations(&mut vec, PENTOMINO_U, Piece3x3),
            PentoType::V => Self::add_rotations(&mut vec, PENTOMINO_V, Piece3x3),
            PentoType::W => Self::add_rotations(&mut vec, PENTOMINO_W, Piece3x3),
            PentoType::X => Self::add_rotations(&mut vec, PENTOMINO_X, Piece3x3),
            PentoType::Y => Self::add_rotations(&mut vec, PENTOMINO_Y, Piece4x4),
            PentoType::Z => Self::add_rotations(&mut vec, PENTOMINO_Z, Piece3x3),
            PentoType::E => (),
        }

        vec
    }
    fn add_rotations<const N: usize>(
        vec: &mut Vec<Piece>,
        base: [[PentoType; N]; N],
        wrap: fn([[PentoType; N]; N]) -> Piece,
    ) {
        let mut current = base;

        // front side
        for _ in 0..4 {
            let form = wrap(current);
            if !vec.contains(&form) {
                vec.push(form);
            }
            current = rotate_positive(&current);
        }

        // flip side
        current = reflect_horizontal(&base);

        // back side
        for _ in 0..4 {
            let form = wrap(current);
            if !vec.contains(&form) {
                vec.push(form);
            }
            current = rotate_positive(&current);
        }
    }

    fn create_color(pento: PentoType) -> [f32; 4] {
        match pento {
            PentoType::N | PentoType::Y => DARK_GREY_COLOR,
            PentoType::V | PentoType::W => BROWN_COLOR,
            PentoType::F | PentoType::Z => DARK_BROWN_COLOR,
            PentoType::L | PentoType::P => RED_BROWN_COLOR,
            PentoType::T | PentoType::U => OCHRE_COLOR,
            PentoType::I | PentoType::X => WHITE_COLOR,
            PentoType::E => GREY_COLOR,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_rotations_x() {
        let mut vec = Vec::new();
        Pentomino::add_rotations(&mut vec, PENTOMINO_X, Piece3x3);

        assert_eq!(vec.len(), 1);
        assert_eq!(*vec.get(0).unwrap(), Piece3x3(PENTOMINO_X));
    }

    #[test]
    fn check_rotations_t() {
        let mut vec = Vec::new();
        Pentomino::add_rotations(&mut vec, PENTOMINO_T, Piece3x3);

        assert_eq!(vec.len(), 4);

        let mut expected = PENTOMINO_T;
        for piece in &vec {
            assert_eq!(*piece, Piece3x3(expected));
            expected = rotate_positive(&expected);
        }
    }

    #[test]
    fn check_rotations_p() {
        let mut vec = Vec::new();
        Pentomino::add_rotations(&mut vec, PENTOMINO_P, Piece3x3);

        assert_eq!(vec.len(), 8);

        let mut expected = PENTOMINO_P;
        for piece in vec.iter().take(4) {
            assert_eq!(*piece, Piece3x3(expected));
            expected = rotate_positive(&expected);
        }

        let mut expected = reflect_horizontal(&PENTOMINO_P);
        for piece in vec.iter().skip(4) {
            assert_eq!(*piece, Piece3x3(expected));
            expected = rotate_positive(&expected);
        }
    }
}
