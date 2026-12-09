use std::{
    error::Error,
    fs::File,
    io::{BufReader, prelude::*},
};

use itertools::Itertools;

use crate::{
    coordinate::{Coordinate, Orientation},
    puzzle::Puzzle,
    puzzle_square::PuzzleSquare,
    puzzle_word::PuzzleWord,
};

pub fn read_puzzle(path: &str) -> Result<Puzzle, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut grid = vec![];
    for line in reader.lines() {
        let mut row = vec![];
        for mut entry in &line?.chars().chunks(2) {
            let symbol = entry.next().unwrap();
            let letter = entry.next().unwrap();
            let square = PuzzleSquare::from(symbol, letter).unwrap();
            row.push(square);
        }
        grid.push(row);
    }

    let mut horizontal_words = vec![];
    for (row_index, row) in grid.iter().enumerate() {
        parse_words_itr(
            &mut row.iter().cloned(),
            &mut horizontal_words,
            Coordinate {
                row: row_index,
                column: 0,
                orientation: Orientation::Horizontal,
            },
        );
    }

    let mut vertical_words = vec![];
    for column_index in 0..grid[0].len() {
        let mut column = grid.iter().map(|row| row[column_index]);
        parse_words_itr(
            &mut column,
            &mut vertical_words,
            Coordinate {
                row: 0,
                column: column_index,
                orientation: Orientation::Vertical,
            },
        );
    }

    Ok(Puzzle {
        horizontal_words,
        vertical_words,
    })
}

fn parse_words_itr(
    iter: &mut impl Iterator<Item = PuzzleSquare>,
    words: &mut Vec<PuzzleWord>,
    mut coordinate: Coordinate,
) {
    let mut item = iter.next();
    if item.is_none() {
        return;
    }

    while let Some(current) = item
        && matches!(current, PuzzleSquare::Empty)
    {
        coordinate = coordinate.next();
        item = iter.next();
    }

    let start = coordinate;
    let mut letters = vec![];
    while let Some(PuzzleSquare::Letter(letter)) = item {
        letters.push(letter);
        coordinate = coordinate.next();
        item = iter.next();
    }

    if letters.len() > 1 {
        words.push(PuzzleWord { start, letters });
    }

    parse_words_itr(iter, words, coordinate);
}
