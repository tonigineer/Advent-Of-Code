//! Discovers every `yearYYYY/dayDD.rs` under `src/` and `tests/` and generates
//! `$OUT_DIR/puzzles.rs`, which defines two macros:
//!
//! * `with_puzzles!(callback)` - every solution in `src/`
//! * `with_tests!(callback)`   - every test file in `tests/`
//!
//! Both call `callback! { year2015 [day01, day02, ...], year2024 [...], ... }`,
//! so adding a new day or year only requires creating the file.

use std::env;
use std::fmt::Write;
use std::fs;
use std::path::Path;

type Years = Vec<(String, Vec<String>)>;

fn main() {
    let mut out = String::new();
    emit(&mut out, "with_puzzles", &scan("src"));
    emit(&mut out, "with_tests", &scan("tests"));

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is set by cargo");
    fs::write(Path::new(&out_dir).join("puzzles.rs"), out).expect("write puzzles.rs");
}

fn scan(root: &str) -> Years {
    println!("cargo::rerun-if-changed={root}");

    let mut years: Years = read_names(Path::new(root))
        .into_iter()
        .filter(|name| is_numbered(name, "year", 4) && Path::new(root).join(name).is_dir())
        .map(|year| {
            let mut days: Vec<String> = read_names(&Path::new(root).join(&year))
                .into_iter()
                .filter_map(|file| file.strip_suffix(".rs").map(str::to_owned))
                .filter(|day| is_numbered(day, "day", 2))
                .collect();
            days.sort();
            (year, days)
        })
        .filter(|(_, days)| !days.is_empty())
        .collect();

    years.sort();
    years
}

fn read_names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default()
}

fn is_numbered(name: &str, prefix: &str, digits: usize) -> bool {
    name.strip_prefix(prefix)
        .is_some_and(|n| n.len() == digits && n.bytes().all(|b| b.is_ascii_digit()))
}

fn emit(out: &mut String, name: &str, years: &Years) {
    writeln!(out, "#[allow(unused_macros)]").unwrap();
    writeln!(out, "macro_rules! {name} {{").unwrap();
    writeln!(out, "    ($callback:ident) => {{").unwrap();
    writeln!(out, "        $callback! {{").unwrap();
    for (year, days) in years {
        writeln!(out, "            {year} [{}],", days.join(", ")).unwrap();
    }
    writeln!(out, "        }}").unwrap();
    writeln!(out, "    }};").unwrap();
    writeln!(out, "}}").unwrap();
}
