use std::collections::{HashMap, HashSet};
use std::io;
use std::iter::repeat_n;

use itertools::Itertools;
use smallvec::SmallVec;
use thiserror::Error;

use crate::utils::FileLinesResult;

#[derive(Debug, Error)]
pub enum CoordError {
    #[error("Error while reading file: {0}")]
    File(#[from] io::Error),
}

type Vec3 = SmallVec<[i64; 3]>;
type ListVec3 = Vec<Vec3>;
type ListDistVec3Pair = Vec<(f64, (Vec3, Vec3))>;

fn parse_input(lines_result: FileLinesResult) -> Result<(ListVec3, ListDistVec3Pair), CoordError> {
    let boxes = lines_result?
        .map_while(Result::ok)
        .map(|line| {
            let coords = line.split(',').map(|x| x.parse::<i64>().unwrap());
            Vec3::from_vec(coords.collect())
        })
        .collect::<Vec<Vec3>>();

    let closest_dist = boxes
        .iter()
        .combinations(2)
        .map(|points| {
            let pair = (points[0].clone(), points[1].clone());
            let x = (points[0][0] - points[1][0]).pow(2) as f64;
            let y = (points[0][1] - points[1][1]).pow(2) as f64;
            let z = (points[0][2] - points[1][2]).pow(2) as f64;
            let distance = (x + y + z).sqrt();
            (distance, pair)
        })
        .sorted_by(|a, b| (a.0).total_cmp(&b.0))
        .collect::<Vec<_>>();

    Ok((boxes, closest_dist))
}

fn subgraph_size(
    connections: &HashMap<Vec3, Vec<Vec3>>,
    seen: &mut HashSet<Vec3>,
    node: Vec3,
) -> u64 {
    if !seen.insert(node.to_owned()) {
        return 0;
    }

    let mut out = 1;
    if let Some(children) = connections.get(&node) {
        for child in children {
            out += subgraph_size(connections, seen, child.clone());
        }
    }
    out
}

pub fn part_1(lines_result: FileLinesResult) -> Result<u64, CoordError> {
    let (boxes, closest_pairs) = parse_input(lines_result)?;

    let mut connections = HashMap::<Vec3, Vec<Vec3>>::new();
    let n = [1000, 10][cfg!(test) as usize];
    for (_dist, (a, b)) in closest_pairs.iter().take(n) {
        connections.entry(a.clone()).or_default().push(b.clone());
        connections.entry(b.clone()).or_default().push(a.clone());
    }

    let mut seen = HashSet::new();
    let mut sizes = Vec::new();
    for start in connections.keys() {
        let size = subgraph_size(&connections, &mut seen, start.clone());
        (size > 0).then(|| sizes.push(size));
    }

    let unconnected = boxes.iter().filter(|x| !seen.iter().contains(x)).count();
    sizes.extend(repeat_n(1, unconnected));
    sizes.sort();

    let count = sizes.iter().rev().take(3).product::<u64>();
    Ok(count)
}

pub fn part_2(_lines_result: FileLinesResult) -> Result<usize, CoordError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::read_lines;

    #[test]
    fn test_day_8_part_1() {
        assert_eq!(part_1(read_lines("public/test_8")).unwrap(), 40);
    }

    #[test]
    #[ignore]
    fn test_day_8_part_2() {
        assert_eq!(part_2(read_lines("public/test_8")).unwrap(), 4277556);
    }
}
