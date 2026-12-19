use humantime::format_duration;
use itertools::Itertools;
use regex::Regex;
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

fn part_a(lines: &[String]) -> usize {
    let mut acc = 2026i128;
    for line in lines {
        match line.split_whitespace().collect_vec().as_slice() {
            &["acc", "=", "acc", "+", num] => acc += num.parse::<i128>().unwrap(),
            &["acc", "=", num, "-", "acc"] => acc = num.parse::<i128>().unwrap() - acc,
            &["acc", "=", "acc", "+", num, "if", "acc", "<", limit] => {
                if acc < limit.parse().unwrap() {
                    acc += num.parse::<i128>().unwrap()
                }
            }
            &["acc", "=", "acc", "+", num, "if", "acc", ">", limit] => {
                if acc > limit.parse().unwrap() {
                    acc += num.parse::<i128>().unwrap()
                }
            }
            &["acc", "=", num, "-", "acc", "if", "acc", "<", limit] => {
                if acc < limit.parse().unwrap() {
                    acc = num.parse::<i128>().unwrap() - acc
                }
            }
            &["acc", "=", num, "-", "acc", "if", "acc", ">", limit] => {
                if acc > limit.parse().unwrap() {
                    acc = num.parse::<i128>().unwrap() - acc
                }
            }
            x => panic!("Unknown instruction {x:?}"),
        }
    }
    acc as usize
}

fn part_b(lines: &[String]) -> usize {
    let mut intervals = BTreeSet::new();
    intervals.insert((2026i128, 2026i128));

    let mut lines = lines.to_vec();
    lines.reverse();

    for line in lines {
        let mut next = BTreeSet::new();
        match line.split_whitespace().collect_vec().as_slice() {
            &["acc", "=", "acc", "+", num] => {
                let num: i128 = num.parse().unwrap();
                for (a, b) in intervals {
                    next.insert((a - num, b - num));
                }
            }
            &["acc", "=", num, "-", "acc"] => {
                let num: i128 = num.parse().unwrap();
                for (a, b) in intervals {
                    next.insert((num - b, num - a));
                }
            }
            &["acc", "=", "acc", "+", num, "if", "acc", "<", limit] => {
                let limit: i128 = limit.parse().unwrap();
                let num: i128 = num.parse().unwrap();
                for (a, b) in intervals {
                    // condition passes
                    let (lo, hi) = (a - num, (b - num).min(limit - 1));
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                    // condition fails
                    let (lo, hi) = (a.max(limit), b);
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                }
            }
            &["acc", "=", "acc", "+", num, "if", "acc", ">", limit] => {
                let limit: i128 = limit.parse().unwrap();
                let num: i128 = num.parse().unwrap();
                for (a, b) in intervals {
                    // condition passes
                    let (lo, hi) = ((a - num).max(limit + 1), b - num);
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                    // condition fails
                    let (lo, hi) = (a, b.min(limit));
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                }
            }
            &["acc", "=", num, "-", "acc", "if", "acc", "<", limit] => {
                let limit: i128 = limit.parse().unwrap();
                let num: i128 = num.parse().unwrap();
                for (a, b) in intervals {
                    // condition passes
                    let (lo, hi) = (num - b, (num - a).min(limit - 1));
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                    // condition fails
                    let (lo, hi) = (a.max(limit), b);
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                }
            }
            &["acc", "=", num, "-", "acc", "if", "acc", ">", limit] => {
                let limit: i128 = limit.parse().unwrap();
                let num: i128 = num.parse().unwrap();
                for (a, b) in intervals {
                    // condition passes
                    let (lo, hi) = ((num - b).max(limit + 1), num - a);
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                    // condition fails
                    let (lo, hi) = (a, b.min(limit));
                    if lo <= hi {
                        next.insert((lo, hi));
                    }
                }
            }
            x => panic!("Unknown instruction {x:?}"),
        }

        // Cleanup the intervals
        let mut merged: BTreeSet<(i128, i128)> = BTreeSet::new();
        for (ra, rb) in next {
            match merged.iter().next_back().copied() {
                Some((la, lb)) if ra <= lb + 1 => {
                    merged.remove(&(la, lb));
                    merged.insert((la, lb.max(rb)));
                }
                _ => {
                    merged.insert((ra, rb));
                }
            }
        }
        intervals = merged;
    }

    intervals.iter().map(|(a, b)| (b - a + 1) as usize).sum()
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

    const TEST_INPUT: &str = "acc = acc + 48 if acc < 460
                              acc = 1538 - acc
                              acc = 2109 - acc if acc > 1055
                              acc = acc + 513
                              acc = acc + -8 if acc > 1554
                              acc = 3937 - acc
                              acc = 4773 - acc if acc > 2385
                              acc = acc + 1 if acc > 2380
                              acc = 4765 - acc if acc < 2382
                              acc = acc + -1 if acc < 2384
                              acc = 4769 - acc if acc < 2385
                              acc = acc + -359";

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), 3545);
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_b(lines.as_slice()), 40);
    }
}
