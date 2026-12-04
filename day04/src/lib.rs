use std::io::BufRead;

pub fn run<R: BufRead>(reader: R) -> (usize, usize) {
    let mut total_1 = 0;
    let mut complete_string = [0u8; 25000];
    let mut complete_string_idx = 0;

    for line in reader.lines().map(|line| line.unwrap()) {
        let line = line.as_bytes();
        total_1 += scanl(line);
        complete_string[complete_string_idx..complete_string_idx + line.len()].copy_from_slice(line);
        complete_string_idx += line.len();
    }

    (total_1, scanl(&complete_string[..complete_string_idx]))
}

fn scanl(line: &[u8]) -> usize {
    'next_candidate: for cand_len in 1.. {
        let mut cand = Vec::from(&line[0..cand_len]);
        for chk_idx in cand_len..line.len() {
            let candidate_index = chk_idx % cand.len();

            if line[chk_idx] == '?' as u8 {
                continue;
            }
            if cand[candidate_index] == '?' as u8 {
                cand[candidate_index] = line[chk_idx];
                continue;
            }
            if cand[candidate_index] != line[chk_idx] {
                continue 'next_candidate;
            }
        }
        return cand_len;
    }
    unreachable!()
}

#[test]
fn test_scanl() {
    assert_eq!(5, scanl("o??v???y".as_bytes()));
    assert_eq!(1, scanl("??b?????".as_bytes()));
    assert_eq!(4, scanl("??bg?v??".as_bytes()));
    assert_eq!(16, scanl("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".as_bytes()));
}