use tracing::info;

use crate::{INPUT, parse_input};

#[tracing::instrument(name = "part1", parent=None)]
pub fn process() -> miette::Result<()> {
    let input = parse_input(INPUT);

    let result = input
        .iter()
        .map(Vec::as_slice)
        .map(max_joltage)
        .sum::<usize>();

    info!(result);

    Ok(())
}

fn max_joltage(bank: &[usize]) -> usize {
    let (msd_idx, &msd) = bank[..bank.len() - 1]
        .iter()
        .enumerate()
        // We reverse the iterator, because max_by_key returns the last occurrence of the max element. We need the first occurrence tho
        .rev()
        .max_by_key(|&(_, &value)| value)
        .unwrap();
    let lsd = bank[msd_idx + 1..].iter().max().unwrap();
    10 * msd + lsd
}

#[cfg(test)]
#[test]
fn part1() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
