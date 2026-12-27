use rules::error::{Code, Phase};
use rules::{Cache, Compiler, Engine, Fact, Limits};
use serde_json::{Value, json};

use super::number;

fn definition(condition: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"math","rules":[{
        "id":"check","when":[{"type":"row","as":"r","where":condition}],"then":[]
    }]})
}

fn row(value: &str) -> Fact {
    Fact::new("row", "a", json!({"n": number(value)}))
}

#[test]
fn wide_results_preserve_integer_tokens_and_signs() {
    let mut source = definition("r.n + 0 == r.n && r.n - 1 != r.n");
    source["rules"][0]["then"] = json!([{
        "type":"event","event":"values","payload":{
            "neg":"{{-r.n}}","sum":"{{r.n + 1}}","diff":"{{r.n - 1}}",
            "product":"{{r.n * -2}}","rem":"{{r.n % 2}}","other":"{{r.n % -2}}"
        }
    }]);
    let engine = Engine::build(source).unwrap();
    for n in [18_446_744_073_709_551_617_i128, -18_446_744_073_709_551_617] {
        let decision = engine.execute(row(&n.to_string())).unwrap();
        assert_eq!(decision.stats.hits, 1);
        assert_eq!(
            decision.events[0].payload,
            json!({
                "neg":-n,"sum":n+1,"diff":n-1,"product":n * -2,"rem":n % 2,"other":n % -2
            })
        );
    }
}

#[test]
fn checked_endpoints_restore_after_failure() {
    let min = i128::MIN.to_string();
    let max = i128::MAX.to_string();
    let too_large = (1_u128 << 127).to_string();
    let below_min = format!("-{}", (1_u128 << 127) + 1);
    let huge = "9".repeat(1024);
    for (n, expr) in [
        (&max, "r.n + 1 > 0"),
        (&min, "r.n - 1 < 1"),
        (&min, "-r.n < 0"),
        (&min, "r.n * -1 < 0"),
        (&too_large, "r.n + 0 > 0"),
        (&below_min, "r.n % 2 == 1"),
        (&huge, "r.n * 0 == 0"),
        (&huge, "0 - r.n == -1"),
        (&huge, "-r.n < 0"),
        (&huge, "1 / r.n == 1.0"),
        (&max, "r.n / 1 == 1.0"),
    ] {
        let engine = Engine::build(definition(expr)).unwrap();
        let mut batch = engine.batch([row(n), row("1")]);
        let error = batch.next().unwrap().unwrap_err();
        assert_eq!(error.code(), Code::ExpressionEvaluation);
        assert_eq!(error.location().unwrap().phase(), Phase::Match);
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
        assert_eq!(batch.next().unwrap().unwrap().stats.hits, 1);
    }
    for (n, expr) in [
        (&min, "r.n % -1 == 0 && r.n / 1 == r.n"),
        (&max, "r.n + 0 == r.n && r.n % 2 == 1"),
        (&huge, "r.n > 0 || r.n + 1 == 1"),
    ] {
        let engine = Engine::build(definition(expr)).unwrap();
        assert_eq!(engine.execute(row(n)).unwrap().stats.hits, 1);
    }
}

#[test]
fn division_and_mixed_inputs_never_round_an_integer_on_entry() {
    let exact = row("18446744073709551616");
    let lossy = row("18446744073709551617");
    for expr in ["r.n / 1", "r.n + 0.0", "1.0 * r.n", "r.n % 2.0"] {
        let engine = Engine::build(definition(&format!("{expr} >= 0"))).unwrap();
        assert_eq!(engine.execute(exact.clone()).unwrap().stats.hits, 1);
        let error = engine.execute(lossy.clone()).unwrap_err();
        assert!(error.message().contains("exactly"), "{error}");
    }
    let engine = Engine::build(definition("r.n + 1 == 101.0")).unwrap();
    assert_eq!(engine.execute(row("1e2")).unwrap().stats.hits, 1);
    let error = engine.execute(row("1e99999")).unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
}

#[test]
fn payloads_and_intermediate_values_use_the_existing_budgets() {
    let mut source = definition("r.n + 1 == next");
    source["payloads"] = json!([
        {"name":"base","value":number("99999999999999999999")},
        {"name":"next","expression":"base + 1"}
    ]);
    let cache = Cache::new(2).unwrap();
    for bytes in [20, 21] {
        let mut limits = Limits::default();
        limits.run.max_value_bytes = bytes;
        let engine = Compiler::with_limits(limits)
            .compile_cached(source.to_string(), &cache)
            .unwrap();
        let decision = engine.execute(row("99999999999999999999"));
        if bytes == 20 {
            let error = decision.unwrap_err();
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.location().unwrap().phase(), Phase::Limit);
            assert_eq!(error.path(), Some("rules[0].when[0].where"));
        } else {
            assert_eq!(decision.unwrap().stats.hits, 1);
        }
    }
    source["payloads"][0]["value"] = number(&i128::MAX.to_string());
    let error = Compiler::new().compile_cached(source, &cache).unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.location().unwrap().phase(), Phase::Compile);
    assert_eq!(error.path(), Some("payloads[1].expression"));
    assert_eq!(cache.len(), 1);
}
