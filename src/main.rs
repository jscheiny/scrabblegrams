use crate::{dawg::Dawg, puzzle::Puzzle};

mod alphabet;
mod coordinate;
mod dawg;
mod letter_set;
mod puzzle;
mod puzzle_square;
mod puzzle_word;

fn main() {
    let dawg = Dawg::read("lexicon.txt").unwrap();
    println!("{}", dawg.nodes());
    Puzzle::read("puzzle2.txt").unwrap();
}
