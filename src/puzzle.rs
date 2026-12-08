use std::{
    error::Error,
    fs::File,
    io::{BufReader, prelude::*},
};

use itertools::Itertools;

use crate::puzzle_square::{PuzzleLetter, PuzzleSquare};

pub struct Puzzle {
    grid: Vec<Vec<PuzzleSquare>>,
}

impl Puzzle {
    pub fn read(path: &str) -> Result<Puzzle, Box<dyn Error>> {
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

        for row in &grid {
            for square in row {
                print!("{square}");
            }
            println!();
        }

        println!();
        parse_words(&grid);

        Ok(Puzzle { grid })
    }
}

fn parse_words(grid: &Vec<Vec<PuzzleSquare>>) {
    let mut result: Vec<Vec<PuzzleLetter>> = vec![];
    for row in grid {
        parse_words_itr(&mut row.iter().cloned(), &mut result);
    }

    for column_index in 0..grid[0].len() {
        let mut column = grid.iter().map(|row| row[column_index]);
        parse_words_itr(&mut column, &mut result);
    }

    for r in result {
        for letter in r {
            print!("{letter}");
        }
        println!();
    }
}

fn parse_words_itr(
    iter: &mut impl Iterator<Item = PuzzleSquare>,
    result: &mut Vec<Vec<PuzzleLetter>>,
) {
    let mut item = iter.next();
    if item.is_none() {
        return;
    }

    while let Some(current) = item
        && matches!(current, PuzzleSquare::Empty)
    {
        item = iter.next();
    }

    let mut word = vec![];
    while let Some(PuzzleSquare::Letter(letter)) = item {
        word.push(letter);
        item = iter.next();
    }

    if word.len() > 1 {
        result.push(word);
    }

    parse_words_itr(iter, result);
}
