extern crate core;

use std::collections::HashMap;
use std::io::BufRead;

#[derive(Debug)]
struct Instruction {
    light_id: usize,
    connections: Vec<usize>,
}

impl From<&str> for Instruction {
    fn from(line: &str) -> Self {
        let mut split = line.split("-");
        let light_id = split.next().unwrap().parse::<usize>().unwrap();
        let connections = split
            .next()
            .unwrap()
            .split(",")
            .map(|s| s.parse::<usize>().unwrap())
            .collect();
        Instruction {
            light_id,
            connections,
        }
    }
}
pub fn run<R: BufRead>(reader: R) -> (usize, usize) {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();

    reader
        .lines()
        .map(|line| Instruction::from(&line.unwrap() as &str))
        .for_each(|mut instruction: Instruction| {
            for connection in &instruction.connections {
                connections.entry(*connection).or_insert(Vec::new()).push(instruction.light_id);
            }
            connections.entry(instruction.light_id).or_insert(Vec::new()).append(&mut instruction.connections);

        });

    let corners = connections
        .iter()
        .filter(|(_, conn)| conn.len() == 2)
        .map(|(light_id, _)| *light_id)
        .collect::<Vec<usize>>();

    let mut depth_map = vec![usize::MAX; 2026 + 1];
    let mut candidates = Vec::new();

    for corner in corners {
        depth_map[corner] = 0;
        candidates.push(corner);
    }

    let mut res_p1 = 0;
    for curr_depth in 1.. {
        if candidates.len() == 1 {
            res_p1 = candidates[0];
            break;
        }
        let mut next_up = Vec::new();
        for candidate in candidates {
            // println!("trying candidate {candidate}");
            for successor in &connections[&candidate] {
                if depth_map[*successor] != usize::MAX {
                    continue;
                }
                depth_map[*successor] = curr_depth + 1;
                next_up.push(*successor);
            }
        }
        candidates = next_up;
    }

    (res_p1, 5)
}

