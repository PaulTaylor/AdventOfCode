use humantime::format_duration;
use regex::Regex;
use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

fn parse(lines: &[String]) -> HashMap<isize, HashSet<isize>> {
    let mut adj: HashMap<isize, HashSet<isize>> = HashMap::new();
    for line in lines {
        let mut parts = line.split(&['-', ',']);
        let src = parts.next().and_then(|s| s.parse().ok()).unwrap();
        for tgt_str in parts {
            let tgt = tgt_str.parse().unwrap();
            // forward
            adj.entry(src)
                .and_modify(|l| {
                    l.insert(tgt);
                })
                .or_insert(HashSet::from_iter([tgt]));

            // backward
            adj.entry(tgt)
                .and_modify(|l| {
                    l.insert(src);
                })
                .or_insert(HashSet::from_iter([src]));
        }
    }
    adj
}

fn part_a(lines: &[String]) -> isize {
    let mut adj = parse(lines);

    // Repeatedly remove nodes that have degree < 4 until there's one left
    while adj.len() > 1 {
        let to_remove: Vec<_> = adj
            .iter()
            .filter_map(|(src, tgts)| if tgts.len() < 4 { Some(src) } else { None })
            .copied()
            .collect();

        // Delete forward links
        to_remove.iter().for_each(|n| {
            adj.remove(n);
        });

        // Delete Backward links
        for n in to_remove {
            for tgts in adj.values_mut() {
                tgts.remove(&n);
            }
        }
    }

    *adj.keys().next().unwrap()
}

fn get_distances(adj: &HashMap<isize, HashSet<isize>>, u: isize) -> HashMap<isize, isize> {
    let mut queue = BinaryHeap::new();
    queue.push((0isize, u));

    let mut distances = HashMap::new();

    while let Some((dist, x)) = queue.pop() {
        if distances.contains_key(&x) {
            continue;
        }

        distances.insert(x, -dist);

        for neighbour in adj.get(&x).unwrap() {
            queue.push((dist - 1, *neighbour));
        }
    }

    assert!(distances.len() == adj.len());
    assert!(distances[&u] == 0);

    return distances;
}

fn part_b(lines: &[String], target: isize, seeds: &[(isize, (isize, isize))]) -> String {
    let adj = parse(lines);

    // Identify the corners
    let mut corners: Vec<_> = adj
        .iter()
        .filter_map(|(id, n)| if n.len() == 2 { Some(id) } else { None })
        .collect();

    let distances_a = get_distances(&adj, *corners[0]);

    corners.sort_by_key(|k| distances_a.get(k).unwrap());

    let corner_a = *corners[0];
    let corner_b = *corners[corners.len() - 1]; // Opposite corner
    let corner_c = *corners[1];
    let _corner_d = *corners[2];

    let distances_c = get_distances(&adj, corner_c);

    // Initialise storage for coordinates
    let mut coords = HashMap::new();

    // Pick a seed to start working towards C
    let mut poss_cur = Some(corner_a);
    let (mut cx, mut cy) = (0, 0);

    while let Some(row_start) = poss_cur {
        while let Some(cur) = poss_cur {
            // Inserted the current coordinate
            coords.insert(cur, (cx, cy));

            if cur == corner_c {
                break;
            }

            // Update the target_distance and next coord to be inserted
            let target_distance = distances_c[&cur] - 1;
            cx += 1;

            // find the next neighbour that is the next distance step closer to C
            let neighbours = adj.get(&cur).unwrap();
            poss_cur = neighbours
                .iter()
                .find(|n| !coords.contains_key(n) && distances_c[n] == target_distance)
                .copied();
        }

        // Who is the start of the next row
        let rs_neighbours = adj.get(&row_start).unwrap();
        poss_cur = rs_neighbours
            .iter()
            .find(|y| !coords.contains_key(y))
            .copied();

        // Update coordinates for first cell of next row
        cy += 1;
        cx = 0;
    }

    // All of the cells should now have coordinates - now we translate/rotate/flip the board
    // so that the specified coords match up

    let d = coords.get(&corner_b).unwrap().0 - 1;
    let rot_flips: Vec<Box<dyn Fn((isize, isize), isize) -> (isize, isize)>> = vec![
        Box::new(|(x, y), _| (x, y)),         // identity
        Box::new(|(x, y), d| (y, d - x)),     // 90°
        Box::new(|(x, y), d| (d - x, d - y)), // 180°
        Box::new(|(x, y), d| (d - y, x)),     // 270°
        Box::new(|(x, y), d| (d - x, y)),     // flip vertical
        Box::new(|(x, y), _| (y, x)),         // flip main diagonal
        Box::new(|(x, y), d| (x, d - y)),     // flip horizontal
        Box::new(|(x, y), d| (d - y, d - x)), // flip anti-diagonal
    ];

    for f in &rot_flips {
        let transformed: HashMap<isize, (isize, isize)> = coords
            .iter()
            .map(|(&id, &(x, y))| (id, f((x, y), d)))
            .collect();

        // translate, compare with seeds
        let (seed_untrans_x, seed_untrans_y) = *transformed.get(&seeds[0].0).unwrap();
        let (seed_x, seed_y) = seeds[0].1;
        let (dx, dy) = (seed_x - seed_untrans_x, seed_y - seed_untrans_y);

        let translated: HashMap<_, _> = transformed
            .iter()
            .map(|(k, (x, y))| (k, (x + dx, y + dy)))
            .collect();

        if seeds
            .iter()
            .all(|(s, s_coord)| translated.get(s).unwrap() == s_coord)
        {
            let (tx, ty) = translated.get(&target).unwrap();
            return format!("{tx},{ty}");
        }
    }

    panic!("No rotation/flip contained the correct coordinates :(");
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

    println!(
        "Part B result = {}",
        part_b(
            lines.as_slice(),
            2026,
            &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]
        )
    );
    let end = Instant::now();

    println!("Run took {}", format_duration(end - start));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "7-8
                              6-9,8
                              1-4,6
                              5-7,6,2
                              9-2,4
                              3-1
                              8-3";

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), 6);
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(
            part_b(
                lines.as_slice(),
                7,
                &[(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]
            ),
            "12,22"
        );
    }
}
