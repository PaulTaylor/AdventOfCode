use humantime::format_duration;
use regex::Regex;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type AResult<T> = anyhow::Result<T>;

const ALL_COLORS: &str = "roygbv";

fn do_line(line: &String) -> usize {
    'prefix: for l in 1..line.len() {
        let mut template: Vec<_> = (0..l).map(|_| ALL_COLORS.to_string()).collect();
        for (i, c) in line.char_indices() {
            let template_idx = i % l;

            if c == '?' {
                // No check necessary - wildcard
            } else if template[template_idx].contains(c) {
                // restrict the template
                template[template_idx] = format!("{c}");
            } else if !template[template_idx].contains(c) {
                // Broken chain - next prefix length
                continue 'prefix;
            }
        }

        return template.len();
    }

    return line.len();
}

fn part_a(lines: &[String]) -> usize {
    lines.iter().map(do_line).sum()
}

fn part_b(lines: &[String]) -> usize {
    do_line(&lines.join(""))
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

    const TEST_INPUT: &str = "rgbrgbrgbr
                              ?rv
                              o??v???y
                              ??bg?v??
                              ??b?????
                              ???
                              rrrrrrrb";

    #[test]
    fn test_a() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_a(lines.as_slice()), 24);
    }

    #[test]
    fn test_b() {
        let lines: Vec<_> = TEST_INPUT.lines().map(|l| l.trim().to_string()).collect();
        assert_eq!(part_b(lines.as_slice()), 193050);
    }
}
