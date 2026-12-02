use humantime::format_duration;
use itertools::Itertools;
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

const TRACK_BASE: &str = "roygbv";

fn part_a(lines: &[String]) -> usize {
    let prog = &lines[0];
    let indicies: HashMap<char, usize> = TRACK_BASE
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i))
        .collect();

    let mut distance = 0;
    let mut ptr = 0usize;

    for c in prog.chars() {
        let mut next_i = *indicies.get(&c).unwrap();
        if next_i <= ptr {
            next_i += TRACK_BASE.len();
        }

        distance += next_i - ptr;
        ptr = next_i.rem_euclid(TRACK_BASE.len());
    }

    distance
}

fn part_b(lines: &[String]) -> usize {
    let prog = &lines[0];
    let indicies: HashMap<char, usize> = TRACK_BASE
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i))
        .collect();

    let mut candidates: HashMap<_, _> = HashMap::new();
    for c in prog.chars() {
        candidates
            .entry(c)
            .and_modify(|freq| *freq += 1)
            .or_insert(1);
    }

    let mut distance = 0;
    let mut last_index: Option<usize> = None;
    let mut remaining: HashSet<_> = candidates.keys().collect();
    while !remaining.is_empty() {
        let curr_idx: usize = last_index.unwrap_or(0);

        // Check which remaining value is the furthest from the current loc
        let (next, init_distance) = remaining
            .iter()
            .map(|c| {
                let next_idx = indicies.get(c).unwrap();
                if next_idx > &curr_idx {
                    (**c, next_idx - curr_idx)
                } else {
                    (**c, TRACK_BASE.len() - (curr_idx - next_idx))
                }
            })
            .max_by_key(|(c, d)| *d)
            .unwrap();

        // Update state before next iteration
        distance += init_distance + (TRACK_BASE.len() * (candidates[&next] - 1));
        last_index = indicies.get(&next).map(|x| *x);
        remaining.remove(&next);
    }

    distance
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

    #[test]
    fn test_a() {
        assert_eq!(part_a(&["obbvb".to_string()]), 16);
        assert_eq!(part_a(&["roygbv".to_string()]), 11);
        assert_eq!(part_a(&["vbgyor".to_string()]), 30);
        assert_eq!(part_a(&["vvvvvv".to_string()]), 35);
    }

    #[test]
    fn test_b() {
        assert_eq!(part_b(&["rybryb".to_string()]), 32);
        assert_eq!(part_b(&["vrvbvg".to_string()]), 33);
        assert_eq!(part_b(&["groovyyoyo".to_string()]), 55);
        assert_eq!(part_b(&["roygbvroygbvroygbv".to_string()]), 103);
    }
}
