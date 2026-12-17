//! # Lava Flows
//!
//! FIX: Summary line.

use std::collections::{HashMap, VecDeque};

pub fn parse(input: &str) -> &str {
    input.trim()
}

fn parse_cmd(raw_cmd: &str, nodes: &HashMap<String, (i32, i32)>) -> Option<(String, (i32, i32))> {
    // const EXAMPLE: &str = "A is at 10606,13707
    // B is +17,-161 from A
    // C is -91,+60 from D
    // E is at 10379,13888
    // G is +0,-0 from H
    // SHOVEL is between F and C
    // F is at 9960,13817
    // D is between E and B";
    eprintln!("{:?}", raw_cmd.split_whitespace().collect::<Vec<&str>>().as_slice());
    match raw_cmd.split_whitespace().collect::<Vec<&str>>().as_slice() {
        [pos, "is", "at", coords] => Some((
            pos.to_string(),
            coords
                .split_once(',')
                .map(|(x, y)| (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()))
                .unwrap(),
        )),
        [pos, "is", coords, "from", pos_ref] => {
            let Some(node_ref) = nodes.get(&pos_ref.to_string()) else { return None };
            Some((
                pos.to_string(),
                coords
                    .split_once(',')
                    .map(|(x, y)| {
                        (
                            x.parse::<i32>().unwrap() + node_ref.0,
                            y.parse::<i32>().unwrap() + node_ref.1,
                        )
                    })
                    .unwrap(),
            ))
        }
        [pos, "is", "between", pos_ref_a, "and", pos_ref_b] => {
            let Some(node_ref_a) = nodes.get(&pos_ref_a.to_string()) else {
                return None;
            };
            let Some(node_ref_b) = nodes.get(&pos_ref_b.to_string()) else {
                return None;
            };
            Some((
                pos.to_string(),
                ((node_ref_a.0 + node_ref_b.0) / 2, (node_ref_a.1 + node_ref_b.1) / 2),
            ))
        }
        _ => None,
    }
}

pub fn part1(input: &str) -> String {
    let mut nodes = HashMap::<String, (i32, i32)>::new();
    let mut commands = VecDeque::new();
    input.lines().for_each(|l| commands.push_back(l));
    'commands: while !commands.is_empty() {
        let line = commands.pop_front();
        eprintln!("{}", line.unwrap());
        if let Some((pos, coords)) = parse_cmd(line.unwrap(), &nodes) {
            eprintln!("dfdsfadsfasd");
            nodes.insert(pos.clone(), coords);
            if pos == "SHOVEL" {
                break;
            }
            continue 'commands;
        }
        commands.push_back(line.unwrap());
    }
    let shovel = nodes.get("SHOVEL").unwrap();
    format!("{},{}", shovel.0, shovel.1)
}

pub fn part2(input: &str) -> String {
    // let mut nodes = HashMap::<String, (i32, i32)>::new();
    // let mut commands = VecDeque::new();
    // input.lines().for_each(|l| commands.push_back(l));
    // 'commands: while !commands.is_empty() {
    //     let line = commands.pop_front();
    //     // eprintln!("{}", line.unwrap());
    //     if let Some((pos, coords)) = parse_cmd(line.unwrap(), &nodes) {
    //         // eprintln!("dfdsfadsfasd");
    //         nodes.insert(pos.clone(), coords);
    //         if pos == "X" {
    //             break;
    //         }
    //         continue 'commands;
    //     }
    //     commands.push_back(line.unwrap());
    // }
    // eprintln!("{:?}", commands.len());
    // let shovel = nodes.get("X").unwrap();
    // eprintln!("{:?}", shovel);
    // let shovel = nodes.get("SHOVEL").unwrap();
    // format!("{},{}", shovel.0, shovel.1)
    "no-test".to_string()
}
