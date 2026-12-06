use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day06");
    let Ok(input) = std::fs::read(path) else {
        eprintln!("skip day06: no input at {path}");
        return;
    };
    c.bench_function("day06", |b| b.iter(|| day06::run(black_box(&input[..]))));
}

criterion_group!(benches, bench);
criterion_main!(benches);
