//! # Dusty Shed
//!
//! Folding helped a lot.

use crate::common::parse::ParseInteger;

use itertools::Itertools;
use std::collections::HashMap;

type InputParsed = Vec<u64>;

pub fn parse(input: &str) -> InputParsed {
    input
        .parse_uint_iter::<u64>()
        .fold(HashMap::<u64, usize>::new(), |mut m, x| {
            *m.entry(x).or_default() += 1;
            m
        })
        .into_iter()
        .sorted_by_key(|m| m.1)
        .map(|m| m.0)
        .collect()
}

pub fn part1(input: &InputParsed) -> u64 {
    input.iter().rev().take(3).product()
}

pub fn part2(input: &InputParsed) -> u64 {
    input.iter().take(3).product()
}
