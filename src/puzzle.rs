use crate::puzzle_word::PuzzleWord;

pub struct Puzzle {
    words: Vec<PuzzleWord>,
    intersections: Vec<Vec<usize>>,
}

impl Puzzle {
    pub fn new(words: Vec<PuzzleWord>) -> Puzzle {
        let mut puzzle = Puzzle {
            intersections: vec![vec![]; words.len()],
            words,
        };
        puzzle.init_intersections();
        puzzle
    }

    fn init_intersections(&mut self) {
        for (word1_index, word1) in self.words.iter().enumerate() {
            for (word2_index, word2) in self.words.iter().enumerate() {
                if word1_index > word2_index || word1.start.orientation == word2.start.orientation {
                    continue;
                }
                if let Some((row, column)) = word1.get_intersection(word2) {
                    let horizontal_intersection_index = column - word1.start.column;
                    let vertical_intersection_index = row - word2.start.row;
                    self.intersections[word1_index].push(horizontal_intersection_index);
                    self.intersections[word2_index].push(vertical_intersection_index)
                }
            }
        }
    }
}
