// From build.rs - `with_puzzles!` lists every `src/yearYYYY/dayDD.rs`
include!(concat!(env!("OUT_DIR"), "/puzzles.rs"));

/// # Utilities to solve Advent of Code.
pub mod common {
    pub mod ansi;
    pub mod grid;
    pub mod grid_legacy;
    pub mod input;
    pub mod integer;
    pub mod parse;
    pub mod position;
}

macro_rules! description {
    (year2015) => {
        "Help Santa by solving puzzles to fix the weather machine's snow function."
    };
    (year2024) => {
        "Locate the Chief Historian in time for the big Christmas sleigh launch."
    };
    (year2025) => {
        "Finish decorating the North Pole by December 12th."
    };
    (year2026) => {
        "Fetch supplies using the rail network to make enough presents for Christmas."
    };
    ($year:ident) => {
        ""
    };
}

macro_rules! library {
    ($($year:ident [$($day:ident),*]),* $(,)?) => {$(
        #[doc = concat!("# ", description!($year))]
        pub mod $year {$(pub mod $day;)*}
    )*}
}

with_puzzles!(library);
