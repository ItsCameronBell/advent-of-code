use std::{
    fs::File, io::{BufReader, prelude::*}, path::Path
};

pub fn get_numbers_from_file(filename: impl AsRef<Path>) -> Vec<usize> {
    let file = File::open(filename)
        .expect("Could not open input file");

    let buf = BufReader::new(file);

    buf.lines()
        .map(|line| {
            line.expect("Could not read line")
                .parse::<usize>()
                .expect("Could not parse number")
        })
        .collect()
}