use humantime::format_duration;
use indicatif::{self, ProgressIterator};
use regex::Regex;
use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

fn parse(lines: &[String]) -> HashSet<(isize, isize)> {
    lines
        .iter()
        .enumerate()
        .flat_map(|(row, x)| {
            x.chars()
                .enumerate()
                .filter_map(|(col, c)| {
                    if c == '#' {
                        Some((row as isize, col as isize))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn part_a(lines: &[String]) -> usize {
    let grid = parse(lines);

    // Identified squares are recorded as:
    // (rol, col, stride)
    let mut seen: HashSet<(isize, isize, isize)> = HashSet::new();

    // Loop over each position and stride inserting found squares into seen
    for (row, col) in &grid {
        for stride in 1..(lines[0].len() as isize - col) {
            let top_right = grid.contains(&(*row, col + stride));
            let bottom_left = grid.contains(&(row + stride, *col));
            let bottom_right = grid.contains(&(row + stride, col + stride));

            if top_right & bottom_left & bottom_right {
                seen.insert((*row, *col, stride));
            }
        }
    }

    seen.len()
}

fn _generate_box(
    row: isize,
    col: isize,
    row_stride: isize,
    col_stride: isize,
) -> [(isize, isize); 4] {
    let top_right = (row + row_stride, col + col_stride);
    let bottom_right = (top_right.0 + col_stride, top_right.1 - row_stride);
    let bottom_left = (bottom_right.0 - row_stride, bottom_right.1 - col_stride);
    [(row, col), top_right, bottom_right, bottom_left]
}

fn part_b(lines: &[String]) -> usize {
    let grid = parse(lines);

    // Identified squares are recorded as:
    // (rol, col, row_stride, col_stride)
    let mut seen: HashSet<_> = HashSet::new();

    // Loop over each position and stride inserting found squares into seen
    for (row, col) in grid.iter().progress() {
        for row_stride in 0..(lines.len() as isize - row) {
            for col_stride in 0..(lines[0].len() as isize - col) {
                if row_stride + col_stride == 0 {
                    continue;
                }

                let [_, top_right, bottom_right, bottom_left] =
                    _generate_box(*row, *col, row_stride, col_stride);
                let mut key = [(*row, *col), top_right, bottom_left, bottom_right];
                key.sort();

                if seen.contains(&key) {
                    continue;
                }

                let tr_tree = grid.contains(&top_right);
                let bl_tree = grid.contains(&bottom_left);
                let br_tree = grid.contains(&bottom_right);

                if tr_tree & bl_tree & br_tree {
                    seen.insert(key);
                }
            }
        }
    }

    seen.len()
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

    const TEST_INPUT_A: [(&str, usize); 3] = [
        (
            "#...#
             .....
             .....
             .....
             #...#",
            1,
        ),
        (
            "#.#.#
             .....
             #.#.#
             .....
             #.#.#",
            5,
        ),
        (
            "#####
             #####
             #####
             #####
             #####",
            30,
        ),
    ];

    const TEST_INPUT_B: [(&str, usize); 3] = [
        (
            "#...#
             .....
             .....
             .....
             #...#",
            1,
        ),
        (
            ".#...
             ....#
             .....
             #....
             ...#.",
            1,
        ),
        (
            "#.###
             .##.#
             ##.##
             .#.#.
             .##.#",
            5,
        ),
    ];

    #[test]
    fn test_a() {
        let lines: Vec<(Vec<_>, usize)> = TEST_INPUT_A
            .into_iter()
            .map(|(l, e)| (l.lines().map(|l| l.trim().to_string()).collect(), e))
            .collect();

        for (l, expected) in lines {
            assert_eq!(part_a(l.as_slice()), expected);
        }
    }

    #[test]
    fn test_b() {
        let lines: Vec<(Vec<_>, usize)> = TEST_INPUT_B
            .into_iter()
            .map(|(l, e)| (l.lines().map(|l| l.trim().to_string()).collect(), e))
            .collect();

        for (idx, (l, expected)) in lines.into_iter().enumerate() {
            let ans = part_b(l.as_slice());
            assert_eq!(ans, expected, "{idx}: {expected} != {ans}");
        }
    }

    #[test]
    fn test_generate_box() {
        let [tl, tr, br, bl] = _generate_box(0, 1, 1, 3);
        assert_eq!(tl, (0, 1), "tl");
        assert_eq!(tr, (1, 4), "tr");
        assert_eq!(br, (4, 3), "br");
        assert_eq!(bl, (3, 0), "bl");
    }
}
