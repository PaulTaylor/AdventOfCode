use humantime::format_duration;
use regex::Regex;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

use PathResult::*;
use PortState::*;

type AResult<T> = anyhow::Result<T>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PortState {
    Open,    // There is no restriction in this direction (grid cell is .)
    Fixed,   // There is a compatible port that should be used in this direction
    Blocked, // There is an impassible block on this side (#)
}

enum PathResult {
    Incomplete,
    PrematureCycle,
    Complete,
}

fn parse(lines: &[String]) -> HashMap<(usize, usize), char> {
    let mut lines_vec = lines.to_vec();
    for line in lines_vec.iter_mut() {
        line.insert(0, '#');
        line.push('#');
    }

    lines_vec.insert(0, "#".repeat(lines[0].len() + 2));
    lines_vec.push("#".repeat(lines[0].len() + 2));

    lines_vec
        .iter()
        .enumerate()
        .flat_map(|(row, l)| l.chars().enumerate().map(move |(col, c)| ((row, col), c)))
        .filter(|(_, c)| *c != '.')
        .collect()
}

fn _print_grid(grid: &HashMap<(usize, usize), char>, max_col: usize, max_row: usize) {
    for row in 0..=max_row + 2 {
        for col in 0..=max_col + 2 {
            let c = grid.get(&(row, col)).unwrap_or(&'.');
            print!("{c}");
        }
        println!()
    }
}

fn calculate_print_time(grid: &HashMap<(usize, usize), char>) -> usize {
    let mut acc = 0;
    for ((row, col), c) in grid {
        if *row < 1 || *col < 1 {
            continue;
        }

        let base_cost = match c {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            '#' => 0,
            _ => panic!("Unknown symbol {c}"),
        };

        acc += base_cost * (1 + (row - 1) + ((col - 1) * 1000))
    }
    acc
}

fn classify_neighbours(
    grid: &HashMap<(usize, usize), char>,
    row: usize,
    col: usize,
) -> [PortState; 4] {
    let [north, east, south, west] = [
        grid.get(&(row - 1, col)),
        grid.get(&(row, col + 1)),
        grid.get(&(row + 1, col)),
        grid.get(&(row, col - 1)),
    ];

    let mut output = [PortState::Open; 4];

    //North
    output[0] = match north {
        Some('F' | '7' | '|') => PortState::Fixed,
        Some('#' | 'J' | 'L' | '-') => PortState::Blocked,
        None => PortState::Open,
        _ => unreachable!(),
    };

    // East
    output[1] = match east {
        Some('-' | '7' | 'J') => PortState::Fixed,
        Some('#' | '|' | 'F' | 'L') => PortState::Blocked,
        None => PortState::Open,
        _ => unreachable!(),
    };

    // South
    output[2] = match south {
        Some('|' | 'L' | 'J') => PortState::Fixed,
        Some('#' | '-' | 'F' | '7') => PortState::Blocked,
        None => PortState::Open,
        _ => unreachable!(),
    };

    // West
    output[3] = match west {
        Some('-' | 'F' | 'L') => PortState::Fixed,
        Some('#' | '|' | '7' | 'J') => PortState::Blocked,
        None => PortState::Open,
        _ => unreachable!(),
    };

    output
}

