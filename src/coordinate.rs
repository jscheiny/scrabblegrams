use std::fmt::Display;

#[derive(Clone, Copy)]
pub struct Coordinate {
    pub row: usize,
    pub column: usize,
    pub orientation: Orientation,
}

#[derive(Clone, Copy)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

impl Coordinate {
    pub fn next(self) -> Self {
        match self.orientation {
            Orientation::Horizontal => Coordinate {
                column: self.column + 1,
                ..self
            },
            Orientation::Vertical => Coordinate {
                row: self.row + 1,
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
