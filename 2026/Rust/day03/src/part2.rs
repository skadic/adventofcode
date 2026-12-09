use std::collections::BTreeSet;

use tracing::info;

use crate::{INPUT, parse_input};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pos(usize, usize);

impl PartialOrd for Pos {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.1.partial_cmp(&other.1) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.0.partial_cmp(&other.0)
    }
}

impl Ord for Pos {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

#[tracing::instrument(name = "part2", parent=None)]
pub fn process() -> miette::Result<()> {
    let input = parse_input(INPUT);
    let mut trees = input
        .into_iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.into_iter()
                .enumerate()
                .filter(|&(_, has_tree)| has_tree)
                .map(move |(x, _)| Pos(x, y))
        })
        .collect::<BTreeSet<_>>();

    let mut count = 0usize;
    while let Some(first_corner @ Pos(x1, y1)) = trees.pop_first() {
        count += trees
            .iter()
            .copied()
            .filter(|&Pos(x2, y2)| x2 > x1 && y2 >= y1)
            .filter(|&second_corner| check_if_square(&trees, first_corner, second_corner))
            .count();
    }

    info!(count);

    Ok(())
}

fn check_if_square(trees: &BTreeSet<Pos>, Pos(x1, y1): Pos, Pos(x2, y2): Pos) -> bool {
    let x_size = x2 - x1;
    let y_size = y2 - y1;

    let third @ Pos(x3, y3) = Pos(x2.wrapping_sub(y_size), y2 + x_size);
    let fourth = Pos(x3.wrapping_sub(x_size), y3.wrapping_sub(y_size));

    let result = trees.contains(&third) && trees.contains(&fourth);
    result
}

#[cfg(test)]
#[test]
fn part2() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