fn run_grid(grid: &mut HashMap<(usize, usize), char>, max_row: usize, max_col: usize) -> bool {
    // Repeatedly refine the grid until we can't do any more
    let mut last_count = 0;
    while grid.len() > last_count {
        last_count = grid.len();

        for row in 1..=(max_row + 1) {
            for col in 1..=(max_col + 1) {
                if grid.contains_key(&(row, col)) {
                    continue;
                }

                // Check the state of the connection which each of the 4 neighbours
                let neighbours = classify_neighbours(&grid, row, col);
                let mut counts = [0usize; 3];
                for state in neighbours {
                    counts[state as usize] += 1;
                }

                // Identify some impossible states
                if counts[Fixed as usize] > 2 || counts[Fixed as usize] + counts[Open as usize] < 2
                {
                    return false; // this cell can never get its 2 connections
                }

                // If we only have 2 fixed connections (regardless of open) then we can fix this cell
                if counts[Fixed as usize] == 2 {
                    let c = match neighbours {
                        [Fixed, Fixed, _, _] => 'L',
                        [_, Fixed, Fixed, _] => 'F',
                        [_, _, Fixed, Fixed] => '7',
                        [Fixed, _, _, Fixed] => 'J',
                        [Fixed, _, Fixed, _] => '|',
                        [_, Fixed, _, Fixed] => '-',
                        _ => unreachable!("{neighbours:?}"),
                    };

                    grid.insert((row, col), c);
                    match check_path(grid, row, col) {
                        Incomplete | Complete => continue,
                        PrematureCycle => return false,
                    }
                }

                // If we have 1 fixed and one open - these must connect
                if counts[Fixed as usize] == 1 && counts[Open as usize] == 1 {
                    let c = match neighbours {
                        [Fixed, Open, _, _] | [Open, Fixed, _, _] => 'L',
                        [_, Fixed, Open, _] | [_, Open, Fixed, _] => 'F',
                        [_, _, Fixed, Open] | [_, _, Open, Fixed] => '7',
                        [Fixed, _, _, Open] | [Open, _, _, Fixed] => 'J',
                        [Fixed, _, Open, _] | [Open, _, Fixed, _] => '|',
                        [_, Fixed, _, Open] | [_, Open, _, Fixed] => '-',
                        _ => unreachable!("{neighbours:?}"),
                    };

                    grid.insert((row, col), c);
                    continue;
                }

                // If we have 2 open but 0 fixed, then that can connect too
                if counts[Blocked as usize] == 2 && counts[Open as usize] == 2 {
                    let c = match neighbours {
                        [Open, Open, _, _] => 'L',
                        [_, Open, Open, _] => 'F',
                        [_, _, Open, Open] => '7',
                        [Open, _, _, Open] => 'J',
                        [Open, _, Open, _] => '|',
                        [_, Open, _, Open] => '-',
                        _ => unreachable!("{neighbours:?}"),
                    };
                    grid.insert((row, col), c);
                }
            }
        }
    }

    true
}

fn part_a(lines: &[String]) -> usize {
    let mut grid = parse(lines);
    let max_row = lines.len() - 1;
    let max_col = lines[0].len() - 1;

    assert!(run_grid(&mut grid, max_row, max_col));
    calculate_print_time(&grid)
}

fn check_path(grid: &HashMap<(usize, usize), char>, row: usize, col: usize) -> PathResult {
    let mut visited = HashSet::new();

    let first_dir = match grid.get(&(row, col)) {
        Some('F' | '|' | '7') => [false, false, true, false],
        Some('J' | 'L') => [true, false, false, false],
        Some('-') => [false, true, false, false],
        None => return Incomplete,
        x => unreachable!("Tried to start path check from a {x:?}"),
    };

    let mut current = (row, col, first_dir);
    loop {
        let (row, col, from_dir) = current;

        if visited.contains(&(row, col)) {
            // Found a cycle - check if it's the complete one or not and return
            let unpassable = grid.values().filter(|c| **c == '#').count();
            return if (visited.len() + unpassable) == grid.len() {
                Complete
            } else {
                PrematureCycle
            };
        }

        let grid_val = grid.get(&(row, col));
        if grid_val.is_some() {
            visited.insert((row, col));
        } else {
            return Incomplete;
        }

        current = match (grid_val, from_dir) {
            (Some('F'), [false, false, true, false]) => (row, col + 1, [false, false, false, true]),
            (Some('F'), [false, true, false, false]) => (row + 1, col, [true, false, false, false]),
            (Some('7'), [false, false, false, true]) => (row + 1, col, [true, false, false, false]),
            (Some('7'), [false, false, true, false]) => (row, col - 1, [false, true, false, false]),
            (Some('|'), [true, false, false, false]) => (row + 1, col, [true, false, false, false]),
            (Some('|'), [false, false, true, false]) => (row - 1, col, [false, false, true, false]),
            (Some('J'), [true, false, false, false]) => (row, col - 1, [false, true, false, false]),
            (Some('J'), [false, false, false, true]) => (row - 1, col, [false, false, true, false]),
            (Some('L'), [false, true, false, false]) => (row - 1, col, [false, false, true, false]),
            (Some('L'), [true, false, false, false]) => (row, col + 1, [false, false, false, true]),
            (Some('-'), [false, false, false, true]) => (row, col + 1, [false, false, false, true]),
            (Some('-'), [false, true, false, false]) => (row, col - 1, [false, true, false, false]),
            (Some(x), d) => unreachable!("inconsistent grid: {x:?} entered from {d:?}"),
            (None, _) => unreachable!(),
        };
    }
}

