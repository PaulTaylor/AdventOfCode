use humantime::format_duration;
use itertools::Itertools;
use regex::Regex;
use std::{
    cell::LazyCell,
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

const ROOM_PATTERN: LazyCell<Regex> =
    LazyCell::new(|| Regex::new("^Room \"([A-Za-z0-9])\":$").unwrap());

fn parse(lines: &[String]) -> Vec<(String, Vec<String>, Vec<String>)> {
    let it = &mut lines.into_iter();
    let mut out = vec![];

    while let Some(room_line) = it.next() {
        let id_caps = ROOM_PATTERN.captures(room_line).unwrap();
        let room_id = id_caps.get(1).unwrap().as_str();

        let _blank = it.next();

        let recursive_grid = it.take_while(|l| !l.is_empty()).cloned().collect_vec();
        let mundane_grid = it.take_while(|l| !l.is_empty()).cloned().collect_vec();

        let _blank = it.next();

        out.push((room_id.to_string(), recursive_grid, mundane_grid));
    }

    out
}

fn find_doors(room_id: &String, grid: &[String]) -> (String, [(isize, isize); 4]) {
    let mut out = [(isize::MAX, isize::MAX); 4];

    for (row, line) in grid.iter().enumerate() {
        for (col, c) in line.char_indices() {
            if row == 0 && c == '.' {
                out[0] = (row as isize, col as isize);
            }
            if col == 0 && c == '.' {
                out[1] = (row as isize, col as isize);
            }
            if col == (grid[0].len() - 1) && c == '.' {
                out[2] = (row as isize, col as isize);
            }
            if row == (grid.len() - 1) && c == '.' {
                out[3] = (row as isize, col as isize);
            }
        }
    }
    (room_id.to_string(), out)
}

fn solve_mundane(room_id: &String, grid: &[String]) -> (String, [[usize; 4]; 4]) {
    let (_, doors) = find_doors(room_id, grid);

    let grid: HashMap<_, _> = grid
        .into_iter()
        .enumerate()
        .flat_map(|(row, l)| {
            l.char_indices()
                .map(move |(col, c)| ((row as isize, col as isize), c))
        })
        .collect();

    let mut out = [[usize::MAX; 4]; 4];

    for (si, start) in doors.into_iter().enumerate() {
        let mut queue = VecDeque::from_iter([(start, 0usize)]);
        let mut seen = HashSet::new();
        while let Some((next, dist)) = queue.pop_front() {
            if seen.contains(&next) {
                continue;
            }
            seen.insert(next);

            if let Some(ni) = doors.iter().position(|x| x == &next) {
                out[si][ni] = dist;
            }

            let (row, col) = next;
            for (dr, dc) in [(-1, 0), (0, 1), (0, -1), (1, 0)] {
                if let Some('.') = grid.get(&(row + dr, col + dc)) {
                    queue.push_back(((row + dr, col + dc), dist + 1));
                }
            }
        }
    }
    (room_id.to_string(), out)
}

fn compute_room(
    grid: &[String],
    rooms: &HashMap<String, [[usize; 4]; 4]>,
    doors: &[(isize, isize)],
) -> [[usize; 4]; 4] {
    const DOOR_DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, -1), (0, 1), (1, 0)];
    const OPPOSITE_DOOR: [usize; 4] = [3, 2, 1, 0];

    let grid_size = grid.len();
    // The effective door of the composed room sits at the same position as a
    // mundane room's door, which is also the cell containing it in the template
    let node_from_door =
        |pos: &(isize, isize), door_index: usize| (pos.0 as usize, pos.1 as usize, door_index);

    let mut out = [[usize::MAX; 4]; 4];

    for (start_door, start_pos) in doors.iter().enumerate() {
        let start = node_from_door(start_pos, start_door);
        let mut dist = HashMap::from([(start, 0usize)]);
        let mut heap = std::collections::BinaryHeap::from([std::cmp::Reverse((0usize, start))]);

        while let Some(std::cmp::Reverse((steps, node))) = heap.pop() {
            if dist[&node] < steps {
                continue;
            }

            let (y, x, current_door) = node;
            let mut edges = Vec::new();

            let room_type = grid[y].chars().nth(x).unwrap();
            let room = &rooms[&room_type.to_string()];
            for end_door in 0..4 {
                if end_door == current_door {
                    continue;
                }
                let len = room[current_door][end_door];
                if len != usize::MAX {
                    edges.push((steps + len, (y, x, end_door)));
                }
            }

            let (dy, dx) = DOOR_DIRECTIONS[current_door];
            let (ny, nx) = (y as isize + dy, x as isize + dx);
            if ny >= 0 && nx >= 0 && ny < grid_size as isize && nx < grid_size as isize {
                edges.push((
                    steps + 1,
                    (ny as usize, nx as usize, OPPOSITE_DOOR[current_door]),
                ));
            }

            for (next_steps, next) in edges {
                if dist.get(&next).map_or(true, |&old| next_steps < old) {
                    dist.insert(next, next_steps);
                    heap.push(std::cmp::Reverse((next_steps, next)));
                }
            }
        }

        for (end_door, end_pos) in doors.iter().enumerate() {
            out[start_door][end_door] = dist
                .get(&node_from_door(end_pos, end_door))
                .copied()
                .unwrap_or(usize::MAX);
        }
    }

    out
}

fn part_a(lines: &[String]) -> usize {
    let input = parse(lines);

    // Find doors
    let doors: HashMap<_, _> = input.iter().map(|(id, _, m)| find_doors(id, m)).collect();

    // Validate that all doors are in the same place
    let unique_doors: HashSet<(isize, isize)> =
        HashSet::from_iter(doors.values().flatten().copied());
    assert!(
        unique_doors.len() == 4,
        "Room doors are not always in the same relative location!"
    );
    let doors = doors.get("T").unwrap();

    // Solve each mundane room first
    let mundane_distances: HashMap<_, _> = input
        .iter()
        .map(|(id, _, m)| solve_mundane(id, m))
        .collect();

    let mut previous_level = mundane_distances;
    for _level in 0..=8 {
        let mut this_level = HashMap::new();
        for (room, recursive, _) in &input {
            this_level.insert(
                room.to_string(),
                compute_room(&recursive, &previous_level, doors),
            );
        }
        previous_level = this_level
    }

    previous_level["T"][1][2]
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
    let end = Instant::now();

    println!("Run took {}", format_duration(end - start));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = include_str!("../../data/day_12_test.txt");

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), 19472200);
    }
}
