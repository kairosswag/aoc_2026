use itertools::Itertools;
use micromap::Map;
use std::io;

fn main() {
    let mut map: Map<String, u32, 1024> = Map::new();
    println!("go");
    let lines = io::stdin().lines();
    for line in lines {
        let line = line.expect("Failed to read line");
        map.entry(line).and_modify(|count| *count += 1).or_insert(1);
    }

    let sorted = map
        .iter()
        .sorted_by(|a, b| b.1.cmp(&a.1));


    let rs = sorted.as_ref().into_iter().take(3)
        .map(|(k, _v)| k.parse::<u32>().expect("could not parse"))
        .fold(1u32, |a, b| a * b);

    let rs2 = sorted.rev().take(3)
        .map(|(k, _v)| k.parse::<u32>().expect("could not parse"))
        .fold(1u32, |a, b| a * b);



    println!("{rs}\n{rs2}");
}