fn part_b(lines: &[String]) -> usize {
    let mut grid = parse(lines);
    let max_row = lines.len() - 1;
    let max_col = lines[0].len() - 1;

    // Do the initial grid refinement
    assert!(run_grid(&mut grid, max_row, max_col));

    let mut queue = VecDeque::new();
    queue.push_front(grid);

    'outer: while let Some(mut grid) = queue.pop_front() {
        // Run this grid to see if it completes
        let feasible = run_grid(&mut grid, max_row, max_col);
        if !feasible {
            continue;
        }

        // Check if there's a result - or a premature cycle
        match check_path(&grid, 1, 1) {
            Complete => return calculate_print_time(&grid),
            PrematureCycle => {
                continue; // is a loop, but it's not the entire space
            }
            Incomplete => {}
        };

        // What's the first cell that's unknown?
        for row in 1..=(max_row + 1) {
            for col in 1..=(max_col + 1) {
                if grid.contains_key(&(row, col)) {
                    continue;
                }

                // Check the state of the connection which each of the 4 neighbours
                let neighbours = classify_neighbours(&grid, row, col);
                let mut counts = [0usize; 3];
                for state in neighbours {
                    counts[state as usize] += 1;
                }

                // New rule
                if counts[Fixed as usize] == 1 && counts[Open as usize] == 2 {
                    let possibilities = match neighbours {
                        [Fixed, Open, Open, _] => ['L', '|'],
                        [_, Open, Open, Fixed] => ['-', '7'],
                        [_, Open, Fixed, Open] => ['F', '7'],
                        [_, Fixed, Open, Open] => ['-', 'F'],
                        [Open, _, Fixed, Open] => ['|', '7'],
                        [Fixed, _, Open, Open] => ['|', 'J'],
                        [Open, _, Open, Fixed] => ['J', '7'],
                        [Open, Fixed, _, Open] => ['-', 'L'],
                        [Open, Open, _, Fixed] => ['-', 'J'],
                        [Open, Open, Fixed, _] => ['|', 'F'],
                        [Fixed, Open, _, Open] => ['J', 'L'],
                        [Open, Fixed, Open, _] => ['F', 'L'],
                        _ => {
                            unreachable!("{neighbours:?}");
                        }
                    };

                    for poss in possibilities {
                        let mut new_grid = grid.clone();
                        new_grid.insert((row, col), poss);
                        queue.push_front(new_grid);
                    }
                    continue 'outer;
                }
            }
        }
    }

    panic!("No solution found :(")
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

    const TEST_INPUT_SMALL: &str = "F-7
                                    |#|
                                    L-J";

    const TEST_INPUT_MED: &str = "...#..
                                  ......
                                  F...F.
                                  L..7..
                                  ......
                                  ...#..";

    const TEST_INPUT_BIG: &str = "..........
                                 .|.F..|...
                                 ..|....-..
                                 ...L.F-..J
                                 L...#...-.
                                 .....-...|
                                 ..7#L..|..
                                 |.........
                                 ..||..-.-.
                                 ..........";

    #[test]
    fn test_a() {
        for (input, expected) in [
            (TEST_INPUT_SMALL, 50104),
            (TEST_INPUT_MED, 290521),
            (TEST_INPUT_BIG, 1853455),
        ] {
            let lines: Vec<_> = input.lines().map(|l| l.trim().to_string()).collect();
            assert_eq!(part_a(lines.as_slice()), expected);
        }
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT_BIG
            .lines()
            .map(|l| l.trim().to_string())
            .collect();
        assert_eq!(part_b(lines.as_slice()), 2663193);
    }
}
