mod pentomino;
mod transpose;
mod types;

use crate::pentomino::Pentomino;
use crate::transpose::{pretty_print_piece, reflect_horizontal, rotate_positive};
use crate::types::*;

fn main() {

    println!("T {:?}", PENTOMINO_P);
    let mut piece = PENTOMINO_P;
    pretty_print_piece(&piece);
    println!("rotate");
    piece = rotate_positive(&piece);
    pretty_print_piece(&piece);
    println!("rotate");
    piece = rotate_positive(&piece);
    pretty_print_piece(&piece);
    println!("rotate");
    piece = rotate_positive(&piece);
    pretty_print_piece(&piece);

    println!("reflect");
    piece = reflect_horizontal(&piece);
    pretty_print_piece(&piece);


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
}
