use aoc::year2026::day02::*;

const EXAMPLE: &str = "obbvb";
const EXAMPLE_2: &str = "rrbbyy";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 16);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE_2);
    assert_eq!(part2(&input), 32);
}
