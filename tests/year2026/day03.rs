use aoc::year2026::day03::*;

const EXAMPLE: &str = "#####
#####
#####
#####
#####";

const EXAMPLE_2: &str = "#######
#######
#######
#######
#######
#######
#######";


#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 30);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE_2);
    assert_eq!(part2(&input), 196);
}
