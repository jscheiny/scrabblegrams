use std::fmt::Display;

use crate::{coordinate::Coordinate, puzzle_square::PuzzleLetter};

pub struct PuzzleWord {
    pub start: Coordinate,
    pub letters: Vec<PuzzleLetter>,
}

impl PuzzleWord {
    // Can assume when called that self is horizontal, and other is vertical
    pub fn get_intersection(&self, other: &PuzzleWord) -> Option<(usize, usize)> {
        let start = self.start;
        let end = self.get_end();
        let other_end = other.get_end();

        let intersects = other.start.column >= start.column
            && other_end.column < end.column
            && start.row >= other.start.row
            && start.row < other_end.row;

        if !intersects {
            return None;
        }

        let intersection_row = start.row;
        let intersection_column = other.start.column;

        Some((intersection_row, intersection_column))
    }

    fn get_end(&self) -> Coordinate {
        self.start.advance(self.letters.len())
    }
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
