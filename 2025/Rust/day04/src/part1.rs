use crate::{INPUT, SAMPLE, Slot, parse_input};
use itertools::Itertools;
use tracing::info;

#[tracing::instrument(name = "part1", parent=None)]
pub fn process() -> miette::Result<()> {
    let input = parse_input(INPUT);

    let mut counts = vec![vec![0usize; input[0].len()]; input.len()];
    for (y, row) in input.iter().map(Vec::as_slice).enumerate() {
        for (x, &slot) in row.iter().enumerate() {
            if slot != Slot::Paper {
                continue;
            }

            (-1..=1)
                .cartesian_product(-1..=1)
                .filter(|&(x, y)| x != 0 || y != 0)
                .map(|(dx, dy)| ((x as i32 + dx) as usize, (y as i32 + dy) as usize))
                .for_each(|(x, y)| {
                    if let Some(count) = counts.get_mut(y).and_then(|row| row.get_mut(x)) {
                        *count += 1
                    }
                })
        }
    }

    let result = (0..counts[0].len()).cartesian_product(0..counts.len())
        .filter(|&(x, y)| input[y][x] == Slot::Paper)
        .filter(|&(x, y)| counts[y][x] < 4)
        .count();

    info!(result);

    Ok(())
}

#[cfg(test)]
#[test]
fn part1() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
