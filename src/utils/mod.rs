use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

pub type FileLinesResult = io::Result<io::Lines<io::BufReader<File>>>;
pub mod grid;

pub fn read_lines<P>(filename: P) -> FileLinesResult
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
