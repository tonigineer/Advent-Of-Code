//! # Fulminating Farmland
//!
//! I'd like to get rid of the HashMap in Part 1.

use std::collections::HashMap;

pub fn parse(input: &str) -> &str {
    input.trim()
}

pub fn part1(input: &str) -> u64 {
    let order = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    input
        .chars()
        .fold(('r', 0), |acc, x| {
            let new_dist = (order[&x] as i64 - order[&acc.0] as i64).rem_euclid(6);
            let dist = acc.1 + if &x == &acc.0 { 6 } else { new_dist };
            (x, dist)
        })
        .1 as u64
}

pub fn part2(input: &str) -> u64 {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    ['v', 'b', 'g', 'y', 'o']
        .iter()
        .fold((counts[&'r'] * 6, 1), |acc, x| {
            let Some(n) = counts.get(&x) else {
                return (acc.0, acc.1 + 1);
            };
            (acc.0 + n * 6 - acc.1, 1)
        })
        .0 as u64
}
