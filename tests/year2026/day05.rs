use aoc::year2026::day05::*;

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 4268);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 35332647);
}
