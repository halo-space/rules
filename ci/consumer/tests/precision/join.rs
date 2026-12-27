use rules::{Compiler, Engine, Fact, Limits, error::Code};
use serde_json::{Value, json};

use super::number;

fn build(condition: &str, limits: Limits) -> Engine {
    Compiler::with_limits(limits)
        .compile(json!({
            "schemaVersion":"1.0","id":"join","rules":[{
                "id":"pairs","when":[{"type":"a","as":"a"},
                {"type":"b","as":"b","where":condition}],"then":[]
            }]
        }))
        .unwrap()
}

fn item(kind: &str, id: &str, key: &Value) -> Fact {
    Fact::new(kind, id, json!({"key":key,"group":"g"}))
}

#[test]
fn single_and_composite_keys_preserve_exact_hits_and_visit_budgets() {
    for suffix in [
        "",
        " && a.key == b.key",
        " && b.group == a.group",
        " && b.group == a.group && a.key == b.key && b.key == a.data.key",
    ] {
        let mut limits = Limits::default();
        // Three prefixes, four indexed candidates and four actual matches.
        limits.run.max_visits = 11;
        let indexed = build(&format!("b.key == a.key{suffix}"), limits);
        let scan = build(
            &format!("b.data['key'] == a.key{suffix}"),
            Limits::default(),
        );
        for (x, y, duplicate) in [
            (
                number("18446744073709551616"),
                number("18446744073709551617"),
                json!(2.0_f64.powi(64)),
            ),
            (
                number("-9223372036854775809"),
                number("-9223372036854775810"),
                number("-9223372036854775809"),
            ),
            (
                number("10000000000000000303786028427003666890752"),
                number("10000000000000000303786028427003666890753"),
                json!(1e40),
            ),
            (
                number(&"9".repeat(1024)),
                number(&format!("{}8", "9".repeat(1023))),
                number(&"9".repeat(1024)),
            ),
        ] {
            let facts = vec![
                item("a", "x", &x),
                item("a", "y", &y),
                item("a", "zero", &json!(0)),
                item("b", "first", &y),
                item("b", "second", &duplicate),
                item("b", "third", &json!(-0.0)),
                item("b", "last", &x),
            ];
            let actual = indexed.execute(facts.clone()).unwrap();
            let expected = scan.execute(facts).unwrap();
            assert_eq!(actual.stats.visits, 11);
            assert_eq!(expected.stats.visits, 15);
            assert_eq!(actual.matched, expected.matched);
            let pairs: Vec<_> = actual
                .matched
                .iter()
                .map(|hit| (hit.bindings["a"].id.as_str(), hit.bindings["b"].id.as_str()))
                .collect();
            assert_eq!(
                pairs,
                [
                    ("x", "second"),
                    ("x", "last"),
                    ("y", "first"),
                    ("zero", "third")
                ]
            );
        }
    }
}

#[test]
fn failed_keys_keep_ordered_errors_and_original_byte_cost() {
    let x = number("18446744073709551616");
    for (other, bytes, code) in [
        ("1e99999", 128, Code::ExpressionEvaluation),
        ("18446744073709551616.0", 20, Code::ResourceLimitExceeded),
        ("18446744073709551617", 19, Code::ResourceLimitExceeded),
    ] {
        let mut limits = Limits::default();
        limits.run.max_value_bytes = bytes;
        let scan = build("b.data['key'] == a.key", limits);
        let indexed = build("b.key == a.key", limits);
        for (a, b) in [(&x, &number(other)), (&number(other), &x)] {
            let facts = vec![item("a", "one", a), item("b", "two", b)];
            let error = indexed.execute(facts.clone()).unwrap_err();
            assert_eq!(error.code(), code);
            assert_eq!(error, scan.execute(facts).unwrap_err());
        }
    }
}
