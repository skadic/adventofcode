use std::collections::HashMap;

use itertools::Itertools;

pub const INPUT: &str = include_str!("../input.txt");
pub const SAMPLE: &str = "kh-tc
qp-kh
de-cg
ka-co
yn-aq
qp-ub
cg-tb
vc-aq
tb-ka
wh-tc
yn-cg
kh-ub
ta-co
de-co
tc-td
tb-wq
wh-td
ta-ka
td-qp
aq-cg
wq-ub
ub-vc
de-ta
wq-aq
wq-vc
wh-yn
ka-de
kh-ta
co-tc
wh-qp
tb-vc
td-yn";

pub mod part1;
pub mod part2;

#[tracing::instrument(name = "parse", skip(input))]
pub fn parse_input(input: &str) -> HashMap<String, Vec<String>> {
    input
        .lines()
        .map(str::trim)
        .flat_map(|line| line.split("-"))
        .map(str::to_owned)
        .tuples()
        .flat_map(|(l, r)| [(l.clone(), r.clone()), (r, l)])
        .into_group_map()
}
