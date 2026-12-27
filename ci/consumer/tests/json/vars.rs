use flows::Vars;
use serde::Deserialize;
use serde_json::{Value, json};

use super::reject;

#[test]
fn only_one_variables_field_is_allowed() {
    for invalid in [
        json!([{"tenant":"a"}]),
        json!([{}]),
        json!({}),
        json!({"tenant":"a","variables":{}}),
        json!({"variables":{"a":1},"extra":null}),
        json!({"variables":null}),
        json!({"variables":[{}]}),
        json!({"variables":42}),
    ] {
        reject::<Vars>(&invalid);
    }
    for text in [
        r#"{"variables":{},"varia\u0062les":{}}"#,
        r#"{"variables":{"tenant":1,"ten\u0061nt":2}}"#,
        r#"{"variables":{"rows":[{"key":1,"k\u0065y":2}]}}"#,
    ] {
        let error = serde_json::from_reader::<_, Vars>(text.as_bytes()).unwrap_err();
        assert!(error.to_string().contains("duplicate"), "{error}");
    }
}

#[test]
fn variable_names_stay_open_and_numbers_keep_their_precision() {
    let number = if cfg!(feature = "precision") {
        "18446744073709551617001"
    } else {
        "18446744073709551615"
    };
    let wire = format!(
        r#"{{"variables":{{"$serde_json::private::Number":"21","tenant":[{number},{{"$serde_json::private::Number":"22"}}],"variables":null}}}}"#
    );
    let text = format!(
        r#"{{"varia\u0062les":{{"variables":null,"tenant":[{number},{{"\u0024serde_json::private::Number":"22"}}],"\u0024serde_json::private::Number":"21"}}}}"#
    );
    let vars: Vars = serde_json::from_slice(text.as_bytes()).unwrap();
    assert_eq!(vars.get("variables"), Some(&Value::Null));
    assert_eq!(vars.get("tenant").unwrap()[0].to_string(), number);
    assert_eq!(
        rules::json::encode(&vars, wire.len()).unwrap(),
        wire.as_bytes()
    );
    let value = serde_json::to_value(&vars).unwrap();
    assert_eq!(Vars::deserialize(&value).unwrap(), vars);
    assert_eq!(serde_json::from_value::<Vars>(value).unwrap(), vars);
    assert_eq!(
        serde_json::from_reader::<_, Vars>(text.as_bytes()).unwrap(),
        vars
    );
}
