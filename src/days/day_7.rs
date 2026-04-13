use std::collections::HashMap;
use std::fmt;
use std::io;

use crate::utils::grid::{Grid, GridError};
use itertools::Itertools;
use thiserror::Error;

use crate::utils::FileLinesResult;

#[derive(Debug, Error)]
pub enum TachyonError {
    #[error("Error out of bounds: {0} {1}")]
    OutOfBounds(usize, usize),
    #[error("Error start tachyon cannot be here: {0} {1}")]
    StartTachyon(usize, usize),
    #[error("Grid Error: {0}")]
    GridError(#[from] GridError),
    #[error("Error while parsing grid: {0}")]
    ParseError(char),
    #[error("Error while reading file: {0}")]
    File(#[from] io::Error),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tachyon {
    Start,
    Empty,
    Splitter,
    Beam,
}

impl fmt::Display for Tachyon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tachyon::Start => write!(f, "S"),
            Tachyon::Empty => write!(f, "."),
            Tachyon::Splitter => write!(f, "^"),
            Tachyon::Beam => write!(f, "|"),
        }
    }
}

impl TryFrom<char> for Tachyon {
    type Error = TachyonError;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            'S' => Ok(Tachyon::Start),
            '.' => Ok(Tachyon::Empty),
            '^' => Ok(Tachyon::Splitter),
            '|' => Ok(Tachyon::Beam),
            _ => Err(TachyonError::ParseError(ch)),
        }
    }
}

fn load_grid_from_file(lines_result: FileLinesResult) -> Result<Grid<Tachyon>, TachyonError> {
    let mut rows: Vec<Vec<Tachyon>> = Vec::new();
    for line in lines_result?.map_while(Result::ok) {
        if line.trim().is_empty() {
            continue;
        }
        let mut row: Vec<Tachyon> = Vec::with_capacity(line.len());
        for ch in line.chars() {
            row.push(Tachyon::try_from(ch)?);
        }
        rows.push(row);
    }

    let grid = Grid::try_from(rows)?;
    Ok(grid)
}

pub fn part_1(lines_result: FileLinesResult) -> Result<usize, TachyonError> {
    let mut grid = load_grid_from_file(lines_result)?;
    let mut split_touched = 0;

    #[cfg(debug_assertions)]
    println!("Grid dimensions: {}x{}", grid.width(), grid.height());

    for row_pos in 1..grid.height() {
        println!("{grid}");

        let beam_positions = if row_pos == 1 {
            grid.line_positions(0, |t| t == &Tachyon::Start)
        } else {
            grid.line_positions(row_pos - 1, |t| t == &Tachyon::Beam)
        };

        #[cfg(debug_assertions)]
        println!(
            "Beam positions at row {}: {:?}",
            row_pos - 1,
            beam_positions
        );

        for col_pos in beam_positions {
            match grid.get(row_pos, col_pos) {
                Some(Tachyon::Empty) => {
                    grid.set(row_pos, col_pos, Tachyon::Beam)?;
                    #[cfg(debug_assertions)]
                    println!("Set beam at ({}, {})", row_pos, col_pos);
                }
                Some(Tachyon::Splitter) => {
                    grid.set(row_pos, col_pos - 1, Tachyon::Beam)?;
                    grid.set(row_pos, col_pos + 1, Tachyon::Beam)?;
                    split_touched += 1;
                    #[cfg(debug_assertions)]
                    println!(
                        "Set beams at ({row_pos}, {}) and ({row_pos}, {})",
                        col_pos - 1,
                        col_pos + 1
                    );
                }
                Some(Tachyon::Start) => return Err(TachyonError::StartTachyon(row_pos, col_pos)),
                Some(Tachyon::Beam) => {}
                None => return Err(TachyonError::OutOfBounds(row_pos, col_pos)),
            };
        }
    }
    Ok(split_touched)
}

pub fn part_2(lines_result: FileLinesResult) -> Result<usize, TachyonError> {
    let grid = load_grid_from_file(lines_result)?;
    println!("Grid dimensions: {}x{}", grid.width(), grid.height());
    let start = grid.line_positions(0, |tachyon| tachyon == &Tachyon::Start);

    let mut beams: HashMap<usize, usize> = HashMap::new();
    beams.insert(start[0], 1);

    for row_pos in 1..grid.height() {
        let splitters = grid
            .line_positions(row_pos, |tachyon| tachyon == &Tachyon::Splitter)
            .into_iter()
            .collect_vec();
        let mut new_beams: HashMap<usize, usize> = HashMap::new();

        for (&col, &count) in beams.iter() {
            if splitters.contains(&col) {
                if col > 0 {
                    *new_beams.entry(col - 1).or_default() += count;
                }
                if col < grid.width() - 1 {
                    *new_beams.entry(col + 1).or_default() += count;
                }
            } else {
                *new_beams.entry(col).or_default() += count;
            }
        }

        beams = new_beams;
    }

    Ok(beams.iter().map(|beam| beam.1).sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::read_lines;

    #[test]
    fn test_day_7_part_1() {
        assert_eq!(part_1(read_lines("public/test_7")).unwrap(), 21);
    }

    #[test]
    fn test_day_7_part_2() {
        assert_eq!(part_2(read_lines("public/test_7")).unwrap(), 40);
    }
}
