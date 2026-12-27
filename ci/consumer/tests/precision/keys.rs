use flows::{Message, Registry, Runner, decision};
use rules::{Cache, Compiler, Engine, Fact, json::decode};
use serde_json::{Value, json};

const KEY: &str = "$serde_json::private::Number";

fn object(value: Value) -> Value {
    Value::Object([(KEY.to_owned(), value)].into_iter().collect())
}

#[test]
fn literal_keys_are_data_in_any_position() {
    let literal = object(json!("21"));
    for text in [
        r#"{"$serde_json::private::Number":"21"}"#,
        r#"{"\u0024serde_json::private::Numbe\u0072":"21"}"#,
    ] {
        assert_eq!(decode(text, text.len()).unwrap(), literal);
        assert_eq!(decode(literal.clone(), text.len()).unwrap(), literal);
    }
    for value in [
        json!("not a number"),
        json!(21),
        Value::Null,
        json!([literal]),
    ] {
        let obj = object(value);
        let data = json!([obj, {"nested":obj}, {(KEY):obj, "z":true, "a":12.5}]);
        let text = data.to_string();
        assert_eq!(
            decode(&text, text.len()).unwrap(),
            decode(data.clone(), text.len()).unwrap()
        );
        assert_eq!(decode(&text, text.len()).unwrap()[0], obj);
    }
    for text in [
        r#"{"z":1,"$serde_json::private::Number":"21"}"#,
        r#"{"$serde_json::private::Number":"21","z":1}"#,
    ] {
        let data = decode(text, usize::MAX).unwrap();
        assert_eq!(data[KEY], "21");
        assert_eq!(data["z"], 1);
        assert_eq!(
            data.to_string(),
            r#"{"$serde_json::private::Number":"21","z":1}"#
        );
    }
}

#[test]
fn decoded_duplicates_and_limits_apply_to_real_members() {
    let duplicate =
        r#"{"$serde_json::private::Number":"1","\u0024serde_json::private::Number":"2"}"#;
    let error = decode(duplicate, duplicate.len()).unwrap_err();
    assert!(error.message().contains("duplicate JSON object key"));
    assert_eq!(error.path(), Some(r#"["$serde_json::private::Number"]"#));
    let obj = object(json!("21"));
    let text = obj.to_string();
    let max = text.len() - 1;
    for error in [
        decode(obj, max).unwrap_err(),
        decode(&text, max).unwrap_err(),
        decode(duplicate, max).unwrap_err(),
    ] {
        assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
        assert_eq!(error.location().unwrap().path(), "JSON bytes");
    }
}

#[cfg(feature = "precision")]
#[test]
fn literal_keys_coexist_with_exact_numbers() {
    for token in [
        "18446744073709551617",
        "-18446744073709551617",
        "0.12345678901234567890123456789",
        &"9".repeat(1024),
    ] {
        let obj = object(json!(token));
        let text = format!("[{obj},{token}]");
        let data = decode(&text, usize::MAX).unwrap();
        assert_eq!(data[0], obj);
        assert!(data[1].is_number());
        assert_eq!(data[1].to_string(), token);
        verify(&Engine::build(definition(&data)).unwrap(), &data);
        verify(
            &Engine::build(definition(&data).to_string()).unwrap(),
            &data,
        );
        assert_eq!(decode(data, usize::MAX).unwrap().to_string(), text);
    }
}

fn definition(value: &Value) -> Value {
    json!({"schemaVersion":"1.0","id":"shop","metadata":{"source":value},
        "payloads":[{"name":"item","value":value}],
        "rules":[{"id":"check","when":[{"type":"order","as":"o"}],
            "metadata":{"nested":[value]},
            "then":[{"type":"event","event":"ok","payload":{"v":"{{item}}","raw":[value]}},
                    {"type":"invoke","name":"save","args":{"raw":value}}]}]})
}

fn verify(engine: &Engine, value: &Value) {
    let output = engine.execute(Fact::new("order", "1", json!({}))).unwrap();
    assert_eq!(&output.events[0].payload["v"], value);
    assert_eq!(&output.events[0].payload["raw"][0], value);
    assert_eq!(&output.commands[0].args["raw"], value);
}

#[test]
fn compiler_and_cache_keep_objects_distinct_from_numbers() {
    let compiler = Compiler::new();
    let cache = Cache::new(4).unwrap();
    for (count, data) in [
        (1, object(json!("21"))),
        (2, json!(21)),
        (2, object(json!("21"))),
        (3, json!({(KEY):"21","z":true})),
    ] {
        let source = definition(&data);
        let text = source.to_string();
        compiler.validate(&text).unwrap();
        if count == 3 {
            let reordered = text.replace(
                r#""$serde_json::private::Number":"21","z":true"#,
                r#""z":true,"$serde_json::private::Number":"21""#,
            );
            assert_ne!(text, reordered);
            verify(&compiler.compile_cached(reordered, &cache).unwrap(), &data);
        }
        verify(&Engine::build(source.clone()).unwrap(), &data);
        verify(&compiler.compile_cached(&text, &cache).unwrap(), &data);
        verify(&compiler.compile_cached(source, &cache).unwrap(), &data);
        verify(
            &compiler
                .compile_cached(text.replace('$', r"\u0024"), &cache)
                .unwrap(),
            &data,
        );
        assert_eq!(cache.len(), count);
    }
}

#[test]
fn embedded_rules_keep_data_in_decision_output() {
    let obj = object(json!("21"));
    let graph = json!({"id":"shop","entry":"d","nodes":[
        {"id":"d","kind":"decision","config":{"rules":definition(&obj)}}
    ]});
    let mut registry = Registry::new();
    decision::register(&mut registry).unwrap();
    for runner in [
        Runner::build(graph.to_string(), &registry).unwrap(),
        Runner::build(graph, &registry).unwrap(),
    ] {
        let message = Message::new(json!([{"type":"order","id":"1","data":{}}]));
        let result = pollster::block_on(runner.run(message)).unwrap();
        let data = result.completions()[0].message().payload();
        assert_eq!(data["events"][0]["payload"]["v"], obj);
        assert_eq!(data["commands"][0]["args"]["raw"], obj);
    }
}
