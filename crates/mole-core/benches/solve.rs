use criterion::{black_box, criterion_group, criterion_main, Criterion};
use mole_core::board::Board;
use mole_core::solver::solve;

fn bench_solve(c: &mut Criterion) {
    for n in [3, 4, 5, 10, 20] {
        let mut board = Board::new(n);
        let mut x = 0x1234_5678_9abc_def0u64.wrapping_add(n as u64);
        for _ in 0..(n * n / 3 + 1) {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            board.toggle_index((x >> 33) as usize % (n * n));
        }
        c.bench_function(&format!("solve_{n}x{n}"), |b| {
            b.iter(|| black_box(solve(black_box(&board))))
        });
    }
}

criterion_group!(benches, bench_solve);
criterion_main!(benches);
