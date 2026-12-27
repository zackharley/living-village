use criterion::{BatchSize, Criterion, black_box, criterion_group, criterion_main};
use village::*;
fn bench(c: &mut Criterion) {
    for n in [50, 100, 1000, 10000] {
        let w = World::new(7, n);
        c.bench_function(&format!("day/{n}"), |b| {
            b.iter_batched_ref(|| w.clone(), |x| x.advance(DAY), BatchSize::LargeInput)
        });
    }
    let mut w = World::new(7, 50);
    w.advance(180 * DAY);
    w.scenario("witness");
    c.bench_function("workshop-response", |b| {
        b.iter_batched_ref(|| w.clone(), |x| x.advance(1), BatchSize::SmallInput)
    });
    w.advance(7 * DAY);
    c.bench_function("evaluate", |b| {
        b.iter(|| black_box(&w.people[2]).evaluate(10, false, 7))
    });
    c.bench_function("snapshot", |b| {
        b.iter(|| serde_json::to_vec(black_box(&w)).unwrap())
    });
    c.bench_function("history", |b| {
        b.iter(|| {
            let mut w = World::new(7, 50);
            w.advance(DAY * 180);
            black_box(w)
        })
    });
}
criterion_group!(benches, bench);
criterion_main!(benches);
