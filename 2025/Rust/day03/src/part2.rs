use tracing::info;

use crate::{INPUT, parse_input};

#[tracing::instrument(name = "part2", parent=None)]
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

#[tracing::instrument(ret)]
fn max_joltage(bank: &[usize]) -> usize {
    let mut start = 0;
    let mut end = bank.len() - 11;
    let mut digits = Vec::with_capacity(12);
    let mut current_bank = &bank[start..end];
    for _ in 0..12 {
        let (index, &digit) = current_bank
            .iter()
            .enumerate()
            // We reverse the iterator, because max_by_key returns the last occurrence of the max element. We need the first occurrence tho
            .rev()
            .max_by_key(|&(_, &value)| value)
            .unwrap();
        digits.push(digit);
        start += index + 1;
        end += 1;
        if start >= bank.len() || end > bank.len() {
            break;
        }
        current_bank = &bank[start..end];
    }

    digits.into_iter().fold(0, |acc, next| acc * 10 + next)
}

#[cfg(test)]
#[test]
fn part2() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
