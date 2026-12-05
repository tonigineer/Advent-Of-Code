//! # Day 3: Foggy Forest
//!
//! Brute force approach. TODO: Implement a much more elegant approach ;)

use crate::common::{grid::Grid, position::Position};

type InputParsed = Grid<u8>;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::from(input.trim())
}

pub fn part1(grid: &InputParsed) -> u64 {
    let mut num_squares = 0;
    for r in 0..grid.height() {
        for c in 0..grid.width() {
            if grid[Position::new(c, r)] == b'.' {
                continue;
            }

            let mut nc = c + 1;
            while grid.contains(Position::new(nc, r)) {
                if grid[Position::new(nc, r)] == b'#' {
                    let l = nc - c;
                    if l + r < grid.height() {
                        let br = Position::new(c, r + l);
                        let bl = Position::new(nc, r + l);

                        if grid[br] == b'#' && grid[bl] == b'#' {
                            num_squares += 1;
                        }
                    }
                }
                nc += 1;
            }
        }
    }

    num_squares
}

pub fn part2(grid: &InputParsed) -> u64 {
    let mut num_squares = 0;
    for r in 0..grid.height() {
        for c in 0..grid.width() {
            if grid[Position::new(c, r)] == b'.' {
                continue;
            }

            for nr in r..grid.height() {
                for nc in (c + 1)..grid.width() {
                    if grid[Position::new(nc, nr)] == b'#' {
                        let dc = c.abs_diff(nc) as i32;
                        let dr = r.abs_diff(nr) as i32;

                        let bl = Position::new(c - dr, r + dc);
                        let br = Position::new(nc - dr, nr + dc);

                        if grid.contains(bl)
                            && grid.contains(br)
                            && grid[bl] == b'#'
                            && grid[br] == b'#'
                        {
                            num_squares += 1;
                        }
                    }
                }
            }
        }
    }

    num_squares
}
