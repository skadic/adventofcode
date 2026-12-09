fn main() {
    divan::main();
}


#[divan::bench]
fn part2() {
    day23::part2::process().unwrap();
}

