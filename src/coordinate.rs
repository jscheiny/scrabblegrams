use std::fmt::Display;

#[derive(Clone, Copy)]
pub struct Coordinate {
    pub row: usize,
    pub column: usize,
    pub orientation: Orientation,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

impl Coordinate {
    pub fn next(self) -> Self {
        self.advance(1)
    }

    pub fn advance(self, amount: usize) -> Self {
        match self.orientation {
            Orientation::Horizontal => Coordinate {
                column: self.column + amount,
                ..self
            },
            Orientation::Vertical => Coordinate {
                row: self.row + amount,
                ..self
            },
        }
    }
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "({}, {}, {})",
            self.row,
            self.column,
            match self.orientation {
                Orientation::Horizontal => '>',
                Orientation::Vertical => 'v',
            }
        )
    }
}
