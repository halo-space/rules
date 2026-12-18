use rules::{Cache, Engine, Fact};
use serde_json::json;

const SOURCE: &str = r#"{"id":"prices","schemaVersion":"1.0","payloads":[
    {"name":"obj","value":{"z":1,"a":2}},{"name":"min","type":"number","value":1.25}],
    "rules":[{"id":"check","when":[{"type":"order","as":"o","where":"o.price >= min"}],
    "then":[{"type":"event","event":"audit","payload":{"text":"value={{obj}}"}}]}]}"#;

fn fact() -> Fact {
    Fact::new("order", "1", json!({"price":1.25}))
}

#[test]
fn numbers_and_duplicates() {
    for raw in ["1.25", "-1.25", "2e-3", "18446744073709551615"] {
        assert!(rules::json::parse(raw).unwrap().is_number());
        let value = rules::json::parse(&format!(r#"{{"a":[{raw}]}}"#)).unwrap();
        assert!(value["a"][0].is_number());
    }
    assert!(rules::json::parse(r#"{"n":1.25,"items":[{"a":0,"\u0061":2}]}"#).is_err());
}

#[test]
fn cached_and_direct_outcomes_agree() {
    let cache = Cache::new(4).unwrap();
    for input in [
        SOURCE.to_owned(),
        SOURCE.replace(
            r#""text":"value={{obj}}""#,
            r#""z":"{{1/0}}","a":"{{1%0}}""#,
        ),
    ] {
        let other = input.replace(r#""z":1,"a":2"#, r#""a":2,"z":1"#).replace(
            r#""z":"{{1/0}}","a":"{{1%0}}""#,
            r#""a":"{{1%0}}","z":"{{1/0}}""#,
        );
        let cold = Engine::from_json_cached(&input, &cache)
            .unwrap()
            .execute(fact());
        let warm = Engine::from_json_cached(&other, &cache)
            .unwrap()
            .execute(fact());
        let direct = Engine::from_json(&other).unwrap().execute(fact());
        let structured = Engine::from_value(serde_json::from_str(&input).unwrap())
            .unwrap()
            .execute(fact());
        assert_eq!(direct, structured);
        assert_eq!(cold, warm);
        assert_eq!(warm, direct);
        if input.contains("1/0") {
            assert!(direct.unwrap_err().message().contains("remainder"));
        } else {
            assert_eq!(
                direct.unwrap().events[0].payload["text"],
                r#"value={"a":2,"z":1}"#
            );
        }
    }
    assert_eq!(cache.len(), 2);
}

#[test]
fn flow_accepts_numeric_configuration() {
    let graph = format!(
        r#"{{"id":"check","entry":"d","nodes":[{{"id":"d","kind":"decision","config":{{"rules":{SOURCE}}}}}]}}"#
    );
    let mut registry = flows::Registry::new();
    flows::decision::register(&mut registry).unwrap();
    let plan = flows::Plan::from_json(&graph, &registry).unwrap();
    let output =
        pollster::block_on(flows::Runner::new(plan).run(flows::Message::new(json!([fact()]))))
            .unwrap();
    let plan = flows::Plan::from_value(serde_json::from_str(&graph).unwrap(), &registry).unwrap();
    let structured =
        pollster::block_on(flows::Runner::new(plan).run(flows::Message::new(json!([fact()]))))
            .unwrap();
    assert_eq!(output, structured);
    assert_eq!(
        output.completions()[0].message().payload()["events"][0]["name"],
        "audit"
    );
    assert_eq!(
        output.completions()[0].message().payload()["events"][0]["ruleId"],
        "check"
    );
    assert!(
        flows::Plan::from_json(graph.replace(r#""z":1"#, r#""z":1,"\u007a":0"#), &registry)
            .is_err()
    );
}

#[test]
fn structured_flow_uses_the_same_first_failure() {
    let mut registry = flows::Registry::new();
    flows::decision::register(&mut registry).unwrap();
    let invalid = SOURCE.replace(
        r#""text":"value={{obj}}""#,
        r#""z":"{{bad()}}","a":"{{unknown()}}""#,
    );
    let graph = format!(
        r#"{{"id":"check","entry":"d","nodes":[{{"id":"d","kind":"decision","config":{{"rules":{invalid}}}}}]}}"#
    );
    let from_text = flows::Plan::from_json(&graph, &registry).unwrap_err();
    let from_value =
        flows::Plan::from_value(serde_json::from_str(&graph).unwrap(), &registry).unwrap_err();
    assert_eq!(from_text, from_value);
    assert_eq!(from_text.node(), Some("d"));
    let cause = std::error::Error::source(&from_text)
        .and_then(|source| source.downcast_ref::<rules::Error>())
        .expect("underlying rule error");
    assert_eq!(cause.path(), Some("rules[0].then[0].payload.a"));
    assert!(from_text.message().contains("unknown function `unknown`"));
}
