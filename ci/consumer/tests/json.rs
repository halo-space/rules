use rules::{Cache, Compiler, Engine, Fact};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

#[cfg(feature = "precision")]
#[path = "precision"]
mod precision {
    mod arithmetic;
    mod compare;
    mod flow;
    mod join;

    pub(super) fn number(text: &str) -> serde_json::Value {
        rules::json::decode(text, usize::MAX).expect("numeric input")
    }
}

#[path = "json/actions.rs"]
mod actions;
#[path = "json/arrays.rs"]
mod arrays;
#[path = "json/bindings.rs"]
mod bindings;
#[path = "json/cache.rs"]
mod cache;
#[path = "json/completion.rs"]
mod completion;
#[path = "json/duplicates.rs"]
mod duplicates;
#[path = "json/equality.rs"]
mod equality;
#[path = "precision/keys.rs"]
mod keys;
#[path = "json/output.rs"]
mod output;
#[path = "json/records.rs"]
mod records;
#[path = "json/runtime.rs"]
mod runtime;
#[path = "json/text.rs"]
mod text;
#[path = "json/vars.rs"]
mod vars;
#[path = "json/wire.rs"]
mod wire;

const SOURCE: &str = r#"{"id":"prices","schemaVersion":"1.0","payloads":[
    {"name":"obj","value":{"z":1,"a":2}},{"name":"min","type":"number","value":1.25}],
    "rules":[{"id":"check","when":[{"type":"order","as":"o","where":"o.price >= min"}],
    "then":[{"type":"event","event":"audit","payload":{"text":"value={{obj}}"}}]}]}"#;

fn reject<T: DeserializeOwned>(input: &Value) {
    let text = input.to_string();
    assert!(serde_json::from_str::<T>(&text).is_err(), "{text}");
    assert!(serde_json::from_slice::<T>(text.as_bytes()).is_err());
    assert!(serde_json::from_reader::<_, T>(text.as_bytes()).is_err());
    assert!(T::deserialize(input).is_err());
    assert!(serde_json::from_value::<T>(input.clone()).is_err());
}

fn fact() -> Fact {
    Fact::new("order", "1", json!({"price":1.25}))
}

#[test]
fn numbers_and_duplicates() {
    for raw in ["1.25", "-1.25", "2e-3", "18446744073709551615"] {
        assert!(rules::json::decode(raw, usize::MAX).unwrap().is_number());
        let value = rules::json::decode(format!(r#"{{"a":[{raw}]}}"#), usize::MAX).unwrap();
        assert!(value["a"][0].is_number());
    }
    assert!(rules::json::decode(r#"{"n":1.25,"items":[{"a":0,"\u0061":2}]}"#, usize::MAX).is_err());
}

#[test]
fn cached_and_direct_outcomes_agree() {
    let cache = Cache::new(4).unwrap();
    let compiler = Compiler::new();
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
        let cold = compiler
            .compile_cached(&input, &cache)
            .unwrap()
            .execute(fact());
        let warm = compiler
            .compile_cached(&other, &cache)
            .unwrap()
            .execute(fact());
        let direct = Engine::build(&other).unwrap().execute(fact());
        let structured = Engine::build(serde_json::from_str::<serde_json::Value>(&input).unwrap())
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
    let runner = flows::Runner::build(&graph, &registry).unwrap();
    let output = pollster::block_on(runner.run(flows::Message::new(json!([fact()])))).unwrap();
    let runner = flows::Runner::build(
        serde_json::from_str::<serde_json::Value>(&graph).unwrap(),
        &registry,
    )
    .unwrap();
    let structured = pollster::block_on(runner.run(flows::Message::new(json!([fact()])))).unwrap();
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
        flows::Runner::build(graph.replace(r#""z":1"#, r#""z":1,"\u007a":0"#), &registry).is_err()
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
    let from_text = flows::Runner::build(&graph, &registry).unwrap_err();
    let from_value = flows::Runner::build(
        serde_json::from_str::<serde_json::Value>(&graph).unwrap(),
        &registry,
    )
    .unwrap_err();
    assert_eq!(from_text, from_value);
    assert_eq!(from_text.node(), Some("d"));
    let cause = std::error::Error::source(&from_text)
        .and_then(|source| source.downcast_ref::<rules::Error>())
        .expect("underlying rule error");
    assert_eq!(cause.path(), Some("rules[0].then[0].payload.a"));
    assert!(from_text.message().contains("unknown function `unknown`"));
}

#[test]
fn expression_range_is_independent_of_json_precision() {
    let finite = format!("1{}.0", "0".repeat(308));
    let valid = SOURCE.replace("o.price >= min", &format!("o.price < {finite}"));
    assert_eq!(
        Engine::build(valid)
            .unwrap()
            .execute(fact())
            .unwrap()
            .matched
            .len(),
        1
    );
    let digits = "9".repeat(1024);
    for literal in [digits.clone(), format!("-{digits}"), format!("{digits}.0")] {
        let text = SOURCE.replace("o.price >= min", &format!("o.price < {literal}"));
        let error = Compiler::new()
            .validate(text)
            .expect_err("literal out of range");
        assert_eq!(error.code(), rules::error::Code::ExpressionParse);
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
    }
}

#[test]
fn raw_numbers_respect_precision_and_byte_limits() {
    for token in ["9".repeat(1024), "1e99999".to_owned()] {
        let raw = format!(r#"{{"n":[{token}]}}"#);
        let value = rules::json::decode(&raw, usize::MAX);
        if cfg!(feature = "precision") {
            let number = &value.unwrap()["n"][0];
            assert!(number.is_number());
            assert!(number.as_f64().is_none());
        } else {
            assert_eq!(value.unwrap_err().code(), rules::error::Code::InvalidJson);
        }
        let error = rules::json::decode(raw, 4).unwrap_err();
        assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
        assert_eq!(error.location().unwrap().path(), "JSON bytes");
    }
}

#[test]
fn named_records_preserve_the_first_bad_declaration() {
    let definition = json!({"schemaVersion":"1.0","id":"orders","rules":[
        {"id":"first","then":[["event","ok"]],"when":[{"type":"order","as":"o"},["user","u"]]},
        ["ignored"]
    ]});
    let error = Engine::build(definition.clone()).unwrap_err();
    assert_eq!(error, Engine::build(definition.to_string()).unwrap_err());
    assert_eq!(error.code(), rules::error::Code::InvalidSchema);
    assert_eq!(error.rule_id(), Some("first"));
    assert_eq!(error.path(), Some("rules[0].when[1]"));

    let mut registry = flows::Registry::new();
    flows::decision::register(&mut registry).unwrap();
    let mut graph = json!({"id":"shop","entry":"check","nodes":[
        {"id":"check","kind":"decision","config":{"rules":definition}},["tail","stop"]
    ],"edges":[["check","tail","matched"]]});
    let outer = flows::Runner::build(graph.to_string(), &registry).unwrap_err();
    assert_eq!(
        outer,
        flows::Runner::build(graph.clone(), &registry).unwrap_err()
    );
    assert_eq!(outer.code(), flows::error::Code::InvalidJson);
    assert_eq!(outer.path(), Some("nodes[1]"));
    assert!(outer.info().source().is_none());

    graph["nodes"].as_array_mut().unwrap().pop();
    graph["edges"] = json!([]);
    let inner = flows::Runner::build(graph, &registry).unwrap_err();
    assert_eq!(inner.path(), Some("nodes[0].config.rules.rules[0].when[1]"));
    assert_eq!(inner.info().source(), Some(&error.info()));
}
