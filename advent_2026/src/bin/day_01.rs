use humantime::format_duration;
use itertools::Itertools;
use regex::Regex;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

fn parse(lines: &[String]) -> Vec<usize> {
    lines.iter().map(|x| x.parse().unwrap()).collect()
}

fn part_a(lines: &[String]) -> usize {
    let nums = parse(lines);

    let mut counts = HashMap::new();
    for n in &nums {
        counts.entry(*n).and_modify(|x| *x += 1).or_insert(1usize);
    }

    counts
        .iter()
        .k_largest_by_key(3, |(_, c)| *c)
        .map(|(a, _)| a)
        .product()
}

fn part_b(lines: &[String]) -> usize {
    let nums = parse(lines);

    let mut counts = HashMap::new();
    for n in &nums {
        counts.entry(*n).and_modify(|x| *x += 1).or_insert(1usize);
    }

    counts
        .iter()
        .k_smallest_by_key(3, |(_, c)| *c)
        .map(|(a, _)| a)
        .product()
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

    const TEST_INPUT: &str = "57
                              57
                              55
                              57
                              76
                              78
                              57
                              45
                              43
                              78
                              43
                              76
                              43
                              78
                              57
                              45
                              57
                              76
                              43
                              43
                              76";

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), 186276);
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_b(lines.as_slice()), 193050);
    }
}
