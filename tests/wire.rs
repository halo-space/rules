use std::collections::BTreeMap;

use rules::error::{Code, Info, Phase};
use rules::json::encode;
use rules::{Engine, Error, Fact};
use serde_json::{Value, json};

fn arrays(depth: usize, leaf: Value) -> Value {
    (0..depth).fold(leaf, |value, _| Value::Array(vec![value]))
}

fn limit(error: &Error, resource: &str) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    let location = error.location().unwrap();
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), resource);
    let info = encode(&error.info(), 1024).unwrap();
    assert_eq!(serde_json::from_slice::<Info>(&info).unwrap(), error.info());
}

#[test]
fn only_nested_containers_count() {
    let text = "中文{}[]\"\n\\".repeat(128);
    let leaf = json!({(text.clone()):text, "empty":[], "object":{}});
    let record = [arrays(124, leaf), arrays(126, Value::Null)];
    let expected = serde_json::to_vec(&record).unwrap();
    let bytes = encode(&record[..], expected.len()).unwrap();
    assert_eq!(bytes, expected);
    assert_eq!(
        serde_json::from_slice::<[Value; 2]>(&bytes).unwrap(),
        record
    );
    limit(
        &encode(&record, expected.len() - 1).unwrap_err(),
        "JSON bytes",
    );
    for empty in [json!([]), json!({})] {
        let error = encode(&arrays(127, empty), usize::MAX).unwrap_err();
        limit(&error, "JSON depth");
        assert!(error.message().contains("maximum 127, attempted 128"));
    }
}

#[test]
fn first_failure_wins_before_any_bytes_are_returned() {
    let record = arrays(128, Value::Null);
    limit(&encode(&record, 126).unwrap_err(), "JSON bytes");
    limit(&encode(&record, 127).unwrap_err(), "JSON depth");
    limit(&encode(&0, 0).unwrap_err(), "JSON bytes");
    assert_eq!(encode(&0, 1).unwrap(), b"0");
    let invalid = BTreeMap::from([((0, 1), 2)]);
    assert_eq!(encode(&invalid, 128).unwrap_err().code(), Code::InvalidJson);
}

#[test]
fn rejected_facts_remain_usable_and_deep_owners_drop_safely() {
    let engine = Engine::build(json!({"id":"local","schemaVersion":"1.0","rules":[]})).unwrap();
    for depth in [127, 128, 20_000] {
        let mut data = json!({"keep":true});
        data["items"] = arrays(depth - 1, Value::Null);
        let fact = Fact::new("item", "a", data);
        limit(&encode(&fact, usize::MAX).unwrap_err(), "JSON depth");
        assert_eq!(fact.data["keep"], true);
        if depth == 127 {
            engine.check(&fact).unwrap();
            let result = engine.execute(fact).unwrap();
            limit(&encode(&result, usize::MAX).unwrap_err(), "JSON depth");
            assert_eq!(result.facts[0].data["keep"], true);
        } else {
            let error = engine.check(&fact).unwrap_err();
            assert_eq!(error.path(), Some("facts[0].data"));
            assert_eq!(engine.execute(fact).unwrap_err(), error);
        }
    }
}
