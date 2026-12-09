pub const INPUT: &str = include_str!("../input.txt");
pub const SAMPLE: &str = "obbvb";
pub const SAMPLE2: &str = "rybryb";

pub mod part1;
pub mod part2;

#[repr(u8)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    pub fn dist_next_of_color(self, next: Self) -> usize {
        let current = self as usize;
        let next = next as usize;

        if next <= current {
            next + 6 - current
        } else {
            next - current
        }
    }
}

impl From<char> for Waypoint {
    fn from(s: char) -> Self {
        let s = s.to_lowercase().next().unwrap();
        match s {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("invalid waypoint: {s}"),
        }
    }
}

#[tracing::instrument(name = "parse", skip(input))]
pub fn parse_input(input: &str) -> Vec<Waypoint> {
    input.trim().chars().map(|c| c.into()).collect()
}
