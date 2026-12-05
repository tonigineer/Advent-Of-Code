//! # FIX: Title
//!
//! Forget about Cartesian product, just get unique states and keep pressing for another round.

use std::collections::HashSet;

pub enum Button {
    Add(i64),
    Mul(i64),
    Div(i64),
    Repl((i64, i64)),
    Oct,
    Bksp,
}

pub struct Microwave {
    pub buttons: Vec<Button>,
}

impl Microwave {
    fn new(input: &str) -> Self {
        let mut buttons = Vec::new();
        for s in input.split_whitespace() {
            let num = |b: &[u8]| std::str::from_utf8(b).unwrap().parse::<i64>().unwrap();
            let res = match s.as_bytes() {
                b"[bksp]" => Button::Bksp,
                b"[oct]" => Button::Oct,
                [b'[', b'*', n @ .., b']'] => Button::Mul(num(n)),
                [b'[', b'/', n @ .., b']'] => Button::Div(num(n)),
                [b'[', inner @ .., b']'] => {
                    let inner = std::str::from_utf8(inner).unwrap();
                    match inner.split_once("->") {
                        Some((a, b)) => Button::Repl((a.parse().unwrap(), b.parse().unwrap())),
                        None => Button::Add(inner.parse().unwrap()),
                    }
                }
                _ => unimplemented!("either input is new or you missed something, toni"),
            };
            buttons.push(res);
        }

        Self { buttons }
    }

    pub fn step(button: &Button, state: i64) -> i64 {
        match button {
            Button::Add(n) => state * 10 + n,
            Button::Mul(n) => state * n,
            Button::Div(n) => state / n,
            Button::Repl((n1, n2)) => state
                .to_string()
                .replace(&n1.to_string(), &n2.to_string())
                .parse::<i64>()
                .expect("replace should keep it parsable"),
            Button::Oct => {
                format!("{:o}", state).parse::<i64>().expect("convert to octal should work here")
            }
            Button::Bksp => state / 10,
        }
    }
}

pub fn parse(input: &str) -> Microwave {
    Microwave::new(input.trim())
}

pub fn part1(microwave: &Microwave) -> i64 {
    let mut states: HashSet<i64> = HashSet::from([0]);
    for _ in 0..3 {
        states = states
            .iter()
            .flat_map(|&s| microwave.buttons.iter().map(move |b| Microwave::step(b, s)))
            .collect();
    }
    states.iter().sum()
}

pub fn part2(microwave: &Microwave) -> i64 {
    let mut states: HashSet<i64> = HashSet::from([0]);
    loop {
        let before = states.len();
        states = states
            .iter()
            .flat_map(|&s| microwave.buttons.iter().map(move |b| Microwave::step(b, s)))
            .filter(|&s| s < 10_000)
            .collect();
        if states.len() == before {
            break;
        }
    }
    states.iter().sum()
}
