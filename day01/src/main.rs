use hashbrown::HashMap;
use std::io;
use std::io::{BufRead, Read, Write, stdout};

const ZERRO: u32 = '0' as u32;

fn main() {
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut input = [0u8; usize::pow(2, 13)];

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    stdout
        .lock()
        .write(&['g' as u8, 'o' as u8, '\n' as u8])
        .expect("Could not write out.");
    stdout.flush().expect("Could not write 'go'");
    let mut stdinlck = stdin.lock();
    let len = stdinlck.read(&mut input).unwrap();
    for num in input[..len].chunks(4).map(|chunk| {
        (chunk[0] as u32 - ZERRO) * 100 + (chunk[1] as u32 - ZERRO) * 10 + (chunk[2] as u32 - ZERRO)
    }) {
        map.entry(num).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut vec = map.into_iter().collect::<Vec<(u32, u32)>>();
    vec.sort_by(|a, b| a.1.cmp(&b.1));

    let rs: u32 = vec[vec.len() - 1].0 * vec[vec.len() - 2].0 * vec[vec.len() - 3].0;
    let rs2: u32 = vec[0].0 * vec[1].0 * vec[2].0;

    let mut lock = stdout.lock();
    lock.write(&rs.to_string().as_bytes())
        .expect("Could not write out.");
    lock.write(&['\n' as u8]).expect("Could not write out.");
    lock.write(&rs2.to_string().as_bytes())
        .expect("Could not write out.");
}
