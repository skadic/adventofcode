fn main() {
    divan::main();
}


#[divan::bench]
fn part2() {
    day03::part2::process().unwrap();
}

