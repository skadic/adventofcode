pub const INPUT: &str = include_str!("../input.txt");
pub const SAMPLE: &str = "987654321111111
811111111111119
234234234234278
818181911112111";

pub mod part1;
pub mod part2;

#[tracing::instrument(name = "parse", skip(input))]
pub fn parse_input(input: &str) -> Vec<Vec<usize>> {
    input
        .lines()
        .map(str::trim)
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as usize)
                .collect()
        })
        .collect()
}
