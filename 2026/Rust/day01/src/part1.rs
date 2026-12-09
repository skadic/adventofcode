use tracing::info;

use crate::{parse_input, INPUT, SAMPLE};

#[tracing::instrument(name = "part1", parent=None)]
pub fn process() -> miette::Result<()> {
    let input = parse_input(INPUT);
    let max = input.iter().copied().max().unwrap();
    let mut count = (0..=max).map(|i| (i, 0usize)).collect::<Vec<_>>();
    input.iter().for_each(|&i| count[i] = (i, count[i].1 + 1));
    count.sort_unstable_by_key(|&(_, cnt)| cnt);

    let result: usize = count[count.len() - 3..]
        .iter()
        .map(|&(val, _)| val)
        .product();

    info!(result);

    Ok(())
}

#[cfg(test)]
#[test]
fn part1() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
