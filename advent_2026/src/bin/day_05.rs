use humantime::format_duration;
use itertools::Itertools;
use regex::Regex;
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader},
    sync::LazyLock,
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

// Patterns
static APPEND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[([0-9])\]$").unwrap());
static MULTIPLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\*([0-9])\]$").unwrap());
static DIVIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\/([0-9])\]$").unwrap());
static REPLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[([0-9])->([0-9])\]$").unwrap());

fn one_round(total: String, buttons: &[&str], reachable: &mut BTreeSet<usize>) {
    for button in buttons {
        let mut val: String = if let Some(caps) = APPEND.captures(button) {
            // Append
            format!("{total}{}", caps.get(1).unwrap().as_str())
                .trim_start_matches("0")
                .to_string()
        } else if let Some(caps) = MULTIPLY.captures(button) {
            format!(
                "{}",
                total.parse::<usize>().unwrap()
                    * caps.get(1).unwrap().as_str().parse::<usize>().unwrap()
            )
        } else if let Some(caps) = DIVIDE.captures(button) {
            format!(
                "{}",
                total.parse::<usize>().unwrap()
                    / caps.get(1).unwrap().as_str().parse::<usize>().unwrap()
            )
        } else if let Some(caps) = REPLACE.captures(button) {
            let a = caps.get(1).unwrap().as_str();
            let b = caps.get(2).unwrap().as_str();
            total.replace(a, b)
        } else if button == &"[oct]" {
            let val: usize = total.parse::<usize>().unwrap();
            format!("{val:o}")
        } else if button == &"[bksp]" {
            let mut val: String = total.to_string();
            let _ = val.pop();
            val
        } else {
            panic!("Unknown instruction {button}");
        };

        // Safety checks
        if val.len() == 0 {
            val = "0".to_string();
        } else if val.len() > 4 {
            val = total.to_string();
        }

        reachable.insert(val.parse().unwrap());
    }
}

fn part_a(lines: &[String]) -> usize {
    let buttons = lines[0].split(' ').collect_vec();
    let mut reachable = BTreeSet::new();
    reachable.insert(0);

    for _ in 0..3 {
        let currently_reachable: Vec<_> = reachable.iter().copied().collect();
        for total in currently_reachable {
            one_round(format!("{total}"), &buttons, &mut reachable);
        }
    }

    reachable.iter().sum()
}

fn part_b(lines: &[String]) -> usize {
    let buttons = lines[0].split(' ').collect_vec();
    let mut reachable = BTreeSet::new();
    reachable.insert(0);

    let mut prev_reachable = 0;
    while reachable.len() > prev_reachable {
        prev_reachable = reachable.len();

        let currently_reachable: Vec<_> = reachable.iter().copied().collect();
        for total in currently_reachable {
            one_round(format!("{total}"), &buttons, &mut reachable);
        }
    }

    reachable.iter().sum()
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

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), 4268);
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_b(lines.as_slice()), 35332647);
    }
}
