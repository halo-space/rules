use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use rules::{Engine, Fact};
use serde_json::json;

const SIZES: [usize; 3] = [100, 1_000, 10_000];
const USER_COUNT: usize = 32;
const TENANT_COUNT: usize = 4;

const ALPHA_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "alpha_benchmark",
  "rules": [
    {
      "id": "active_order",
      "when": [
        { "type": "order", "as": "order", "where": "order.active == true" }
      ],
      "then": []
    }
  ]
}
"#;

const INDEXED_STRING_JOIN_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_join_benchmark",
  "rules": [
    {
      "id": "active_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.userId == user.id && order.active == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

const INDEXED_NUMBER_JOIN_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_number_join_benchmark",
  "rules": [
    {
      "id": "active_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.userKey == user.key && order.active == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

const FALLBACK_NUMBER_JOIN_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "fallback_join_benchmark",
  "rules": [
    {
      "id": "active_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.active == true && order.userKey == user.key"
        }
      ],
      "then": []
    }
  ]
}
"#;

const INDEXED_COMPOSITE_JOIN_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_composite_join_benchmark",
  "rules": [
    {
      "id": "active_tenant_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.tenant == user.tenant && order.userKey == user.key && order.active == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

const INDEXED_SINGLE_COMPONENT_JOIN_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_single_component_join_benchmark",
  "rules": [
    {
      "id": "active_tenant_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.tenant == user.tenant && order.active == true && order.userKey == user.key"
        }
      ],
      "then": []
    }
  ]
}
"#;

const EXISTS_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "exists_benchmark",
  "rules": [
    {
      "id": "enabled_signal_exists",
      "when": [
        { "type": "account", "as": "account" },
        {
          "type": "signal",
          "as": "signal",
          "cardinality": "exists",
          "where": "signal.enabled == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

const NOT_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "not_benchmark",
  "rules": [
    {
      "id": "blocked_signal_absent",
      "when": [
        { "type": "account", "as": "account" },
        {
          "type": "signal",
          "as": "signal",
          "cardinality": "not",
          "where": "signal.blocked == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

fn configure(group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>) {
    group.sample_size(20);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));
}

fn alpha_filter(c: &mut Criterion) {
    let engine = Engine::from_json(ALPHA_RULE).expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/alpha_filter");
    configure(&mut group);

    for size in SIZES {
        let facts = alpha_facts(size);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));
        group.bench_with_input(BenchmarkId::from_parameter(size), &facts, |b, facts| {
            b.iter_batched(
                || facts.clone(),
                |facts| black_box(engine.execute(facts).expect("benchmark should execute")),
                BatchSize::SmallInput,
            );
        });
    }

    group.finish();
}

fn beta_join(c: &mut Criterion) {
    let indexed_string =
        Engine::from_json(INDEXED_STRING_JOIN_RULE).expect("benchmark rule should compile");
    let indexed_number =
        Engine::from_json(INDEXED_NUMBER_JOIN_RULE).expect("benchmark rule should compile");
    let fallback_number =
        Engine::from_json(FALLBACK_NUMBER_JOIN_RULE).expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/beta_join");
    configure(&mut group);

    for size in SIZES {
        let string_facts = string_join_facts(size);
        let number_facts = number_join_facts(size);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("indexed_string", size),
            &string_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| {
                        black_box(
                            indexed_string
                                .execute(facts)
                                .expect("benchmark should execute"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("indexed_number", size),
            &number_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| {
                        black_box(
                            indexed_number
                                .execute(facts)
                                .expect("benchmark should execute"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("fallback_number", size),
            &number_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| {
                        black_box(
                            fallback_number
                                .execute(facts)
                                .expect("benchmark should execute"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

fn composite_join(c: &mut Criterion) {
    let composite =
        Engine::from_json(INDEXED_COMPOSITE_JOIN_RULE).expect("benchmark rule should compile");
    let single = Engine::from_json(INDEXED_SINGLE_COMPONENT_JOIN_RULE)
        .expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/composite_join");
    configure(&mut group);

    for size in SIZES {
        let facts = composite_join_facts(size);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("indexed_composite", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(composite.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("indexed_single_component", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(single.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

fn quantified(c: &mut Criterion) {
    let exists = Engine::from_json(EXISTS_RULE).expect("benchmark rule should compile");
    let not = Engine::from_json(NOT_RULE).expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/quantified_alpha");
    configure(&mut group);

    for size in SIZES {
        let exists_facts = signal_facts(size, true);
        let not_facts = signal_facts(size, false);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("exists_match_last", size),
            &exists_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(exists.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("not_no_match", size),
            &not_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(not.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

fn alpha_facts(size: usize) -> Vec<Fact> {
    (0..size)
        .map(|index| {
            Fact::new(
                "order",
                format!("order-{index}"),
                json!({ "active": index % 2 == 0 }),
            )
        })
        .collect()
}

fn string_join_facts(order_count: usize) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(USER_COUNT + order_count);
    for key in 0..USER_COUNT {
        facts.push(Fact::new("user", format!("user-{key}"), json!({})));
    }
    for index in 0..order_count {
        let key = index % USER_COUNT;
        facts.push(Fact::new(
            "order",
            format!("order-{index}"),
            json!({ "userId": format!("user-{key}"), "active": index % 2 == 0 }),
        ));
    }
    facts
}

fn number_join_facts(order_count: usize) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(USER_COUNT + order_count);
    for key in 0..USER_COUNT {
        facts.push(Fact::new(
            "user",
            format!("user-{key}"),
            json!({ "key": key }),
        ));
    }
    for index in 0..order_count {
        let key = index % USER_COUNT;
        facts.push(Fact::new(
            "order",
            format!("order-{index}"),
            json!({ "userKey": key, "active": index % 2 == 0 }),
        ));
    }
    facts
}

fn composite_join_facts(order_count: usize) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(USER_COUNT + order_count);
    for key in 0..USER_COUNT {
        facts.push(Fact::new(
            "user",
            format!("user-{key}"),
            json!({
                "tenant": format!("tenant-{}", key % TENANT_COUNT),
                "key": key,
            }),
        ));
    }
    for index in 0..order_count {
        let key = index % USER_COUNT;
        facts.push(Fact::new(
            "order",
            format!("order-{index}"),
            json!({
                "tenant": format!("tenant-{}", key % TENANT_COUNT),
                "userKey": key,
                "active": index % 2 == 0,
            }),
        ));
    }
    facts
}

fn signal_facts(size: usize, exists: bool) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(size + 1);
    facts.push(Fact::new("account", "account-1", json!({})));
    for index in 0..size {
        facts.push(Fact::new(
            "signal",
            format!("signal-{index}"),
            json!({
                "enabled": exists && index + 1 == size,
                "blocked": false,
            }),
        ));
    }
    facts
}

criterion_group!(matcher, alpha_filter, beta_join, composite_join, quantified);
criterion_main!(matcher);
