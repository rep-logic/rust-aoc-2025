use std::io;
use std::num::ParseIntError;
use thiserror::Error;

use crate::utils::FileLinesResult;

#[derive(Error, Debug)]
pub enum JoltageError {
    #[error("Invalid joltage: {0}")]
    InvalidJoltage(#[from] ParseIntError),
    #[error("Error while reading file: {0}")]
    File(#[from] io::Error),
}

pub fn part_1(lines_result: FileLinesResult) -> Result<i32, JoltageError> {
    let mut joltage = 0;
    for line in lines_result?.map_while(Result::ok) {
        let mut max_joltage = 0;
        for i in 0..line.len() {
            for j in i + 1..line.len() {
                let deci = line.chars().nth(i).unwrap();
                let unit = line.chars().nth(j).unwrap();
                let cur_joltage = format!("{deci}{unit}").parse::<i32>()?;
                max_joltage = max_joltage.max(cur_joltage);
            }
        }
        joltage += max_joltage;
    }
    Ok(joltage)
}

fn get_char(line: &str, idx: usize) -> i128 {
    line.chars().nth(idx).unwrap().to_digit(10).unwrap() as i128
}

pub fn part_2(lines_result: FileLinesResult) -> Result<i128, JoltageError> {
    let mut joltage = 0;
    for line in lines_result?.map_while(Result::ok) {
        let mut trnc_idx = 0;
        let mut max_voltage: [i128; 12] = [0; 12];
        let mut iter_voltage = max_voltage.iter_mut().enumerate();

        while let Some((idx, voltage)) = iter_voltage.next() {
            for line_idx in trnc_idx..line.len() - (11 - idx) {
                let chiffre = get_char(&line, line_idx);
                if chiffre > *voltage {
                    *voltage = chiffre;
                    trnc_idx = line_idx + 1;
                }
            }
        }
        let maximum = max_voltage.iter().enumerate().fold(0, |acc, (idx, &x)| {
            let power = (11 - idx) as u32; // Adjust power for correct positional value
            acc + x * 10_i128.pow(power)
        });
        joltage += maximum;
    }
    Ok(joltage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::read_lines;

    #[test]
    fn test_day_3_part_1() {
        assert_eq!(part_1(read_lines("public/test_3")).unwrap(), 357);
    }

    #[test]
    fn test_day_3_part_2() {
        assert_eq!(part_2(read_lines("public/test_3")).unwrap(), 3121910778619);
    }
}
