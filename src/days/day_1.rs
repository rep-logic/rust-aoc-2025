use std::io;
use std::ops::{Add, Sub};
use std::str::FromStr;
use thiserror::Error;

use crate::utils::FileLinesResult;

#[derive(Debug)]
struct Dial {
    pos: i32,
    revolution: usize,
    end_to_0: usize,
}

#[derive(Debug)]
enum Movement {
    Left(i32),
    Right(i32),
}

#[derive(Error, Debug)]
pub enum DialError {
    #[error("Invalid direction: {0}")]
    InvalidDirection(String),
    #[error("Invalid number: {0}")]
    InvalidNumber(String),
    #[error("Error while reading file: {0}")]
    File(#[from] io::Error),
}

impl Default for Dial {
    fn default() -> Self {
        Self {
            pos: 50,
            revolution: 0,
            end_to_0: 0,
        }
    }
}

impl FromStr for Movement {
    type Err = DialError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (dir, num) = s.split_at(1);
        let num = num
            .parse()
            .map_err(|_| DialError::InvalidNumber(num.to_string()))?;
        match dir {
            "L" => Ok(Movement::Left(num)),
            "R" => Ok(Movement::Right(num)),
            _ => Err(DialError::InvalidDirection(dir.to_string())),
        }
    }
}

impl Dial {
    fn add_mov(&mut self, mov: Movement) {
        self.pos = match mov {
            Movement::Left(num) => {
                let mut total = if self.pos == 0 {
                    100.sub(num)
                } else {
                    self.pos.sub(num)
                };
                while total.is_negative() {
                    self.revolution += 1;
                    total += 100;
                }
                total
            }
            Movement::Right(num) => {
                let mut total = self.pos.add(num);
                while total > 100 {
                    self.revolution += 1;
                    total -= 100;
                }
                total
            }
        };

        if matches!(self.pos, 0 | 100) {
            self.pos = 0;
            self.end_to_0 += 1;
        }
    }
}

pub fn part_1(lines_result: FileLinesResult) -> Result<usize, DialError> {
    let mut dial = Dial::default();
    let lines = lines_result?;
    for line in lines.map_while(Result::ok) {
        let movement = Movement::from_str(&line)?;
        dial.add_mov(movement);
    }
    Ok(dial.end_to_0)
}

pub fn part_2(lines_result: FileLinesResult) -> Result<usize, DialError> {
    let mut dial = Dial::default();
    let lines = lines_result?;
    for line in lines.map_while(Result::ok) {
        let movement = Movement::from_str(&line)?;
        dial.add_mov(movement);
    }
    Ok(dial.end_to_0 + dial.revolution)
}

#[cfg(test)]
mod tests {
    use crate::utils::read_lines;

    use super::*;

    #[test]
    fn test_day_1_part_1() {
        assert_eq!(part_1(read_lines("public/test_1")).unwrap(), 3);
    }

    #[test]
    fn test_day_1_part_2() {
        assert_eq!(part_2(read_lines("public/test_1")).unwrap(), 6);
    }
}
