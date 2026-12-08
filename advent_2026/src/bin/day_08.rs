use humantime::format_duration;
use regex::Regex;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

fn parse(lines: &[String]) -> (&str, usize, usize) {
    let seed = lines[0].split(": ").last().unwrap();
    let start = lines[1]
        .split(": ")
        .last()
        .and_then(|s| s.parse().ok())
        .unwrap();
    let length = lines[2]
        .split(": ")
        .last()
        .and_then(|s| s.parse().ok())
        .unwrap();

    (seed, start, length)
}

fn generate(seed: &str, length: usize) -> String {
    let mut generated = seed.to_string();
    let mut generation = 1;
    while generated.len() < length {
        let extra_fwd: String = generated
            .chars()
            .skip(generation - 1)
            .take(generation)
            .collect();

        let extra_rev: String = extra_fwd.chars().rev().collect();

        generated.push_str(&extra_rev);

        generation += 1;
    }
    generated
}

fn part_a(lines: &[String]) -> String {
    let (seed, start, length) = parse(lines);
    let long_string = generate(seed, start + length);
    long_string.chars().skip(start - 1).take(length).collect()
}

fn find_char(n: usize, seed: &str) -> char {
    // Easy case - asking for something in the seed data
    if seed.len() >= n {
        return seed.chars().skip(n - 1).next().unwrap();
    }

    // Work out which triangular row we're on and our offset within
    let n_raw = n - seed.len();
    let mut tri_row = (((8 * n_raw) + 1).isqrt() + 1) / 2;
    let mut tri = (tri_row * (tri_row - 1)) / 2;
    let mut offset = n_raw - tri;

    // Roll offset 0's into the previous triangular block
    if offset == 0 {
        tri_row -= 1;
        tri = (tri_row * (tri_row - 1)) / 2;
        offset = n_raw - tri;
    }

    // Find the character in the smaller row - flipping the offset to
    // the other end of the row to account for the reverse
    find_char((2 * tri_row) - offset, seed)
}

fn part_b(lines: &[String]) -> String {
    let (seed, mut start, length) = parse(lines);
    start += 100000000000000;

    let mut res = String::new();
    for i in 0..length {
        res.push(find_char(start + i, seed));
    }
    res
}

#[cfg(not(tarpaulin_include))]
fn main() -> AResult<()> {
    // Figure out which exercise we are so we can load the correct input file
    let pattern = Regex::new("[0-9]+$")?;
    let name = &std::env::args().next().expect("binary name not found.");
    let ex = pattern
        .find(name)
        .expect("binary name should contain a number")
        .as_str();
    println!("Running code for Day {ex}.");

    // Load the appropriate input text
    let file = File::open(format!("./data/day_{ex}.txt"))?;
    let lines: Vec<String> = BufReader::new(file).lines().map(Result::unwrap).collect();

    // Run the solutions
    let start = Instant::now();
    println!("Part A result = {}", part_a(lines.as_slice()));
    println!("Part B result = {}", part_b(lines.as_slice()));
    let end = Instant::now();

    println!("Run took {}", format_duration(end - start));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "Seed: abcde
                              Password start: 60
                              Password length: 8";

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), "dceacbed");
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_b(lines.as_slice()), "edebcaac");
    }
}
