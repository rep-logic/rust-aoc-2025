use std::io;
use std::ops::RangeInclusive;

use thiserror::Error;

use crate::utils::FileLinesResult;

#[derive(Error, Debug)]
pub enum CafeteriaError {
    #[error("Error -> parse int error: {0}")]
    ParseIntError(#[from] std::num::ParseIntError),
    #[error("Invalid format")]
    InvalidFormat,
    #[error("Error while reading file: {0}")]
    File(#[from] io::Error),
}

pub fn part_1(lines_result: FileLinesResult) -> Result<usize, CafeteriaError> {
    let mut is_ingredient = false;
    let mut fresh_ingredient = 0;
    let mut fresh_ranges_id: Vec<RangeInclusive<usize>> = Vec::new();
    for line in lines_result?.map_while(Result::ok) {
        if line.trim().is_empty() {
            is_ingredient = true;
            continue;
        }

        if is_ingredient {
            let id = line
                .parse::<usize>()
                .map_err(|_| CafeteriaError::InvalidFormat)?;
            if fresh_ranges_id.iter().any(|range| range.contains(&id)) {
                fresh_ingredient += 1;
            }
        } else {
            let (start, end) = line.split_once("-").ok_or(CafeteriaError::InvalidFormat)?;
            let start = start.parse::<usize>()?;
            let end = end.parse::<usize>()?;
            fresh_ranges_id.push(RangeInclusive::new(start, end));
        }
    }
    Ok(fresh_ingredient)
}

pub fn part_2(lines_result: FileLinesResult) -> Result<u64, CafeteriaError> {
    let mut incl_ranges: Vec<RangeInclusive<u64>> = Vec::new();
    for line in lines_result?.map_while(Result::ok) {
        if line.trim().is_empty() {
            break;
        }
        let (start, end) = line.split_once("-").ok_or(CafeteriaError::InvalidFormat)?;
        incl_ranges.push(start.parse()?..=end.parse()?);
    }

    incl_ranges.sort_by_key(|range| *range.start());
    let (mut out, mut max) = (0, 0);
    for range in incl_ranges {
        let (start, end) = (*range.start().max(&max), *range.end() + 1);
        out += end.saturating_sub(start);
        max = max.max(end);
    }
    Ok(out.into())
}

#[cfg(test)]
mod tests {
    use crate::utils::read_lines;

    use super::*;

    #[test]
    fn test_day_5_part_1() {
        assert_eq!(part_1(read_lines("public/test_5")).unwrap(), 3);
    }

    #[test]
    fn test_day_5_part_2() {
        assert_eq!(part_2(read_lines("public/test_5")).unwrap(), 14);
    }
}
