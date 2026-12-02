// From build.rs - `with_tests!` lists every `tests/yearYYYY/dayDD.rs`.
include!(concat!(env!("OUT_DIR"), "/puzzles.rs"));

macro_rules! test {
    ($($year:ident [$($day:ident),*]),* $(,)?) => {$(
        pub mod $year {$(pub mod $day;)*}
    )*}
}

with_tests!(test);
