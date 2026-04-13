use std::fmt;

use thiserror::Error;

use crate::utils::grid::Grid;
use crate::utils::{self, FileLinesResult};
#[derive(Error, Debug)]
pub enum PaperRollError {
    #[error("Grid Error: {0}")]
    GridError(#[from] utils::grid::GridError),
    #[error("Error while parsing grid: {0}")]
    ParseError(char),
    #[error("Error while reading file: {0}")]
    File(#[from] std::io::Error),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Cell {
    Empty,
    PaperRoll,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cell::Empty => write!(f, "."),
            Cell::PaperRoll => write!(f, "@"),
        }
    }
}

impl TryFrom<char> for Cell {
    type Error = PaperRollError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Cell::Empty),
            '@' => Ok(Cell::PaperRoll),
            _ => Err(PaperRollError::ParseError(value)),
        }
    }
}

fn load_grid_from_file(lines_result: FileLinesResult) -> Result<Grid<Cell>, PaperRollError> {
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    for line in lines_result?.map_while(Result::ok) {
        if line.trim().is_empty() {
            continue;
        }
        let mut row: Vec<Cell> = Vec::with_capacity(line.len());
        for ch in line.chars() {
            row.push(Cell::try_from(ch)?);
        }
        rows.push(row);
    }
    let grid = Grid::try_from(rows)?;
    Ok(grid)
}

pub fn part_1(lines_result: FileLinesResult) -> Result<u128, PaperRollError> {
    let grid = load_grid_from_file(lines_result)?;
    let mut forked_paper = 0;
    let (width, height) = (grid.width(), grid.height());
    for row in 0..width {
        for col in 0..height {
            match grid.get(row, col) {
                Some(Cell::PaperRoll) => {
                    let neighbors = grid.neighbors(row, col);
                    let paper_rolls = neighbors
                        .into_iter()
                        .filter(|cell| matches!(cell, Cell::PaperRoll))
                        .count();
                    if paper_rolls < 4 {
                        forked_paper += 1;
                    }
                }
                Some(Cell::Empty) => continue,
                None => continue,
            };
        }
    }
    Ok(forked_paper)
}

pub fn part_2(lines_result: FileLinesResult) -> Result<usize, PaperRollError> {
    let mut grid = load_grid_from_file(lines_result)?;
    let mut forked_paper = 0;
    let mut forked_coordonates: Vec<(usize, usize)> = Vec::new();
    while forked_paper == 0 || !forked_coordonates.is_empty() {
        forked_coordonates.clear();
        let (width, height) = (grid.width(), grid.height());
        for row in 0..width {
            for col in 0..height {
                match grid.get(row, col) {
                    Some(Cell::PaperRoll) => {
                        let neighbors = grid.neighbors(row, col);
                        let paper_rolls = neighbors
                            .into_iter()
                            .filter(|cell| matches!(cell, Cell::PaperRoll))
                            .count();
                        if paper_rolls < 4 {
                            forked_coordonates.push((row, col));
                        }
                    }
                    Some(Cell::Empty) => continue,
                    None => continue,
                };
            }
        }
        forked_paper += forked_coordonates.len() as usize;
        forked_coordonates
            .iter()
            .for_each(|(row, col)| grid.set(*row, *col, Cell::Empty).unwrap());
    }
    Ok(forked_paper)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::read_lines;

    #[test]
    fn test_day_4_part_1() {
        assert_eq!(part_1(read_lines("public/test_4")).unwrap(), 13);
    }

    #[test]
    fn test_day_4_part_2() {
        assert_eq!(part_2(read_lines("public/test_4")).unwrap(), 43);
    }
}
