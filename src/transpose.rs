use crate::types::PentoType;


// Rotate the passed matrix counterclockwise
pub fn rotate_positive<const C: usize, const R: usize>(
    piece: &[[PentoType; C]; R],
) -> [[PentoType; R]; C] {
    std::array::from_fn(|out_r| std::array::from_fn(|out_c| piece[out_c][C - 1 - out_r]))
}

// Reflect the passed matrix horizontally
pub fn reflect_horizontal<const R: usize, const C: usize>(
    piece: &[[PentoType; C]; R],
) -> [[PentoType; C]; R] {
    std::array::from_fn(|r| std::array::from_fn(|c| piece[r][C - 1 - c]))
}

// Reflect the passed matrix vertically
pub fn reflect_vertical<const R: usize, const C: usize>(
    piece: &[[PentoType; C]; R],
) -> [[PentoType; C]; R] {
    std::array::from_fn(|r| piece[R - 1 - r])
}

pub fn pretty_print_piece<const R: usize, const C: usize>(piece: &[[PentoType; C]; R]) {
    piece.iter().for_each(|row| {
        println!(
            "{}",
            row.iter()
                .map(|cell| cell.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        );
    });
}
