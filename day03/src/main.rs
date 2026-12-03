use rayon::prelude::*;
use std::io;
use std::io::{Read, Write};

fn main() {
    let mut input = [0u8; 25_000];

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    stdout
        .lock()
        .write(&['g' as u8, 'o' as u8, '\n' as u8])
        .expect("Could not write out.");
    stdout.flush().expect("Could not write 'go'");
    let mut stdinlck = stdin.lock();
    let mut len = 0;
    loop {
        let n = stdinlck.read(&mut input[len..]).unwrap();
        if n == 0 { break; }
        len += n;
    }
    let (p1, p2) = solve(&input[..len]);
    println!("{}\n{}", p1, p2);
}

fn solve(input: &[u8]) -> (usize, usize) {
    let width = determine_width(&input);
    let last = input.len();

    // for go brrr
    let (squares, rhombi) = (0..width-1)
        .into_par_iter()
        .map(|row| {
            let mut squares = 0;
            let mut rhombi = 0;
            let row_base = row * (width + 1);
            for col in 0..width {
                let point_a = row_base + col;
                // println!("point a at {} {}", row, col);
                if input[point_a] == '#' as u8 {
                    for next_row in row..width {
                        let next_row_base = next_row * (width + 1);
                        for next_col in col + 1..width {
                            let point_b = next_row_base + next_col;
                            if input[point_b] == '#' as u8 {
                                let diff_row = next_row - row;
                                let diff_col = next_col - col;

                                let point_c = point_b - diff_row + diff_col * (width + 1);

                                if col < diff_row {
                                    continue;
                                }
                                let point_d = point_a as i32 - diff_row as i32
                                    + (diff_col as i32 * (width as i32 + 1));
                                if point_d > 0
                                    && point_c < last
                                    && input[point_c] == '#' as u8
                                    && input[point_d as usize] == '#' as u8
                                {
                                    rhombi += 1;
                                    if diff_row == 0 {
                                        squares += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            (squares, rhombi)
        })
        .reduce(|| (0, 0), |x, y| (x.0 + y.0, x.1 + y.1));

    (squares, rhombi)
}

fn determine_width(input: &[u8]) -> usize {
    for i in 0..input.len() {
        if input[i] == '\n' as u8 {
            return i;
        }
    }
    unreachable!("dafuq")
}

#[test]
fn test() {
    let test_input = "#..#
.##.
.##.
#..#";
    let (p1, _p2) = solve(test_input.as_bytes());
    assert_eq!(2, p1);
}

#[test]
fn test2() {
    let test_input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    let (_p1, p2) = solve(test_input.as_bytes());
    assert_eq!(6, p2);
}

#[test]
fn test3() {
    let test_input = "#######
#######
#######
#######
#######
#######
#######";
    let (_p1, p2) = solve(test_input.as_bytes());
    assert_eq!(196, p2);
}
