use tracing::info;

use crate::{INPUT, Waypoint, parse_input};

#[tracing::instrument(name = "part1", parent=None)]
pub fn process() -> miette::Result<()> {
    let input = parse_input(INPUT);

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
fn part1() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
