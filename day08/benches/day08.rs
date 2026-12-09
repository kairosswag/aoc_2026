use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day08");
    let Ok(input) = std::fs::read(path) else {
        eprintln!("skip day08: no input at {path}");
        return;
    };
    c.bench_function("day08", |b| b.iter(|| day08::run(black_box(&input[..]))));
}

criterion_group!(benches, bench);
criterion_main!(benches);
