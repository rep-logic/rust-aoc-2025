use std::fmt::Display;

use itertools::Itertools;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GridError {
    #[error("Index out of bounds")]
    IndexOutOfBounds,
    #[error("Row {0} has length {1}, expected {2}")]
    RowLengthMismatch(usize, usize, usize),
    #[error("Grid is empty")]
    EmptyGrid,
}

#[derive(Debug, Clone)]
pub struct Grid<T: Clone + Display> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

impl<T: Clone + Display> TryFrom<Vec<Vec<T>>> for Grid<T> {
    type Error = GridError;

    fn try_from(rows: Vec<Vec<T>>) -> Result<Self, Self::Error> {
        if rows.is_empty() {
            return Err(GridError::EmptyGrid);
        }

        let width = rows[0].len();
        if width == 0 {
            return Err(GridError::EmptyGrid);
        }

        for (i, r) in rows.iter().enumerate() {
            if r.len() != width {
                return Err(GridError::RowLengthMismatch(i, r.len(), width));
            }
        }

        let height = rows.len();
        let grid = Grid {
            width,
            height,
            data: rows.into_iter().flatten().collect::<Vec<T>>(),
        };
        Ok(grid)
    }
}

impl<T: Clone + Display> Grid<T> {
    pub fn height(&self) -> usize {
        self.height
    }

    pub fn width(&self) -> usize {
        self.width
    }

    #[inline]
    fn index(&self, row: usize, col: usize) -> usize {
        row * self.width + col
    }

    fn in_bounds(&self, row: usize, col: usize) -> bool {
        row < self.height && col < self.width
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if self.in_bounds(row, col) {
            Some(&self.data[self.index(row, col)])
        } else {
            None
        }
    }

    pub fn line_positions(&self, row: usize, p: impl Fn(&T) -> bool) -> Vec<usize> {
        let start = self.index(row, 0);
        //println!("Search from {} to {}", start, start + self.width());
        self.data[start..start + self.width()]
            .iter()
            .positions(p)
            .collect()
    }

    pub fn neighbors(&self, row: usize, col: usize) -> Vec<&T> {
        let mut neighbors = Vec::with_capacity(8);
        for dr in [-1i32, 0, 1] {
            for dc in [-1i32, 0, 1] {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = usize::try_from(row as i32 + dr);
                let nc = usize::try_from(col as i32 + dc);
                match (nr, nc) {
                    (Ok(row), Ok(col)) => {
                        if let Some(item) = self.get(row, col) {
                            neighbors.push(item);
                        }
                    }
                    _ => continue,
                }
            }
        }
        neighbors
    }

    pub fn set(&mut self, row: usize, col: usize, value: T) -> Result<(), GridError> {
        if self.in_bounds(row, col) {
            let idx = self.index(row, col);
            self.data[idx] = value;
            Ok(())
        } else {
            Err(GridError::IndexOutOfBounds)
        }
    }
}

impl<T: Clone + Display> Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.height {
            for col in 0..self.width {
                write!(f, "{}", self.data[self.index(row, col)])?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
