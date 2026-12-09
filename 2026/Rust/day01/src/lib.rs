pub const INPUT: &str = include_str!("../input.txt");
pub const SAMPLE: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

pub mod part1;
pub mod part2;

#[tracing::instrument(name = "parse", skip(input))]
pub fn parse_input(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|line| line.parse().unwrap())
        .collect()
}
