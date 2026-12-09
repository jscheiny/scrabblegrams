use crate::puzzle_word::PuzzleWord;

pub struct Puzzle {
    horizontal_intersections: Vec<Vec<usize>>,
    horizontal_words: Vec<PuzzleWord>,
    vertical_intersections: Vec<Vec<usize>>,
    vertical_words: Vec<PuzzleWord>,
}

impl Puzzle {
    pub fn new(horizontal_words: Vec<PuzzleWord>, vertical_words: Vec<PuzzleWord>) -> Puzzle {
        let mut puzzle = Puzzle {
            horizontal_intersections: vec![vec![]; horizontal_words.len()],
            horizontal_words,
            vertical_intersections: vec![vec![]; vertical_words.len()],
            vertical_words,
        };
        puzzle.init_intersections();
        puzzle
    }

    fn init_intersections(&mut self) {
        for (horizontal_word_index, horizontal_word) in self.horizontal_words.iter().enumerate() {
            for (vertical_word_index, vertical_word) in self.vertical_words.iter().enumerate() {
                if let Some((row, column)) = horizontal_word.get_intersection(vertical_word) {
                    let horizontal_intersection_index = column - horizontal_word.start.column;
                    let vertical_intersection_index = row - vertical_word.start.row;
                    self.horizontal_intersections[horizontal_word_index]
                        .push(horizontal_intersection_index);
                    self.vertical_intersections[vertical_word_index]
                        .push(vertical_intersection_index)
                }
            }
        }
    }
}
