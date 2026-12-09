use std::io::BufRead;

pub fn run<R: BufRead>(reader: R) -> (String, String) {
    let (pattern, start, length) = parse_lines(reader);

    let mut res_p1 = Vec::new();
    for i in start..start + length {
        res_p1.push(determine_origin(&pattern, i));
    }

    let mut res_p2 = Vec::new();
    for i in start + 100000000000000..start + 100000000000000 + length {
        res_p2.push(determine_origin(&pattern, i));
    }

    (res_p1.iter().collect::<String>(), res_p2.iter().collect::<String>())
}

fn determine_origin(pattern: &[u8], start: usize) -> char {
    let mut index = start;
    while index > pattern.len() {
        let (step, pos) = stp_for_idx(index - pattern.len());
        index = step + step - pos - 1;
    }
    pattern[index - 1] as char
}

fn parse_lines<R: BufRead>(reader: R) -> (Vec<u8>, usize, usize) {
    let mut lines = reader.lines();
    unsafe {
        let pattern: Vec<u8> = lines
            .next()
            .expect("no pattern")
            .unwrap().as_bytes().iter().skip(6).map(|&b| b).collect();
        let start: usize = lines
            .next()
            .expect("no start")
            .unwrap()
            .get_unchecked(16..)
            .parse()
            .expect("no start");
        let length: usize = lines
            .next()
            .expect("no length")
            .unwrap()
            .get_unchecked(17..)
            .parse()
            .expect("no length");
        (pattern, start, length)
    }
}

/// remember: index without offset
/// (step, index in step)
fn stp_for_idx(idx: usize) -> (usize, usize) {
    // Mitternachtsformel go!
    let quot = usize::isqrt(8 * (idx) + 1);
    let exact = quot * quot == 8 * (idx) + 1;
    let step = (quot - 1) / 2;

    // if the square comes out exact, it is the last element of the step. if not it is already part of the next
    if exact {
        (step, step - 1)
    } else {
        let first_index = (step * (step + 1)) / 2 + 1;
        (step + 1, idx - first_index)
    }
}

#[test]
fn test_step() {
    assert_eq!(stp_for_idx(3), (2, 1));
    assert_eq!(stp_for_idx(5), (3, 1));
    assert_eq!(stp_for_idx(6), (3, 2));
}
