use criterion::{black_box, criterion_group, criterion_main, Criterion};
use vaulta_credit_matching::{MatchingEngine, CreditOrder, OrderSide};
use rust_decimal_macros::dec;

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("match_1000_orders", |b| {
        let mut engine = MatchingEngine::new();
        b.iter(|| {
            // Setup logic would be outside loop in real bench, 
            // but this tests insertion + match speed.
            let order = CreditOrder::new(
                "vault_bench".to_string(),
                OrderSide::Lend,
                dec!(100.0),
                dec!(0.05),
                3600
            );
            engine.process_order(black_box(order)).unwrap();
        })
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
