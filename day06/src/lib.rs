extern crate core;

use std::collections::{HashMap, HashSet};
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
    const A: (usize, usize) = (47, 30);
    const B: (usize, usize) = (29, 59);
    const C: (usize, usize) = (56, 35);

    let dist_1_2026 = distance(2026, &connections, &[1]);
    let dist_2_2026 = distance(2026, &connections, &[2]);
    let dist_3_2026 = distance(2026, &connections, &[3]);
    let dist_mid_2026 = distance(2026, &connections, &[res_mid]);

    let dist_1_res = distance(res_mid, &connections, &[1]);
    let dist_2_res = distance(res_mid, &connections, &[2]);
    let dist_3_res = distance(res_mid, &connections, &[3]);

    let mid_circle_1 = determine_circle_candidates(A, dist_1_res);
    let mid_circle_2 = determine_circle_candidates(B, dist_2_res);
    let mid_circle_3 = determine_circle_candidates(C, dist_3_res);

    let mid_transformed = *mid_circle_1
        .iter()
        .filter(|val| mid_circle_2.contains(val) && mid_circle_3.contains(val))
        .next().expect("No mid intersection found");

    let res_circle_1_2026 = determine_circle_candidates(A, dist_1_2026);
    let res_circle_2_2026 = determine_circle_candidates(B, dist_2_2026);
    let res_circle_3_2026 = determine_circle_candidates(C, dist_3_2026);
    let res_circle_mid_2026 = determine_circle_candidates(mid_transformed, dist_mid_2026);


    let t_2026_transformed = res_circle_1_2026
        .iter()
        .filter(|val| res_circle_2_2026.contains(val) && res_circle_3_2026.contains(val) && res_circle_mid_2026.contains(val))
        .next().expect("No 2026 intersection found");


    (res_mid, format!{"{},{}", t_2026_transformed.0, t_2026_transformed.1})
}

fn print_map(to_print: &HashMap<(usize, usize), char>) {

    for row in 0..128 {
        for column in 0..256 {
            to_print.get(&(row, column)).map(|c| print!("{}", c)).unwrap_or_else(|| print!("."));
        }
        println!();
    }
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
