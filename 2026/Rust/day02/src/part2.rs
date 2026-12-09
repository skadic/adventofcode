use tracing::info;

use crate::{INPUT, Waypoint, parse_input};

#[tracing::instrument(name = "part2", parent=None)]
pub fn process() -> miette::Result<()> {
    let mut input = parse_input(INPUT);

    // All reds first, then all others sorted in inverse order
    input.sort_by_key(|&v| {
        if v == Waypoint::Red {
            -10
        } else {
            -(v as isize)
        }
    });

    let (_, result) = input.into_iter().fold(
        (Waypoint::Red, 0usize),
        |(current, traveled_distance), next| {
            (next, traveled_distance + current.dist_next_of_color(next))
        },
    );

    info!(result);
    Ok(())
}

#[cfg(test)]
#[test]
fn part2() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
