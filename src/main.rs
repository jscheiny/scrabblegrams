use crate::{dawg::Dawg, puzzle_parser::read_puzzle};

mod alphabet;
mod coordinate;
mod dawg;
mod letter_set;
mod puzzle;
mod puzzle_parser;
mod puzzle_square;
mod puzzle_word;

fn main() {
    let dawg = Dawg::read("lexicon.txt").unwrap();
    println!("{}", dawg.nodes());
    read_puzzle("puzzle2.txt").unwrap();
}
