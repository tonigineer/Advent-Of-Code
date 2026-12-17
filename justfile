# Advent of Code: `just` solves today's puzzle, `just --list` shows every recipe.
#
# just day 7 create, test and solve day 7 of this year
# just test 5 run the tests for day 5
# just solve 14 2023 solve day 14 of 2023
#
# Days can be written as 7 or 07.

set shell := ["bash", "-euo", "pipefail", "-c"]

# Puzzles unlock at midnight US Eastern (06:00 in Berlin), so "today" follows
# that clock and switches when the new puzzle appears. Override with AOC_TZ.
tz := env("AOC_TZ", "Europe/Berlin")
this_year := shell('TZ="$1" date +%Y', tz)
month := shell('TZ="$1" date +%m', tz)
today := shell('TZ="$1" date +%d', tz)

# Every Rust file outside target/, expanded by bash when a recipe runs. Plain `cargo fmt`
# skips modules declared inside macros, so the files are passed to it explicitly.
rs_files := "$(find . -path ./target -prune -o -name '*.rs' -print)"

# In December: create, test and solve today's puzzle. Otherwise: list recipes.
default:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ {{ month }} == 12 ]] && (( 10#{{ today }} <= {{ if this_year =~ '^(2025|2026)$' { '12' } else { '25' } }} )); then
    exec "{{ just_executable() }}" --justfile "{{ justfile() }}" day
    fi
    exec "{{ just_executable() }}" --justfile "{{ justfile() }}" --list

# Create, test and solve a day
[group('day')]
day day=today year=this_year: (new day year) (test day year) (solve day year)

# Create the solution and test files from templates/ (existing files are left alone)
[group('day')]
new day=today year=this_year: (check-day day)
    #!/usr/bin/env bash
    set -euo pipefail
    d={{ if day =~ '^[1-9]$' { '0' + day } else { day } }}
    create() {
    if [[ -e $2 ]]; then echo "Skip $2 (exists)"; return; fi
    mkdir -p "$(dirname "$2")"
    sed -e "s/YYYY/{{ year }}/g" -e "s/DD/$d/g" "$1" > "$2"
    echo "Created $2"
    }
    create templates/solution.rs "src/year{{ year }}/day$d.rs"
    create templates/test.rs "tests/year{{ year }}/day$d.rs"

# Run the tests for a day
[group('day')]
test day=today year=this_year: (check-day day)
    cargo test year{{ year }}::day{{ if day =~ '^[1-9]$' { '0' + day } else { day } }} -- --nocapture

# Solve a day with the release build
[group('day')]
solve day=today year=this_year: (check-day day)
    cargo run --release year{{ year }}::day{{ if day =~ '^[1-9]$' { '0' + day } else { day } }}

# Stop unless the day is 1 to the year's last day (written as 7 or 07)
[private]
check-day day year=this_year:
    #!/usr/bin/env bash
    set -euo pipefail
    d={{ if day =~ '^[1-9]$' { '0' + day } else { day } }}
    max=25
    {{ if year =~ '^(2025|2026)$' { "max=12" } else { "" } }}
    if [[ ! $d =~ ^(0[1-9]|[1-9]|1[0-9]|2[0-5])$ ]] || (( 10#$d > max )); then
    echo "error: day must be 1 to $max, got '{{ day }}'" >&2
    exit 1
    fi

# Test and solve every day of a year
[group('more days')]
year year=this_year:
    cargo test year{{ year }}
    cargo run --release year{{ year }}

# Test and solve everything
[group('more days')]
all:
    cargo test
    cargo run --release

# Benchmark every day of a year
[group('more days')]
bench year=this_year:
    cargo bench -- year{{ year }}

# CI (.github/workflows/checks.yml) runs rustfmt and clippy on the latest stable,
# so fmt, lint and check update to it first and report the same problems.

# Format every Rust file
[group('project')]
fmt: stable
    cargo +stable fmt -- {{ rs_files }}

# Run clippy
[group('project')]
lint: stable
    cargo +stable clippy --all-targets --all-features -- --deny warnings

# Check formatting and run clippy
[group('project')]
check: lint
    cargo +stable fmt --check -- {{ rs_files }}

# Update the stable toolchain to match CI (a failed update, e.g. offline, is ignored)
[private]
stable:
    -@rustup --quiet update stable --no-self-update

# Remove build artifacts
[group('project')]
clean:
    cargo clean
