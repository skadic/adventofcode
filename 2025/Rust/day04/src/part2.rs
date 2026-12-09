use itertools::Itertools;
use tracing::info;

use crate::{SAMPLE, Slot, parse_input};

#[tracing::instrument(name = "part2", parent=None)]
pub fn process() -> miette::Result<()> {
    let mut input = parse_input(SAMPLE);

    let mut count = 0usize;
    (0..input[0].len())
        .cartesian_product(0..input.len())
        .sorted_by(|&(x1, y1), &(x2, y2)| (x1 + y1).cmp(&(x2 + y2)).then(x1.min(y1).cmp(&x2.min(y2))))
        .for_each(|(x, y)| {
            let slot = input[y][x];
            if slot != Slot::Paper {
                return;
            }

            let num_surrounding = (-1..=1)
                .cartesian_product(-1..=1)
                .filter(|&(x, y)| x != 0 || y != 0)
                .map(|(dx, dy)| ((x as i32 + dx) as usize, (y as i32 + dy) as usize))
                .filter_map(|(x, y)| {
                    input.get(y).and_then(|row| row.get(x)).filter(|&&slot| slot == Slot::Paper)
                })
                .count();

            if num_surrounding < 4 {
                input[y][x] = Slot::Nothing;
                count += 1;
            }
        });

    info!(result = count);

    Ok(())
}

#[cfg(test)]
#[test]
fn part2() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
