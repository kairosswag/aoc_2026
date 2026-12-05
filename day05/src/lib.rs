use std::collections::HashSet;
use std::io::BufRead;

#[derive(Debug)]
enum ButtonType {
    APPEND(u32),
    MUL(u32),
    DIV(u32),
    REPLACE(u8, u8),
    OCT,
    BKSP,
}

impl ButtonType {
    fn apply(&self, to: u32) -> u32 {
        match self {
            ButtonType::APPEND(x) => Self::append(to, *x),
            ButtonType::MUL(x) => Self::mult(to, *x),
            ButtonType::DIV(x) => Self::div(to, *x),
            ButtonType::REPLACE(x, y) => Self::replace(to, *x, *y),
            ButtonType::OCT => Self::oct(to),
            ButtonType::BKSP => Self::backspace(to),
        }
    }

    fn append(to: u32, x: u32) -> u32 {
        to * 10 + x
    }
    fn mult(to: u32, x: u32) -> u32 {
        to * x
    }
    fn div(to: u32, x: u32) -> u32 {
        to / x
    }
    fn replace(to: u32, x: u8, y: u8) -> u32 {
        if to == 0 && x == 0 {
            return y as u32;
        }
        let mut remainder = to;
        let mut res = 0;
        let mut iteration = 0;
        while remainder > 0 {
            let digit = remainder % 10;
            if digit == x as u32 {
                res += y as u32 * 10u32.pow(iteration);
            } else {
                res += digit * 10u32.pow(iteration);
            }
            remainder /= 10;
            iteration += 1;
        }
        res
    }
    fn oct(to: u32) -> u32 {
        if to == 0 {
            return 0;
        }
        let mut remainder = to;
        let mut res = 0;
        let oct_digits = to.ilog(8) + 1;

        for digit in (0..oct_digits).rev() {
            let selector = 8u32.pow(digit);
            let to_oct = remainder / selector;
            res *= 10;
            res += to_oct;
            remainder %= selector;
        }
        res
    }
    fn backspace(to: u32) -> u32 {
        to /10
    }
}

#[test]
fn test_oct() {
    assert_eq!(ButtonType::oct(123), 173);
    assert_eq!(ButtonType::oct(173), 255);
    assert_eq!(ButtonType::replace(12345, 2, 3), 13345);
    assert_eq!(ButtonType::replace(808, 0, 8), 888);
    assert_eq!(ButtonType::replace(808, 8, 0), 0);
    assert_eq!(ButtonType::replace(500, 0, 5), 555);
    assert_eq!(ButtonType::replace(12345, 5, 3), 12343);
    assert_eq!(ButtonType::replace(12345, 1, 3), 32345);
    assert_eq!(ButtonType::replace(12345, 6, 3), 12345);
}

impl From<&[u8]> for ButtonType {
    fn from(value: &[u8]) -> Self {
        match value[1] {
            b'*' => ButtonType::MUL((&value[2] - b'0') as u32),
            b'/' => ButtonType::DIV((&value[2] - b'0') as u32),
            b'b' => ButtonType::BKSP,
            b'o' => ButtonType::OCT,
            _ => {
                if value[2] == b'-' {
                    ButtonType::REPLACE(&value[1] - b'0', &value[4] - b'0')
                } else {
                    ButtonType::APPEND((&value[1] - b'0') as u32)
                }
            }
        }
    }
}

pub fn run<R: BufRead>(reader: R) -> (u32, u32) {
    let buttons = reader
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .split(' ')
        .map(|x| ButtonType::from(x.as_bytes()))
        .collect::<Vec<ButtonType>>();

    let mut part1 = 0;
    let mut generation = 0;
    let mut reachable = HashSet::new();
    reachable.insert(0);
    let mut curr_gen = HashSet::new();
    curr_gen.insert(0);
    while !curr_gen.is_empty() {
        if generation == 3 {
            part1 = reachable.iter().sum();
        }
        let mut next_gen = HashSet::new();
        for val in &curr_gen {
            for button in &buttons {
                let res = button.apply(*val);
                if res < 10_000 && !reachable.contains(&res) {
                    reachable.insert(res);
                    next_gen.insert(res);
                }
            }
        }
        generation += 1;
        curr_gen = next_gen;
    }
    (part1, reachable.into_iter().sum())
}
