use tracing::info;

use crate::{parse_input, INPUT, SAMPLE};

#[tracing::instrument(name = "part2", parent=None)]
pub fn process() -> miette::Result<()> {
    let input = parse_input(INPUT);
    let max = input.iter().copied().max().unwrap();
    let mut count = (0..=max).map(|i| (i, 0usize)).collect::<Vec<_>>();
    input.iter().for_each(|&i| count[i] = (i, count[i].1 + 1));
    count.sort_unstable_by_key(|&(_, cnt)| cnt);
    // Remove numbers from the list that don't show up in the input at all
    let count = count
        .into_iter()
        .filter(|&(_, cnt)| cnt > 0)
        .collect::<Vec<_>>();

    let result: usize = count[..3].iter().map(|&(val, _)| val).product();

    info!(result);

    Ok(())
}

#[cfg(test)]
#[test]
fn part2() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
