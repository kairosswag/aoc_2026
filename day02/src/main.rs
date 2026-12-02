use hashbrown::HashMap;
use std::io;
use std::io::{Read, Write};

fn main() {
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
    let p1 = run(&input[..len - 1]);
    let p2 = run_2(&input[..len - 1]);
    println!("{}\n{}", p1, p2);
}

fn run_2(input: &[u8]) -> usize {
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

        let distance = distance(PATTERN[curr], PATTERN[next]);
        total += distance;
        total += (counts[next_best[next] as usize] - 1) as usize * 6;
        next_best[next] = 0;
        curr = next;
    }
    total
}

fn run(input: &[u8]) -> usize {
    let total: usize = input
        .array_windows()
        .map(|[a, b]| distance(*a, *b))
        .sum();
    total
        + distance(RED, input[0])
}

const RED: u8 = 114;
const ORANGE: u8 = 111;
const YELLOW: u8 = 121;
const GREEN: u8 = 103;
const BLUE: u8 = 98;
const VIOLET: u8 = 118;

const PATTERN: [u8; 6] = [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET];

fn distance(a: u8, b: u8) -> usize {
    match (a, b) {
        (RED, RED)
        | (ORANGE, ORANGE)
        | (YELLOW, YELLOW)
        | (GREEN, GREEN)
        | (BLUE, BLUE)
        | (VIOLET, VIOLET) => 6,
        (RED, VIOLET)
        | (ORANGE, RED)
        | (YELLOW, ORANGE)
        | (GREEN, YELLOW)
        | (BLUE, GREEN)
        | (VIOLET, BLUE) => 5,
        (RED, BLUE)
        | (ORANGE, VIOLET)
        | (YELLOW, RED)
        | (GREEN, ORANGE)
        | (BLUE, YELLOW)
        | (VIOLET, GREEN) => 4,
        (RED, GREEN)
        | (ORANGE, BLUE)
        | (YELLOW, VIOLET)
        | (GREEN, RED)
        | (BLUE, ORANGE)
        | (VIOLET, YELLOW) => 3,
        (RED, YELLOW)
        | (ORANGE, GREEN)
        | (YELLOW, BLUE)
        | (GREEN, VIOLET)
        | (BLUE, RED)
        | (VIOLET, ORANGE) => 2,
        (RED, ORANGE)
        | (ORANGE, YELLOW)
        | (YELLOW, GREEN)
        | (GREEN, BLUE)
        | (BLUE, VIOLET)
        | (VIOLET, RED) => 1,
        _ => unreachable!(),
    }
}



#[test]
fn test() {
    let program = "obbvb";
    let total = run(program.as_bytes());
    assert_eq!(total, 16);
}

#[test]
fn test_2() {
    let program = "groovyyoyo";
    let total = run_2(program.as_bytes());
    assert_eq!(total, 55);
}
