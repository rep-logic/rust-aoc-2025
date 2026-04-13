use std::str::FromStr;

use thiserror::Error;

use crate::utils::FileLinesResult;

#[derive(Error, Debug)]
pub enum IdError {
    #[error("Error while reading file: {0}")]
    File(#[from] std::io::Error),
    #[error("Parsing error: {0}")]
    Parser(String),
    #[error("Parsing error: {0}")]
    Num(String),
}

pub struct RangeId {
    start: u128,
    end: u128,
}

pub struct Id(u128);

impl Id {
    fn repeated_once(&self) -> Option<u128> {
        let elem = self.0.to_string();
        let split_at = elem.len() / 2;
        let (f_elem, s_elem) = elem.split_at(split_at);
        if f_elem == s_elem { Some(self.0) } else { None }
    }

    fn repeated_at_least_twice(&self) -> Option<u128> {
        let elem = self.0.to_string();
        for delim_at in 0..=elem.len() / 2 {
            let delim = elem.get(0..delim_at)?;
            let parts = elem.split(delim).collect::<Vec<_>>();
            if parts.iter().all(|e| e.is_empty()) {
                return Some(self.0);
            }
        }
        None
    }
}

impl RangeId {
    fn get_repeat_twice(&self) -> u128 {
        let mut invalid = 0;
        for id in self.start..=self.end {
            let id_elem = Id(id);
            if let Some(_) = id_elem.repeated_once() {
                invalid += id;
            }
        }
        invalid
    }

    fn get_repeat_at_least_twice(&self) -> u128 {
        let mut invalid = 0;
        for id in self.start..=self.end {
            let id_elem = Id(id);
            if let Some(_) = id_elem.repeated_at_least_twice() {
                invalid += id;
            }
        }
        invalid
    }
}

impl FromStr for RangeId {
    type Err = IdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (start, end) = s.split_once('-').ok_or(IdError::Parser(s.to_string()))?;
        let start = start.parse().map_err(|_| IdError::Num(s.to_string()))?;
        let end = end.parse().map_err(|_| IdError::Num(s.to_string()))?;
        Ok(RangeId { start, end })
    }
}

pub fn part_1(lines_result: FileLinesResult) -> Result<u128, IdError> {
    let mut invalid_id = 0;
    let lines = lines_result?;
    for line in lines.map_while(Result::ok) {
        let line_id = line.split(',');
        for id_range in line_id {
            let range = RangeId::from_str(id_range)?;
            invalid_id += range.get_repeat_twice();
        }
    }
    Ok(invalid_id)
}

pub fn part_2(lines_result: FileLinesResult) -> Result<u128, IdError> {
    let mut invalid_id = 0;
    let lines = lines_result?;
    for line in lines.map_while(Result::ok) {
        let line_id = line.split(',');
        for id_range in line_id {
            let range = RangeId::from_str(id_range)?;
            invalid_id += range.get_repeat_at_least_twice();
        }
    }
    Ok(invalid_id)
}

#[cfg(test)]
mod tests {
    use crate::utils::read_lines;

    use super::*;

    #[test]
    fn test_day_2_part_1() {
        assert_eq!(part_1(read_lines("public/test_2")).unwrap(), 1227775554);
    }

    #[test]
    fn test_day_2_part_2() {
        assert_eq!(part_2(read_lines("public/test_2")).unwrap(), 4174379265);
    }

    #[test]
    fn range_95_115() {
        let range = RangeId::from_str("95-115").unwrap();
        assert_eq!(range.start, 95);
        assert_eq!(range.end, 115);
        assert_eq!(range.get_repeat_at_least_twice(), 210);
    }
}
