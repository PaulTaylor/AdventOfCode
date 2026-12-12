use humantime::format_duration;
use indicatif::*;
use regex::Regex;
use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
struct Thing {
    id: usize,
    row: isize,
    col: isize,
}

impl Thing {
    fn move_by(&self, (drow, dcol): (isize, isize)) -> Thing {
        Thing {
            id: self.id,
            row: self.row + drow,
            col: self.col + dcol,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Grid {
    robots: Vec<Thing>,
    shelters: Vec<Thing>,
    crystals: HashSet<(isize, isize)>,
    width: usize,
    height: usize,
}

impl Grid {
    fn new() -> Grid {
        Grid {
            robots: vec![],
            shelters: vec![],
            crystals: HashSet::new(),
            height: 0,
            width: 0,
        }
    }

    fn broadcast(&self, delta: (isize, isize)) -> Grid {
        let mut new_grid = self.clone();
        for i in 0..self.robots.len() {
            let old_robot = new_grid.robots[i];
            let moved_robot = old_robot.move_by(delta);

            let new_robot = if new_grid
                .crystals
                .contains(&(moved_robot.row, moved_robot.col))
            {
                old_robot // Don't move - we hit a crystal XXX: maybe another robot?
            } else if new_grid
                .robots
                .iter()
                .find(|or| (or.row, or.col) == (moved_robot.row, moved_robot.col))
                .is_some()
            {
                old_robot // Hit another robot
            } else {
                moved_robot
            };

            new_grid.robots[i] = new_robot;
        }
        new_grid
    }
}

impl PartialOrd for Grid {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Grid {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.robots.iter().cmp(other.robots.iter())
    }
}

impl std::hash::Hash for Grid {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.robots.hash(state);
    }
}

fn _print_grid(grid: &Grid) {
    let robot_pos: HashSet<_> = grid.robots.iter().map(|r| (r.row, r.col)).collect();
    let shelter_pos: HashSet<_> = grid.shelters.iter().map(|r| (r.row, r.col)).collect();

    for row in 0..grid.height {
        for col in 0..grid.width {
            let is_crystal = grid.crystals.contains(&(row as isize, col as isize));
            let is_robot = robot_pos.contains(&(row as isize, col as isize));
            let is_shelter = shelter_pos.contains(&(row as isize, col as isize));

            if is_shelter {
                print!("S");
            } else if is_robot {
                print!("@")
            } else if is_crystal {
                print!("#")
            } else {
                print!(".")
            }
        }
        println!()
    }
}

fn parse(lines: &[String]) -> Vec<Grid> {
    let mut grids = vec![Grid::new()];
    let mut row = 0;
    for line in lines {
        if line == "" {
            grids.push(Grid::new());
            row = 0;
        } else {
            let mut grid = grids.pop().unwrap();

            grid.width = grid.width.max(line.len());
            grid.height += 1;

            for (col, c) in line.char_indices() {
                match c {
                    '#' => {
                        grid.crystals.insert((row, col as isize));
                    }
                    '@' => {
                        grid.robots.push(Thing {
                            id: grid.robots.len(),
                            row,
                            col: col as isize,
                        });
                    }
                    'S' => {
                        grid.shelters.push(Thing {
                            id: grid.shelters.len(),
                            row,
                            col: col as isize,
                        });
                    }
                    '.' => {}
                    x => unreachable!("Unknown grid char {x}"),
                };
            }
            grids.push(grid);
            row += 1;
        }
    }

    grids
}

fn compute_distances(grid: &Grid) -> Vec<HashMap<(isize, isize), usize>> {
    let mut shelter_distance_lookups = vec![];
    for Thing { id: _id, row: sr, col: sc } in &grid.shelters {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::from_iter([((*sr, *sc), 0usize)]);

        while let Some((r, dist)) = queue.pop_front() {
            if distances.contains_key(&r) {
                continue;
            }
            distances.insert(r, dist);

            for (delta_r, delta_c) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let new_r = (r.0 + delta_r, r.1 + delta_c);
                if !grid.crystals.contains(&new_r) {
                    queue.push_back((new_r, dist + 1));
                }
            }
        }

        shelter_distance_lookups.push(distances)
    }
    shelter_distance_lookups
}

fn part_a(lines: &[String]) -> usize {
    let grids = parse(lines);
    let mut acc = 1;
    for grid in grids {
        // As robot-shelter is a 1:1 mapping we only need to compute the distance
        let distances = compute_distances(&grid);
        let mut grid_total = 0;
        for (i, Thing { id: _id, row, col }) in grid.robots.iter().enumerate() {
            // need to get the distance
            grid_total += distances[i]
                .get(&(*row, *col))
                .expect(&format!("Distance not computed to {row},{col}"));
        }
        acc *= grid_total
    }
    acc
}

fn distance_heuristic(grid: &Grid, distances: &[HashMap<(isize, isize), usize>]) -> usize {
    let mut acc = 0;
    for i in 0..grid.robots.len() {
        let robot = grid.robots[i];
        acc = acc.max(distances[i][&(robot.row, robot.col)]);
    }
    acc
}

fn part_b(lines: &[String]) -> usize {
    let grids = parse(lines);
    let mut acc = 1;
    'outer: for grid in grids.into_iter().progress() {
        let mut history = HashSet::new();
        let mut queue = BTreeSet::new();

        let distances = compute_distances(&grid);

        queue.insert((distance_heuristic(&grid, &distances), 0, grid));

        while let Some((_h, i_count, grid)) = queue.pop_first() {
            if history.contains(&grid) {
                continue;
            }
            history.insert(grid.clone());

            if grid
                .robots
                .iter()
                .zip(&grid.shelters)
                .all(|(r, s)| *r == *s)
            {
                acc *= i_count;
                continue 'outer;
            }

            for delta in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let new_grid = grid.broadcast(delta);
                queue.insert((
                    i_count + 1 + distance_heuristic(&new_grid, &distances),
                    i_count + 1,
                    new_grid,
                ));
            }
        }
    }
    acc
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

    const TEST_INPUT: &str = include_str!("../../data/day_10_test.txt");

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), 48384);
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_b(lines.as_slice()), 21 * 16 * 34);
    }
}
