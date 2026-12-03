use std::collections::HashMap;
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
    let (p1, p2) = run(&input[..len - 1]);
    println!("{}\n{}", p1, p2);
}

fn run(input: &[u8]) -> (usize, usize) {
    let mut counts = [0u16; 128];
    let mut total_p1 = 0;
    counts[input[0] as usize] += 1;
    total_p1 += distance(RED, input[0]);
    for i in 1..input.len() {
        counts[input[i] as usize] += 1;
        total_p1 += distance(input[i - 1], input[i]);
    }
    let mut total = counts[RED as usize] as usize * 6;

    let mut curr_pos = 0;
    for idx in (1..PATTERN.len()).rev() {
        if counts[PATTERN[idx] as usize] == 0 {
            continue;
        }
        total += distance(PATTERN[curr_pos], PATTERN[idx]);
        total += (counts[PATTERN[idx] as usize] - 1) as usize * 6;
        curr_pos = idx;
    }
    (total_p1, total)
}


const RED: u8 = 114;
const ORANGE: u8 = 111;
const YELLOW: u8 = 121;
const GREEN: u8 = 103;
const BLUE: u8 = 98;
const VIOLET: u8 = 118;

#[test]
fn print_matrix() {
    for from in 0..=23 {
        print!("[");
        for to in 0..=23 {
            print!("{},", distance(from + BLUE, to + BLUE));
        }
        print!("],\n");
    }
}

const PATTERN: [u8; 6] = [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET];


const distances: [[u8; 24]; 24] = [[6, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 2, 0, 0, 0, 1, 0, 0, 4],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 3, 0, 0, 0, 2, 0, 0, 5],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 5, 0, 0, 0, 4, 0, 0, 1],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [4, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 6, 0, 0, 0, 5, 0, 0, 2],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [5, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 1, 0, 0, 0, 6, 0, 0, 3],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 4, 0, 0, 0, 3, 0, 0, 6]
];

#[inline(always)]
const fn distance(a: u8, b: u8) -> usize {
    distances[(a - BLUE) as usize][(b - BLUE) as usize] as usize
}
fn distancex(a: u8, b: u8) -> usize {


    // const lookup: [[usize; 23]; 23] =
    // [
    //     [6, 5, 4, 3, 2],
    //     [5, 6, 5, 4, 3],
    //     [4, 5, 6, 5, 4],
    //     [3, 4, 5, 6, 5],
    //     [2, 3, 4, 5, 6],
    // ];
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
        _ => 0,
    }
}


#[test]
fn test() {
    let program = "obbvb";
    let (total, _) = run(program.as_bytes());
    assert_eq!(total, 16);
}

#[test]
fn test_2() {
    let program = "groovyyoyo";
    let (_, total) = run(program.as_bytes());
    assert_eq!(total, 55);
}
