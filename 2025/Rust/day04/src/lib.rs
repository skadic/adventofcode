pub const INPUT: &str = include_str!("../input.txt");
pub const SAMPLE: &str = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

pub mod part1;
pub mod part2;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Slot {
    Paper,
    Nothing,
}

#[tracing::instrument(name = "parse", skip(input))]
pub fn parse_input(input: &str) -> Vec<Vec<Slot>> {
    input
        .lines()
        .map(str::trim)
        .map(|line| {
            line.chars()
                .map(|c| if c == '@' { Slot::Paper } else { Slot::Nothing })
                .collect()
        })
        .collect()
}
