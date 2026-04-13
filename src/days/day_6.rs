use std::io;

use thiserror::Error;

use crate::utils::FileLinesResult;

#[derive(Debug, Error)]
pub enum CalculusError {
    #[error("Error while reading file: {0}")]
    File(#[from] io::Error),
}

pub fn part_1(lines_result: FileLinesResult) -> Result<u64, CalculusError> {
    let mut members: Vec<Vec<String>> = Vec::new();
    for line in lines_result?.map_while(Result::ok) {
        let member = line
            .split_ascii_whitespace()
            .map(|s| s.to_string())
            .collect();
        members.push(member);
    }
    let mut calculus: Vec<Vec<String>> = Vec::new();
    for idx in 0..members[0].len() {
        let mut calcul: Vec<String> = Vec::new();
        for index in 0..members.len() {
            calcul.push(members[index][idx].clone());
        }
        calculus.push(calcul);
    }

    let result = calculus.iter_mut().fold(0, |acc, row| {
        let calcul = match row.pop() {
            Some(op) => match op.as_str() {
                "+" => row.iter().map(|num| num.parse::<u64>().unwrap()).sum(),
                "*" => row.iter().map(|num| num.parse::<u64>().unwrap()).product(),
                _ => 0,
            },
            None => 0,
        };
        acc + calcul
    });

    Ok(result)
}

#[derive(Debug)]
enum Operation {
    Add(Vec<usize>),
    Multiply(Vec<usize>),
}

impl Operation {
    fn run(&self) -> usize {
        match self {
            Operation::Add(nums) => nums.iter().sum(),
            Operation::Multiply(nums) => nums.iter().product(),
        }
    }
}

pub fn part_2(lines_result: FileLinesResult) -> Result<usize, CalculusError> {
    let mut members: Vec<Vec<char>> = Vec::new();
    let mut max_len: usize = 0;
    for line in lines_result?.map_while(Result::ok) {
        let chars = line.chars().collect::<Vec<char>>();
        max_len = chars.len().max(max_len);
        members.push(chars);
    }

    let mut ops_line = members.pop().unwrap();
    ops_line.reverse();
    let ops = String::from_iter(ops_line);
    let mut ops = ops.split_whitespace().into_iter();

    let mut rng_iter = (0..max_len).rev().into_iter();
    let mut nums_str: Vec<String> = Vec::new();

    while let Some(idx) = rng_iter.next() {
        let mut num_str = String::new();
        for member in &members {
            match member.get(idx) {
                Some(ch) => num_str.push(*ch),
                None => {}
            };
        }
        nums_str.push(num_str);
    }

    let mut nums_split = nums_str.split(|str| str.trim().is_empty());

    let mut result: usize = 0;
    while let (Some(nums_str), Some(op)) = (nums_split.next(), ops.next()) {
        let nums = nums_str
            .iter()
            .map(|num| num.trim().parse().unwrap())
            .collect();
        result += match op {
            "+" => Operation::Add(nums).run(),
            "*" => Operation::Multiply(nums).run(),
            _ => 0,
        };
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use crate::utils::read_lines;

    use super::*;

    #[test]
    fn test_day_6_part_1() {
        assert_eq!(part_1(read_lines("public/test_6")).unwrap(), 4277556);
    }

    #[test]
    fn test_day_6_part_2() {
        assert_eq!(part_2(read_lines("public/test_6")).unwrap(), 3263827);
    }
}
