use rules::{
    Compiler,
    error::{Code, Phase},
    json::decode,
};
use serde_json::Value;

use super::rejected;

// The same seed builds the same container path around either leaf.
fn wrap(mut seed: u32, depth: usize, leaf: &str) -> String {
    let mut text = String::new();
    let mut end = String::new();
    for _ in 0..depth {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        if seed & (1 << 31) == 0 {
            text.push_str("[false,");
            end.push(']');
        } else {
            text.push_str(r#"{"z":null,"a":"#);
            end.push('}');
        }
    }
    text.push_str(leaf);
    text.extend(end.chars().rev());
    text
}

#[test]
fn corrupt_leaves_keep_the_first_error() {
    let compiler = Compiler::new();
    let fragments = [
        "",
        "null true",
        "[1,]",
        "{\"x\":}",
        "01",
        "+1",
        "1e+",
        "NaN",
        r#""\uD800""#,
        r#""\uDC00""#,
        r#""\u00X1""#,
        r#""\q""#,
        "\"\0\"",
    ];
    let repeats = [
        r#"{"name":1,"n\u0061me":2}"#,
        r#"{"\u0061":0,"a":[]}"#,
        r#"{"\ud83d\ude00":0,"😀":1}"#,
        r#"{"\/":0,"/":1}"#,
    ];
    for seed in 0..32 {
        let depth = seed as usize % 13;
        let source = |leaf| {
            let body = wrap(seed, depth, leaf);
            format!(r#"{{"id":"case","schemaVersion":"1.0","rules":[],"metadata":{{"v":{body}}}}}"#)
        };
        let control = source(r#"[{"a":1},{"\u0061":2}]"#);
        compiler.validate(&control).unwrap();
        for (leaf, code) in [
            (
                fragments[seed as usize % fragments.len()],
                Code::InvalidJson,
            ),
            (repeats[seed as usize % repeats.len()], Code::InvalidSchema),
        ] {
            let text = source(leaf);
            let error = decode(&text, usize::MAX).unwrap_err();
            assert_eq!(error.code(), Code::InvalidJson, "seed {seed}");
            assert_eq!(error.path(), Some("$"));
            let error = rejected(&compiler, &text);
            assert_eq!(error.code(), code, "seed {seed}");
            assert_eq!(error.path(), Some("$"));
            assert_eq!(error.location().unwrap().phase(), Phase::Compile);
        }
        compiler.compile(control).unwrap();
    }
}

#[test]
fn mixed_containers_count_only_ancestors() {
    for seed in [3, 41, 912] {
        for depth in [126, 127, 128, 129] {
            let prefix = wrap(seed, depth - 2, "null");
            let owned = decode(&prefix, usize::MAX).unwrap();
            let from_text = decode(format!("[[{prefix}]]"), usize::MAX);
            let from_value = decode(Value::Array(vec![Value::Array(vec![owned])]), usize::MAX);
            if depth <= 127 {
                assert_eq!(from_text.unwrap(), from_value.unwrap());
            } else {
                for result in [from_text, from_value] {
                    let error = result.unwrap_err();
                    assert_eq!(error.code(), Code::InvalidJson);
                    assert_eq!(error.path(), Some("$"));
                }
            }
        }
    }
}

#[test]
fn extreme_depth_is_rejected_before_normalization() {
    let mut value = Value::Null;
    for _ in 0..10_000 {
        value = Value::Object(serde_json::Map::from_iter([(
            "x".to_owned(),
            Value::Array(vec![value]),
        )]));
    }
    let text = wrap(17, 20_000, "0");
    for error in [
        decode(text, usize::MAX).unwrap_err(),
        decode(value, usize::MAX).unwrap_err(),
    ] {
        assert_eq!(error.code(), Code::InvalidJson);
        assert_eq!(error.path(), Some("$"));
    }
}

#[test]
fn raw_bytes_are_checked_before_syntax() {
    let text = r#"{"a":"💡","\u0061":0}"#;
    let error = decode(text, text.len() - 1).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), "JSON bytes");
    assert_eq!(
        decode(text, text.len()).unwrap_err().code(),
        Code::InvalidJson
    );
}

#[test]
fn literal_number_keys_count_as_containers() {
    let leaf = r#"{"$serde_json::private::Number":"21"}"#;
    let value = decode(leaf, leaf.len()).unwrap();
    assert_eq!(value["$serde_json::private::Number"], "21");
    let at_limit = (0..126).fold(value, |v, _| Value::Array(vec![v]));
    let text = at_limit.to_string();
    assert_eq!(decode(&text, usize::MAX).unwrap(), at_limit);
    let error = decode(format!("[{text}]"), usize::MAX).unwrap_err();
    assert_eq!(error.code(), Code::InvalidJson);
}

#[test]
fn reserved_looking_fields_keep_their_schema_paths() {
    let text =
        r#"{"$serde_json::private::Number":"21","schemaVersion":"1.0","id":"shop","rules":[]}"#;
    let error = rejected(&Compiler::new(), text);
    assert_eq!(error.code(), Code::InvalidSchema);
    assert_eq!(error.path(), Some(r#"["$serde_json::private::Number"]"#));
}
