use itertools::Itertools;
use micromap::Map;
use std::io;

fn main() {
    let lines = io::stdin().lines();
    let mut map: Map<String, u32, 1024> = Map::new();
    for line in lines {
        let line = line.expect("Failed to read line");
        map.entry(line).and_modify(|count| *count += 1).or_insert(1);
    }

    let rs = map
        .iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .map(|(k, v)| k.parse::<u32>().expect("could not parse"))
        .fold(1u32, |a, b| a * b);


    let rs2 = map
        .iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .take(3)
        .map(|(k, v)| k.parse::<u32>().expect("could not parse"))
        .fold(1u32, |a, b| a * b);

    println!("{rs} {rs2}");
}