use flows::{Output, Stats};
use serde::Deserialize;
use serde_json::{Value, json};

use super::reject;

#[test]
fn strict_fields_apply_to_outputs_and_standalone_counters() {
    let stats = json!({"steps":1,"emits":0,"completions":1});
    for invalid in [
        json!(["f", stats, []]),
        json!({"id":"f","stats":stats,"completions":[],"trace":null}),
        json!({"id":"f","stats":stats,"completions":1}),
        json!({"id":"f","stats":stats}),
        json!({"id":"f","completions":[]}),
        json!({"stats":stats,"completions":[]}),
    ] {
        reject::<Output>(&invalid);
    }
    for invalid in [
        json!([1, 0, 1]),
        json!({"steps":1,"emits":0,"completions":1,"extra":null}),
        json!({"steps":1,"emits":0,"completions":[]}),
        json!({"steps":1,"emits":0}),
        json!({"steps":1,"completions":1}),
        json!({"emits":0,"completions":1}),
        Value::Null,
    ] {
        reject::<Stats>(&invalid);
        reject::<Output>(&json!({"id":"f","stats":invalid,"completions":[]}));
    }
}

#[test]
fn reordered_records_preserve_business_values_and_output_bytes() {
    let number = if cfg!(feature = "precision") {
        "18446744073709551617001"
    } else {
        "18446744073709551615"
    };
    let stats = r#"{"steps":2,"emits":1,"completions":2}"#;
    let reordered = r#"{"completions":2,"emits":1,"st\u0065ps":2}"#;
    let records = concat!(
        r#"[{"type":"complete","node":"a","message":{"payload":[null,{"stats":[1,2,3]}],"metadata":{"extra":NUMBER}}},"#,
        r#"{"type":"unhandled","node":"b","route":"next","message":{"#,
        r#""payload":{"$serde_json::private::Number":"21","completions":[NUMBER]},"metadata":{"steps":{"id":true}}}}]"#,
    )
    .replace("NUMBER", number);
    let input = format!(r#"{{"completions":{records},"st\u0061ts":{reordered},"id":"f"}}"#)
        .replace('$', r"\u0024");
    let wire = format!(r#"{{"id":"f","stats":{stats},"completions":{records}}}"#);
    let output: Output = serde_json::from_str(&input).unwrap();
    let counters: Stats = serde_json::from_str(reordered).unwrap();
    assert_eq!(output.stats(), &counters);
    assert_eq!(serde_json::to_string(&counters).unwrap(), stats);
    assert_eq!(output.completions().len(), 2);
    let first = output.completions()[0].message();
    assert_eq!(first.payload()[1]["stats"], json!([1, 2, 3]));
    assert_eq!(first.metadata()["extra"].to_string(), number);
    let second = output.completions()[1].message();
    assert_eq!(second.payload()["$serde_json::private::Number"], "21");
    assert_eq!(second.payload()["completions"][0].to_string(), number);
    assert_eq!(second.metadata()["steps"]["id"], true);
    assert_eq!(
        rules::json::encode(&output, wire.len()).unwrap(),
        wire.as_bytes()
    );
    assert!(rules::json::encode(&output, wire.len() - 1).is_err());

    let value = rules::json::decode(&input, input.len()).unwrap();
    assert_eq!(Output::deserialize(&value).unwrap(), output);
    assert_eq!(serde_json::from_value::<Output>(value).unwrap(), output);
    assert_eq!(
        serde_json::from_slice::<Output>(input.as_bytes()).unwrap(),
        output
    );
    assert_eq!(
        serde_json::from_reader::<_, Output>(input.as_bytes()).unwrap(),
        output
    );
}
