//! Spell check performance benchmarks

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use spellcli::config::schema::Config;
use spellcli::spellcheck::engine::SpellChecker;

const SHORT_INPUT: &str = "npm isntall express";
const MEDIUM_INPUT: &str = "npm isntall express and cors middleware for react compnent";
const LONG_INPUT: &str =
    "crete a react compnent with useEfect hook that fetches data from api endpoint";

const SUGGEST_CASES: &[(&str, &str)] = &[
    ("transposition", "isntall"),
    ("deletion", "compnent"),
    ("insertion", "reacct"),
    ("case_error", "UseEffect"),
    ("correct_word", "install"),
];

fn make_checker() -> SpellChecker {
    // SpellcheckConfig has no Default impl — extract it from Config::default()
    let config = Config::default().spellcheck;
    SpellChecker::new(&config).unwrap()
}

fn benchmark_spell_check(c: &mut Criterion) {
    let checker = make_checker();

    let inputs: &[(&str, &str)] = &[
        ("short", SHORT_INPUT),
        ("medium", MEDIUM_INPUT),
        ("long", LONG_INPUT),
    ];

    let mut group = c.benchmark_group("spell_check");

    for (label, input) in inputs {
        group.throughput(Throughput::Bytes(input.len() as u64));

        group.bench_with_input(BenchmarkId::new("latency", label), input, |b, input| {
            b.iter(|| checker.check(black_box(input)));
        });
    }

    group.finish();
}

fn benchmark_suggestions(c: &mut Criterion) {
    let checker = make_checker();

    let mut group = c.benchmark_group("suggestions");

    for (label, word) in SUGGEST_CASES {
        group.throughput(Throughput::Bytes(word.len() as u64));

        group.bench_with_input(BenchmarkId::new("suggest", label), word, |b, word| {
            b.iter(|| checker.suggest(black_box(word)));
        });
    }

    group.finish();
}

fn benchmark_scaling(c: &mut Criterion) {
    let checker = make_checker();

    let scaling_inputs: Vec<(usize, String)> = [5, 10, 25, 50, 100]
        .iter()
        .map(|&n| {
            let words = std::iter::repeat("isntall install compnent react ")
                .flat_map(|chunk| chunk.split_whitespace())
                .take(n)
                .collect::<Vec<_>>()
                .join(" ");
            (n, words)
        })
        .collect();

    let mut group = c.benchmark_group("scaling");

    for (word_count, input) in &scaling_inputs {
        group.throughput(Throughput::Elements(*word_count as u64));

        group.bench_with_input(BenchmarkId::new("words", word_count), input, |b, input| {
            b.iter(|| checker.check(black_box(input.as_str())));
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    benchmark_spell_check,
    benchmark_suggestions,
    benchmark_scaling
);
criterion_main!(benches);
