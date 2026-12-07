extern crate core;

use std::collections::{HashMap, HashSet};
use std::io::BufRead;

#[derive(Debug)]
struct Instruction {
    light_id: usize,
    connections: Vec<usize>,
}

const A: (usize, usize) = (47, 30);
const B: (usize, usize) = (29, 59);
const C: (usize, usize) = (56, 35);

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
pub fn run<R: BufRead>(reader: R) -> (usize, String) {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();

    reader
        .lines()
        .map(|line| Instruction::from(&line.unwrap() as &str))
        .for_each(|mut instruction: Instruction| {
            for connection in &instruction.connections {
                connections
                    .entry(*connection)
                    .or_insert(Vec::new())
                    .push(instruction.light_id);
            }
            connections
                .entry(instruction.light_id)
                .or_insert(Vec::new())
                .append(&mut instruction.connections);
        });

    let corners = connections
        .iter()
        .filter(|(_, conn)| conn.len() == 2)
        .map(|(light_id, _)| *light_id)
        .collect::<Vec<usize>>();

    let mut candidates = Vec::new();

    for corner in &corners {
        candidates.push(*corner);
    }

    let res_mid = distance(usize::MAX, &connections, &candidates);

    let mut v2026_candidates = determine_triang_candidates(2026, &connections);

    // behold: the downfall of my sanity
    for key in connections.keys() {
        let findme = determine_triang_candidates(*key, &connections);
        if findme.len() == 1 {
            let single_candidate =  *findme.iter().next().unwrap();
            let dist_found = distance(2026, &connections, &[*key]);
            let circle_found = determine_circle_candidates(single_candidate, dist_found);
            v2026_candidates = v2026_candidates.into_iter().filter(|val| circle_found.contains(val)).collect();
            if v2026_candidates.len() == 1 {
                break;
            }
        }
    }

    let res_p2 = v2026_candidates[0];
    (
        res_mid,
        format! {"{},{}", res_p2.0, res_p2.1},
    )
}

fn determine_triang_candidates(triang: usize, connections: &HashMap<usize, Vec<usize>>) -> Vec<(usize, usize)> {
    let dist_1_mid = distance(triang, connections, &[1]);
    let dist_2_mid = distance(triang, connections, &[2]);
    let dist_3_mid = distance(triang, connections, &[3]);

    let triang_circle_1 = determine_circle_candidates(crate::A, dist_1_mid);
    let triang_circle_2 = determine_circle_candidates(crate::B, dist_2_mid);
    let triang_circle_3 = determine_circle_candidates(crate::C, dist_3_mid);

    triang_circle_1
        .into_iter()
        .filter(|val| triang_circle_2.contains(val) && triang_circle_3.contains(val))
        .collect()
}


fn determine_circle_candidates(
    (s_r, s_c): (usize, usize),
    distance: usize,
) -> HashSet<(usize, usize)> {
    let mut candidates = HashSet::new();
    for row in 0..=distance {
        let column = distance - row;
        candidates.insert((s_r + row, s_c + column));
        if s_r >= row {
            candidates.insert((s_r - row, s_c + column));
        }
        if s_r >= row && s_c >= column {
            candidates.insert((s_r - row, s_c - column));
        }
        if s_c >= column {
            candidates.insert((s_r + row, s_c - column));
        }
    }
    candidates
}

fn distance(
    to: usize,
    connections: &HashMap<usize, Vec<usize>>,
    initial_candidates: &[usize],
) -> usize {
    let mut depth_map = vec![usize::MAX; 2026 + 1];
    for candidate in initial_candidates {
        depth_map[*candidate] = 0;
    }
    let mut candidates = initial_candidates.to_vec();
    for curr_depth in 1.. {
        let mut next_up = Vec::new();
        for candidate in candidates {
            for successor in &connections[&candidate] {
                if *successor == to {
                    return curr_depth;
                }
                if depth_map[*successor] != usize::MAX {
                    continue;
                }
                depth_map[*successor] = curr_depth;
                next_up.push(*successor);
            }
        }
        candidates = next_up;
        if candidates.len() == 1 {
            return candidates[0];
        }
    }

    unreachable!()
}
