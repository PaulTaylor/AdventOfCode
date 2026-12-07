use humantime::format_duration;
use regex::{Regex, regex};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};
use z3::{
    SatResult, Solver,
    ast::{Bool, Int, Real},
};

type AResult<T> = anyhow::Result<T>;

#[derive(Clone, Debug)]
enum Instruction {
    Absolute {
        key: String,
        x: isize,
        y: isize,
    },
    Relative {
        key: String,
        x: isize,
        y: isize,
        anchor: String,
    },
    Between {
        key: String,
        a: String,
        b: String,
    },
}

fn parse_line(x: &String) -> Instruction {
    let r_abs_coords = regex!(r"^([A-Z]+) is at ([0-9]+),([0-9]+)$");
    let r_rel_coords = regex!(r"^([A-Z]+) is ([-+][0-9]+),([-+][0-9]+) from ([A-Z]+)$");
    let r_between = regex!("^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$");

    if let Some(caps) = r_abs_coords.captures(x) {
        let key = caps.get(1).unwrap().as_str().to_string();
        let x = caps.get(2).and_then(|x| x.as_str().parse().ok()).unwrap();
        let y = caps.get(3).and_then(|x| x.as_str().parse().ok()).unwrap();
        Instruction::Absolute { key, x, y }
    } else if let Some(caps) = r_rel_coords.captures(x) {
        let key = caps.get(1).unwrap().as_str().to_string();
        let x = caps.get(2).and_then(|x| x.as_str().parse().ok()).unwrap();
        let y = caps.get(3).and_then(|x| x.as_str().parse().ok()).unwrap();
        let anchor = caps.get(4).unwrap().as_str().to_string();
        Instruction::Relative { key, x, y, anchor }
    } else if let Some(caps) = r_between.captures(x) {
        let key = caps.get(1).unwrap().as_str().to_string();
        let a = caps.get(2).unwrap().as_str().to_string();
        let b = caps.get(3).unwrap().as_str().to_string();
        Instruction::Between { key, a, b }
    } else {
        panic!("Unknown instruction: {:?}", x);
    }
}

fn parse(lines: &[String]) -> Vec<Instruction> {
    lines.into_iter().map(parse_line).collect()
}

fn resolve(key: &String, instr: &mut HashMap<String, Instruction>) -> (isize, isize) {
    match instr.get(key).cloned() {
        Some(Instruction::Absolute { key, x, y }) => {
            return (x, y);
        }
        Some(Instruction::Between { key, a, b }) => {
            let (xa, ya) = resolve(&a, instr);
            let (xb, yb) = resolve(&b, instr);
            let (x, y) = (
                xb.abs_diff(xa).div_euclid(2) as isize + xa.min(xb),
                yb.abs_diff(ya).div_euclid(2) as isize + ya.min(yb),
            );
            instr.insert(key.to_string(), Instruction::Absolute { key, x, y });
            return (x, y);
        }
        Some(Instruction::Relative { key, x: rx, y: ry, anchor }) => {
            let (ax, ay) = resolve(&anchor, instr);
            let (x, y) = (ax + rx, ay + ry);
            instr.insert(key.to_string(), Instruction::Absolute { key, x, y });
            return (x, y);
        }

        x => {
            panic!("Something weird happened {x:?} with key={key}");
        }
    }
}

fn part_a(lines: &[String]) -> String {
    let mut instr = HashMap::from_iter(parse(lines).iter().map(|i| match i {
        Instruction::Absolute { key, x, y } => (key.to_string(), i.clone()),
        Instruction::Between { key, a, b } => (key.to_string(), i.clone()),
        Instruction::Relative { key, x, y, anchor } => (key.to_string(), i.clone()),
    }));
    let (x, y) = resolve(&"SHOVEL".to_string(), &mut instr);
    return format!("{x},{y}");
}

fn new_vars(key: &String) -> (Real, Real) {
    let zx = Real::new_const(format!("{key}_x"));
    let zy = Real::new_const(format!("{key}_y"));
    return (zx, zy);
}

fn part_b(lines: &[String]) -> String {
    // Lets break out the sat solvers!

    let solver = Solver::new();
    let mut coords = HashMap::new();

    for instr in parse(lines) {
        match instr {
            Instruction::Absolute { key, x, y } => {
                let (zx, zy) = coords.entry(key).or_insert_with_key(new_vars).clone();
                solver.assert(zx.eq(Real::from_rational(x as i64, 1)));
                solver.assert(zy.eq(Real::from_rational(y as i64, 1)));
            }
            Instruction::Relative { key, x, y, anchor } => {
                let (kx, ky) = coords.entry(key).or_insert_with_key(new_vars).clone();
                let (ax, ay) = coords.entry(anchor).or_insert_with_key(new_vars).clone();
                solver.assert((ax + (Real::from_rational(x as i64, 1))).eq(kx));
                solver.assert((ay + (Real::from_rational(y as i64, 1))).eq(ky));
            }
            Instruction::Between { key, a, b } => {
                let (kx, ky) = coords.entry(key).or_insert_with_key(new_vars).clone();
                let (ax, ay) = coords.entry(a).or_insert_with_key(new_vars).clone();
                let (bx, by) = coords.entry(b).or_insert_with_key(new_vars).clone();

                solver.assert((bx + &ax).eq(&kx + &kx));
                solver.assert((by + &ay).eq(&ky + &ky));
            }
        }
    }

    let (tx, ty) = coords.get("X").expect("The target variables do not exist");

    let [x, y] = solver
        .check_and_get_model([tx, ty], true)
        .expect("Failed to find solution");

    format!(
        "{},{}",
        x.as_rational().unwrap().0,
        y.as_rational().unwrap().0
    )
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

    const TEST_INPUT: &str = "A is at 10606,13707
                              B is +17,-161 from A
                              C is -91,+60 from D
                              E is at 10379,13888
                              G is +0,-0 from H
                              SHOVEL is between F and C
                              F is at 9960,13817
                              D is between E and B";

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), "10185,13797");
    }
}
