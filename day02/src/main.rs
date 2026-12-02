use hashbrown::HashMap;
use std::io;
use std::io::{Read, Write};

fn main() {
    let distances = build_distance_map();
    let mut input = [0u8; usize::pow(2, 11)];

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    stdout
        .lock()
        .write(&['g' as u8, 'o' as u8, '\n' as u8])
        .expect("Could not write out.");
    stdout.flush().expect("Could not write 'go'");

    let mut stdinlck = stdin.lock();
    let len = stdinlck.read(&mut input).unwrap();
    let p1 = run(&distances, &input[..len-1]);
    let p2 = run_2(&distances, &input[..len-1]);
    println!("{}\n{}", p1, p2);
}

fn run_2(distances: &HashMap<(u8, u8), usize>, input: &[u8]) -> usize {
    let mut counts = [0u16; 128];
    for val in input {
        counts[*val as usize] += 1;
    }
    let mut total = counts[RED as usize] as usize * 6;
    let mut next_best = PATTERN.clone();
    next_best[0] = 0;
    let mut curr = 0;
    for idx in 0..PATTERN.len() {
        if counts[PATTERN[idx] as usize] == 0 {
            next_best[idx] = 0;
        }
    }
    while next_best.iter().any(|&x| x > 0) {
        let mut next = curr;
        while next_best[next] == 0 {
            next = (next + 5) % 6;
        }

        let distance = distances.get(&(PATTERN[curr], PATTERN[next])).expect("something");
        total += distance;
        total += (counts[next_best[next] as usize] - 1) as usize * 6;
        next_best[next] = 0;
        curr = next;

    }
    total
}

fn run(distances: &HashMap<(u8, u8), usize>, input: &[u8]) -> usize {
    let total: usize = input
        .array_windows()
        .map(|[a, b]| distances.get(&(*a, *b)).expect("Could not find distance"))
        .sum();
    total + distances.get(&(RED, input[0])).expect("Could not find distance")
}

const RED: u8 = 114;
const ORANGE: u8 = 111;
const YELLOW: u8 = 121;
const GREEN: u8 = 103;
const BLUE: u8 = 98;
const VIOLET: u8 = 118;

const PATTERN: [u8; 6] = [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET];

fn build_distance_map() -> HashMap<(u8, u8), usize> {
    let mut map = HashMap::new();
    for a in 0..PATTERN.len() {
        for b in 0..PATTERN.len() {
            let distance = if a >= b { 6 + b - a } else { b - a };
            map.insert((PATTERN[a], PATTERN[b]), distance);
        }
    }
    map
}

#[test]
fn test() {
    let distances = build_distance_map();
    let program = "obbvb";
    let total = run(&distances, program.as_bytes());
    assert_eq!(total, 16);
}


#[test]
fn test_2() {
    let distances = build_distance_map();
    let program = "groovyyoyo";
    let total = run_2(&distances, program.as_bytes());
    assert_eq!(total, 55);
}
