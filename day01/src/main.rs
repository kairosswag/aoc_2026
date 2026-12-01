use hashbrown::HashMap;
use std::io;
use std::io::{stdout, BufRead, Write};

fn main() {
    let mut map: HashMap<u32, u32> = HashMap::new();

    let stdin = io::stdin();
    /**
    let mut stdout = io::stdout();
    stdout
        .lock()
        .write(&['g' as u8, 'o' as u8, '\n' as u8])
        .expect("Could not write out.");
    stdout.flush().expect("Could not write 'go'");
    **/
    let stdinlck = stdin.lock();

    for line in stdinlck.lines() {
        let num: u32 = line
            .expect("Failed to read line")
            .parse()
            .expect("Could not parse input");
        map.entry(num).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut vec = map.into_iter().collect::<Vec<(u32, u32)>>();
    vec.sort_by(|a, b| a.1.cmp(&b.1));

    let rs: u32 = vec[vec.len() - 1].0 * vec[vec.len() - 2].0 * vec[vec.len() - 3].0;
    let rs2: u32 = vec[0].0 * vec[1].0 * vec[2].0;

    let mut lock = stdout().lock();
    lock.write(&rs.to_string().as_bytes())
        .expect("Could not write out.");
    lock.write(&['\n' as u8]).expect("Could not write out.");
    lock.write(&rs2.to_string().as_bytes())
        .expect("Could not write out.");
}
