use rules::{Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

use super::Calls;

fn rule(mode: &str, condition: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"offers","rules":[{
        "id":"pick","vars":[
            {"name":"unused","expression":"watch(1 / 0)"},
            {"name":"price","expression":"watch(o.qty)"},
            {"name":"alias","expression":"price"},
            {"name":"total","expression":"watch(alias + u.base)"},
            {"name":"ratio","expression":"10 / alias"}
        ],
        "when":[{"type":"user","as":"u"},{"type":"order","as":"o","mode":mode,"where":condition}],
        "then":[]
    }]})
}

fn facts() -> Vec<Fact> {
    vec![
        Fact::new("user", "a", json!({"base":10})),
        Fact::new("user", "b", json!({"base":20})),
        Fact::new("order", "low", json!({"qty":1})),
        Fact::new("order", "skip", json!({"skip":true})),
        Fact::new("order", "zero", json!({"qty":0})),
        Fact::new("order", "high", json!({"qty":3})),
    ]
}

#[test]
fn changing_reads_follow_each_candidate_and_prefix() -> Result<(), Error> {
    let calls = Calls::default();
    for mode in ["one", "exists", "not"] {
        let input = rule(
            mode,
            "is_missing(o.skip) && alias > 0 && total > 12 && price == alias",
        );
        let engine = calls.compiler(&Limits::default())?.compile(input)?;
        let result = engine.execute(facts())?;
        let expected = if mode == "one" {
            vec![1, 11, 0, 3, 13, 1, 21, 0, 3, 23]
        } else {
            vec![1, 11, 0, 3, 13, 1, 21]
        };
        assert_eq!(
            calls.take(),
            expected.into_iter().map(Value::from).collect::<Vec<_>>()
        );
        assert_eq!(result.stats.visits, if mode == "one" { 10 } else { 7 });
        let hits = match mode {
            "one" => 3,
            "exists" => 2,
            _ => 0,
        };
        assert_eq!(result.stats.hits, hits);
    }
    Ok(())
}

#[test]
fn visits_then_calls_then_arithmetic_fail_in_order() -> Result<(), Error> {
    let calls = Calls::default();
    for (visits, max_calls, path, resource) in [
        (4, 1, "rules[0].when[1]", Some("matcher candidate visits")),
        (5, 1, "rules[0].vars[1].expression", Some("function calls")),
        (5, 2, "rules[0].vars[4].expression", None),
    ] {
        let mut limits = Limits::default();
        limits.run.max_visits = visits;
        limits.run.max_calls = max_calls;
        let input = rule("one", "is_missing(o.skip) && price == alias && ratio > 0");
        let engine = calls.compiler(&limits)?.compile(input)?;
        let error = engine.execute(facts()).unwrap_err();
        assert_eq!(error.path(), Some(path));
        assert_eq!(error.rule_id(), Some("pick"));
        if let Some(resource) = resource {
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.location().unwrap().path(), resource);
            assert_eq!(calls.take(), [json!(1)]);
        } else {
            assert_eq!(error.code(), Code::ExpressionEvaluation);
            assert_eq!(calls.take(), [json!(1), json!(0)]);
        }

        let next = vec![
            Fact::new("user", "c", json!({"base":30})),
            Fact::new("order", "fresh", json!({"qty":3})),
        ];
        assert_eq!(engine.execute(next)?.stats.hits, 1);
        assert_eq!(calls.take(), [json!(3)]);
    }
    Ok(())
}
