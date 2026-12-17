use rules::{Cache, Engine, ErrorCode, Fact, Limits, error::Phase};
use serde_json::{Value, json};

fn config(payloads: &Value) -> String {
    json!({"schemaVersion":"1.0","id":"prepared","payloads":payloads,"rules":[]}).to_string()
}

#[test]
fn failures_are_compile_errors_and_are_never_cached() {
    let cache = Cache::new(4).expect("valid cache");
    for (expression, code) in [
        ("1 / 0", ErrorCode::ExpressionEvaluation),
        ("base + 2", ErrorCode::InvalidSchema),
        ("later", ErrorCode::UnknownPatternReference),
        ("value", ErrorCode::UnknownPatternReference),
        ("true || unknown", ErrorCode::UnknownPatternReference),
    ] {
        let source = config(&json!([
            {"name":"base","value":3},
            {"name":"value","type":"boolean","expression":expression},
            {"name":"later","value":true}
        ]));
        let error = Engine::from_json_cached(source, &cache).expect_err("invalid declaration");
        assert_eq!(error.code(), &code);
        assert_eq!(
            error.location().expect("compile error").phase(),
            Phase::Compile
        );
        assert_eq!(error.path(), Some("payloads[1].expression"));
        assert!(cache.is_empty());
    }
}

#[test]
fn prepared_values_are_bounded_across_declarations_and_cache_entries() {
    let cache = Cache::new(2).expect("valid cache");
    let source = config(&json!([
        {"name":"base","value":"x"},
        {"name":"copy","expression":"[base, base]"}
    ]));
    let compile = |max_payload_bytes| {
        Engine::from_json_cached_with_limits(
            &source,
            &cache,
            Limits {
                max_payload_bytes,
                ..Limits::default()
            },
        )
    };
    compile(12).expect("three plus nine bytes");
    let error = compile(11).expect_err("smaller compilation budget");
    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("payloads[1].expression"));
    assert_eq!(error.location().expect("limit error").phase(), Phase::Limit);
    assert_eq!(cache.len(), 1);
}

#[test]
fn prepared_payloads_and_fact_dependent_vars_have_distinct_lifetimes() {
    let source = json!({"schemaVersion":"1.0","id":"reused","payloads":[
        {"name":"base","value":{"min":10}},
        {"name":"threshold","type":"number","expression":"base.min + 1"},
        {"name":"guard","type":"boolean","expression":"true || 1 / 0 > 0"}
    ],"rules":[{"id":"matches","vars":[{"name":"score","expression":"o.amount + threshold"}],
        "when":[{"type":"order","as":"o","where":"guard && o.amount >= threshold"}],
        "then":[{"type":"assign","target":"o.score","value":"score"},
                {"type":"event","event":"seen","payload":{"min":"{{base.min}}","score":"{{o.score}}"}}]
    }]});
    let cache = Cache::new(1).expect("valid cache");
    for amount in [11, 10, 30] {
        let engine = Engine::from_json_cached(source.to_string(), &cache).expect("valid plan");
        let decision = engine
            .execute(Fact::new("order", "one", json!({"amount":amount})))
            .expect("valid run");
        if amount < 11 {
            assert_eq!(decision.events.len(), 0);
        } else {
            assert_eq!(
                decision.events[0].payload,
                json!({"min":10,"score":amount+11})
            );
        }
    }
    assert_eq!(cache.len(), 1);
}

#[test]
fn temporary_arrays_and_cross_declaration_depth_are_bounded() {
    let input = config(&json!([
        {"name":"base","value":"x"},
        {"name":"size","expression":"list.length([base,base])"}
    ]));
    let compile = |max_payload_bytes| {
        Engine::from_json_with_limits(
            &input,
            Limits {
                max_payload_bytes,
                ..Limits::default()
            },
        )
    };
    compile(9).expect("temporary array fits exactly");
    let error = compile(8).expect_err("array too large even though length is small");
    assert_eq!(error.path(), Some("payloads[1].expression"));
    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);

    let input = config(&json!([
        {"name":"a","value":[1]},
        {"name":"b","expression":"[a]"},
        {"name":"c","expression":"[b]"}
    ]));
    let error = Engine::from_json_with_limits(
        input,
        Limits {
            max_expression_depth: 2,
            ..Limits::default()
        },
    )
    .expect_err("composed array too deep");
    assert_eq!(error.path(), Some("payloads[2].expression"));
    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
}
