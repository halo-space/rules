use rules::{Command, Decision, Matched, Stats};
use serde_json::json;

// Insert the suspect object as text so repeated names reach the typed reader.
fn document(section: &str, bindings: &str) -> String {
    let mut value = json!({
        "id":"result", "facts":[], "events":[], "updates":[], "stats":Stats::default(),
        "matched":[], "commands":[]
    });
    let mut record = match section {
        "matched" => json!({"ruleId":"r"}),
        "commands" => json!({"name":"save","args":{},"ruleId":"r"}),
        _ => unreachable!("only matched and commands carry binding maps"),
    };
    record["bindings"] = json!({"o":{"type":"order","id":"first"}});
    let mut second = record.clone();
    second["bindings"] = json!("__bindings__");
    value[section] = json!([record, second]);
    value.to_string().replace(r#""__bindings__""#, bindings)
}

fn failure(text: &str) -> serde_path_to_error::Error<serde_json::Error> {
    let mut input = serde_json::Deserializer::from_str(text);
    serde_path_to_error::deserialize::<_, Decision>(&mut input)
        .expect_err("invalid decision bindings")
}

#[test]
fn duplicate_names_point_to_the_second_key_before_its_value() {
    for section in ["matched", "commands"] {
        for (key, value) in [
            ("o", r#"{"type":"order","id":"first"}"#),
            (r"\u006f", r#"{"type":"order","id":"other"}"#),
            (r"\u006f", "false"),
        ] {
            let bindings =
                format!("{{\"o\":{{\"type\":\"order\",\"id\":\"first\"}},\n\"{key}\":{value}}}");
            let error = failure(&document(section, &bindings));
            assert_eq!(error.path().to_string(), format!("{section}[1].bindings.o"));
            let source = error.inner();
            assert!(
                source.to_string().contains("duplicate JSON object key `o`"),
                "{source}"
            );
            assert_eq!((source.line(), source.column()), (2, key.len() + 2));
        }
    }
}

#[test]
fn first_invalid_reference_keeps_its_field_path() {
    for section in ["matched", "commands"] {
        for field in ["id", "type"] {
            let bindings = format!(r#"{{"o":{{"{field}":false}},"\u006f":null}}"#);
            let error = failure(&document(section, &bindings));
            assert_eq!(
                error.path().to_string(),
                format!("{section}[1].bindings.o.{field}")
            );
            assert!(
                error.inner().to_string().contains("expected a string"),
                "{error}"
            );
            assert!(error.inner().column() > 0);
        }
    }
}

#[test]
fn independent_records_keep_sorted_names_and_wire_field_order() {
    let input = r#"{"z":{"id":"a","type":"order"},"\u006f":{"type":"order","id":"a"}}"#;
    let sorted = r#"{"o":{"type":"order","id":"a"},"z":{"type":"order","id":"a"}}"#;
    let matched = format!(r#"{{"ruleId":"r","bindings":{sorted}}}"#);
    let command = format!(r#"{{"name":"save","args":{{}},"ruleId":"r","bindings":{sorted}}}"#);
    for section in ["matched", "commands"] {
        let text = document(section, input);
        let result: Decision = serde_json::from_str(&text).expect("distinct binding names");
        let value = serde_json::from_str::<serde_json::Value>(&text).unwrap();
        assert_eq!(serde_json::from_value::<Decision>(value).unwrap(), result);
        if section == "matched" {
            let item: &Matched = &result.matched[1];
            assert_eq!(serde_json::to_string(item).unwrap(), matched);
        } else {
            let item: &Command = &result.commands[1];
            assert_eq!(serde_json::to_string(item).unwrap(), command);
        }
        let bytes = rules::json::encode(&result, usize::MAX).unwrap();
        assert_eq!(serde_json::from_slice::<Decision>(&bytes).unwrap(), result);
    }
}
