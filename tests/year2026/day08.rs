use aoc::year2026::day08::*;

const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), dceacbed);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 42);
}
