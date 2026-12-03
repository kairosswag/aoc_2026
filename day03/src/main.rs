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
    let len = stdinlck.read(&mut input).unwrap();
    let res = solve(&input[..len]);
    println!("{}", res);
}

fn solve(input: &[u8]) -> usize {

    let width = determine_width(&input);
    let last = (width+1) * width;
    let mut squares = 0;

    // for go brrr
    for row in 0..width {
        let row_base = row * (width + 1);
        for col in 0..width {
            if input[row_base + col] == '#' as u8 {
                for next in col + 1..width {
                    if input[row_base + next] == '#' as u8 {
                        let diff = next - col;
                        let bl = row_base + col + diff * (width + 1);
                        let br = row_base + col + diff * (width + 1) + diff;

                        if br <= last
                            && input[bl] == '#' as u8
                            && input[br] == '#' as u8
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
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
    let res = solve(test_input.as_bytes());
    assert_eq!(2, res);

}