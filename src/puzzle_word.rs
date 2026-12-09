use std::fmt::Display;

use crate::{coordinate::Coordinate, puzzle_square::PuzzleLetter};

pub struct PuzzleWord {
    pub start: Coordinate,
    pub letters: Vec<PuzzleLetter>,
}

impl Display for PuzzleWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: ", self.start)?;
        for letter in &self.letters {
            write!(f, "{letter}")?;
        }
        Ok(())
    }
}
