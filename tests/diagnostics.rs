use rules::error::Phase;
use rules::{Engine, Error, ErrorCode, Fact};
use serde_json::{Value, json};

fn compile(rule: &Value) -> Result<Engine, Error> {
    Engine::from_json(
        json!({"schemaVersion":"1.0","id":"diagnostics","rules":[
            {"id":"disabled","enabled":false,"when":[{"type":"order","as":"o"}],"then":[]},
            rule
        ]})
        .to_string(),
    )
}

fn assert_location(error: &Error, phase: Phase, path: &str) {
    let location = error.location().expect("structured location");
    assert_eq!(location.phase(), phase);
    assert_eq!(location.path(), path);
    assert_eq!(error.path(), Some(path));
}

#[test]
fn compile_and_match_errors_keep_source_indices() {
    let mut rule = json!({"id":"check","when":[
        {"type":"order","as":"o"},
        {"type":"order","as":"p","where":"typo.qty > 0"}
    ],"then":[]});
    for condition in ["typo.qty > 0", "p.qty +"] {
        rule["when"][1]["where"] = json!(condition);
        let error = compile(&rule).expect_err("invalid condition");
        assert_eq!(error.rule_id(), Some("check"));
        assert_location(&error, Phase::Compile, "rules[1].when[1].where");
    }
    rule["when"][1]["where"] = json!("p.qty > 0");
    let engine = compile(&rule).unwrap();
    let error = engine
        .execute(Fact::new("order", "o1", json!({"qty":true})))
        .unwrap_err();
    assert_location(&error, Phase::Match, "rules[1].when[1].where");
    let error = engine
        .execute(vec![
            Fact::new("order", "o1", json!({})),
            Fact::new("order", "o2", json!([])),
        ])
        .unwrap_err();
    assert_location(&error, Phase::Fact, "facts[1].data");
}

#[test]
fn errors_point_to_the_failing_var_even_in_a_dependency_chain() {
    let mut rule = json!({"id":"check","vars":[
        {"name":"unit","expression":"o.total / o.qty"},
        {"name":"large","expression":"unit > 10"}
    ],"when":[{"type":"order","as":"o","where":"large"}],"then":[]});
    let fact = Fact::new("order", "o1", json!({"qty":0,"total":10}));
    let error = compile(&rule).unwrap().execute(fact.clone()).unwrap_err();
    assert_location(&error, Phase::Match, "rules[1].vars[0].expression");
    rule["when"][0]["where"] = json!("true");
    rule["then"] = json!([{"type":"assign","target":"o.big","value":"large"}]);
    let error = compile(&rule).unwrap().execute(fact).unwrap_err();
    assert_location(&error, Phase::Action, "rules[1].vars[0].expression");
    rule["vars"][0]["expression"] = json!("later.qty");
    let error = compile(&rule).unwrap_err();
    assert_location(&error, Phase::Compile, "rules[1].vars[0].expression");
}

#[test]
fn invalid_targets_fail_before_execution_even_when_disabled() {
    for target in [
        "o.items[abc]",
        "o.items[]",
        "o.items[-1]",
        "o.items[+1]",
        "o.items[0]x",
        "o.items]",
        "o.items[0",
        "o.items.[0]",
        "o.id[0]",
        "o.data[0]",
        "o.items[18446744073709551616]",
    ] {
        let rule = json!({"id":"set","enabled":false,"when":[{"type":"order","as":"o"}],
            "then":[{"type":"assign","target":target,"value":"1"}]});
        let error = compile(&rule).expect_err(target);
        assert_eq!(error.code(), &ErrorCode::ActionTargetNotFound);
        assert_eq!(error.rule_id(), Some("set"));
        assert_location(&error, Phase::Compile, "rules[1].then[0].target");
    }
}

#[test]
fn compiled_indexes_check_the_current_container_and_keep_the_original_path() {
    let rule = json!({"id":"set","when":[{"type":"order","as":"o"}],
        "then":[{"type":"assign","target":"o.data.items[0][1]","value":"9"}]});
    let engine = compile(&rule).unwrap();
    let decision = engine
        .execute(Fact::new("order", "x", json!({"items":[[1,2]]})))
        .unwrap();
    assert_eq!(decision.facts[0].data["items"][0][1], 9);
    assert_eq!(decision.updates[0].path, "o.data.items[0][1]");
    let error = engine
        .execute(Fact::new("order", "x", json!({"items":[[1]]})))
        .unwrap_err();
    assert_location(&error, Phase::Action, "rules[1].then[0]");
}

#[test]
fn var_declarations_reject_collisions_and_invalid_dependencies() {
    for (name, expr, code, field) in [
        ("o", "1", ErrorCode::InvalidSchema, "name"),
        ("not-valid", "1", ErrorCode::InvalidSchema, "name"),
        ("previous", "1", ErrorCode::InvalidSchema, "name"),
        ("new", " ", ErrorCode::InvalidSchema, "expression"),
        (
            "new",
            "later",
            ErrorCode::UnknownExpressionReference,
            "expression",
        ),
        (
            "new",
            "new",
            ErrorCode::UnknownExpressionReference,
            "expression",
        ),
        (
            "new",
            "p.qty",
            ErrorCode::UnknownPatternReference,
            "expression",
        ),
    ] {
        let rule = json!({"id":"check","vars":[
            {"name":"previous","expression":"1"},
            {"name":name,"expression":expr},
            {"name":"later","expression":"1"}
        ],"when":[{"type":"order","as":"o","where":"new > 0"},{"type":"payment","as":"p"}],"then":[]});
        let error = compile(&rule).expect_err("invalid var declaration");
        assert_eq!(error.code(), &code);
        assert_location(&error, Phase::Compile, &format!("rules[1].vars[1].{field}"));
    }
}

#[test]
fn payload_errors_distinguish_the_literal_from_the_expression() {
    for (field, value) in [("value", json!(42)), ("expression", json!("42"))] {
        let input = json!({"schemaVersion":"1.0","id":"config","rules":[],
            "payloads":[{"name":"threshold","type":"boolean",field:value}]});
        let error = Engine::from_json(input.to_string()).expect_err("wrong payload type");
        assert_location(&error, Phase::Compile, &format!("payloads[0].{field}"));
    }
}

#[test]
fn fact_limit_preserves_the_resource_and_input_path() {
    let input = json!({"schemaVersion":"1.0","id":"size","rules":[]});
    let engine = Engine::from_json_with_limits(
        input.to_string(),
        rules::Limits {
            max_fact_bytes: 2,
            ..rules::Limits::default()
        },
    )
    .expect("valid rules");
    let error = engine
        .execute(vec![
            Fact::new("order", "a", json!({})),
            Fact::new("order", "b", json!({"x":1})),
        ])
        .expect_err("oversized data");
    let location = error.location().expect("limit location");
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), "fact bytes");
    assert_eq!(error.path(), Some("facts[1].data"));
}
