use std::collections::HashMap;

use tracing::info;

use crate::{INPUT, parse_input};

#[tracing::instrument(name = "part1", parent=None)]
pub fn process() -> miette::Result<()> {
    let input = parse_input(INPUT);

    // Positions of all trees in the current row. These are possible top left and right corners of trees respectively
    let mut row_candidates = Vec::with_capacity(input[0].len());
    // Positions where we expect bottom left corners of a square to be
    // The value is a list of all sizes of squares that might have a bottom left corner at that position
    let mut candidates_bottom_left = HashMap::new();
    // Positions, where we expect bottom right cornes of a square to be
    // The value is the number of squares that are "waiting" for this position to be their bottom right corner
    let mut candidates_bottom_right = HashMap::new();
    // Number of complete squares we have found
    let mut count = 0usize;

    for (y, row) in input.into_iter().enumerate() {
        for (x, has_tree) in row.into_iter().enumerate() {
            if !has_tree {
                candidates_bottom_left.remove(&(x, y));
                candidates_bottom_right.remove(&(x, y));
                continue;
            }

            for &candidate_x in &row_candidates {
                let size = x - candidate_x;
                // We expect here to be a tree, if we want the two candidates from this row to be a square
                // We save the size the expected square would have
                candidates_bottom_left
                    .entry((candidate_x, y + size))
                    .or_insert_with(|| vec![])
                    .push(size);
            }

            // We check if some possible squares this position could be the bottom left corner for
            if let Some(square_sizes) = candidates_bottom_left.remove(&(x, y)) {
                for size in square_sizes {
                    *candidates_bottom_right
                        .entry((x + size, y))
                        .or_insert(0usize) += 1;
                }
            }

            // We check if we can complete some squares at this position
            if let Some(amount_of_finished_squares) = candidates_bottom_right.remove(&(x, y)) {
                count += amount_of_finished_squares;
            }

            row_candidates.push(x);
        }
        row_candidates.clear();
    }

    info!(count);

    Ok(())
}

#[cfg(test)]
#[test]
fn part1() -> miette::Result<()> {
    tracing_subscriber::fmt().compact().without_time().init();
    process()
}
