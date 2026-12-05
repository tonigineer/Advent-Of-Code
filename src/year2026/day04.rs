//! Day 4: Perilous Pier
//!
//! Space and time complexity through the roof.

use std::collections::{HashMap, HashSet};

pub fn parse(input: &str) -> &str {
    input.trim()
}

pub fn part1(input: &str) -> u64 {
    let mut num_sub_len = 0;
    'lines: for line in input.lines() {
        'substring: for len_sub in 0..line.chars().count() {
            let mut map: HashMap<usize, HashSet<char>> = HashMap::new();
            // Create sets for substring indices positions.
            for i in 0..=len_sub {
                map.insert(i, HashSet::new());
            }

            // Iterate over barcode and add chars to set at indices.
            for (i, c) in line.chars().enumerate() {
                let idx = i.rem_euclid(map.len());
                    map.entry(idx).and_modify(|e| {
                    e.insert(c);
                });
            }

            // Check if only one unique char is in set.
            for val in map.values_mut() {
                val.remove(&'?');
                if val.len() > 1 {
                    continue 'substring;
                }
            }

            num_sub_len += map.len();
            continue 'lines;
        }
    }
    num_sub_len as u64
}

pub fn part2(input: &str) -> u64 {
    part1(&input.replace("\n", ""))
}
