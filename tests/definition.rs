use rules::{
    Cache, Compiler, Engine,
    error::{Code, Info, Phase},
};
use serde_json::{Value, json};

fn definition() -> Value {
    json!({
        "id":"orders","schemaVersion":"1.0",
        "payloads":[{"name":"min","value":1}],
        "rules":[
            {"id":"off","enabled":false,"rank":0,"when":[{"type":"order","as":"o"}],"then":[]},
            {"id":"ship","vars":[{"name":"cost","expression":"1"}],
             "when":[{"type":"order","as":"o"},{"type":"user","as":"u","where":"true","mode":"one"}],
             "then":[{"type":"assign","target":"o.qty","value":"1"},
                     {"type":"invoke","name":"send","args":{}}]}
        ]
    })
}

fn check(value: &Value, path: &str, code: Code) {
    let compiler = Compiler::new();
    let cache = Cache::new(1).unwrap();
    let text = value.to_string();
    let error = Engine::build(&text).unwrap_err();
    assert_eq!(error, Engine::build(value.clone()).unwrap_err());
    assert_eq!(error, compiler.validate(&text).unwrap_err());
    assert_eq!(error, compiler.validate(value.clone()).unwrap_err());
    assert_eq!(error, compiler.compile_cached(&text, &cache).unwrap_err());
    assert_eq!(
        error,
        compiler.compile_cached(value.clone(), &cache).unwrap_err()
    );
    assert_eq!(error.code(), code);
    assert_eq!(error.path(), Some(path), "{error}");
    let location = error.location().unwrap();
    assert_eq!((location.phase(), location.path()), (Phase::Compile, path));
    let wire = serde_json::to_value(error.info()).unwrap();
    assert_eq!(wire["path"], path);
    assert_eq!(wire["location"]["path"], path);
    let info: Info = serde_json::from_value(wire).unwrap();
    assert_eq!(info, error.info());
    assert_eq!(info.path(), Some(path));
}

#[test]
fn schema_errors_keep_the_original_field_and_indexes() {
    for (pointer, bad, path) in [
        ("/rules/0/rank", json!({}), "rules[0].rank"),
        (
            "/rules/1/vars/0/expression",
            json!(2),
            "rules[1].vars[0].expression",
        ),
        ("/rules/1/when/1/as", Value::Null, "rules[1].when[1].as"),
        ("/rules/1/when/1/where", json!([]), "rules[1].when[1].where"),
        (
            "/rules/1/when/1/mode",
            json!("bad"),
            "rules[1].when[1].mode",
        ),
        (
            "/rules/1/then/0/target",
            json!(42),
            "rules[1].then[0].target",
        ),
        ("/rules/1/then/1/args", json!([]), "rules[1].then[1].args"),
        ("/rules/1/then/1/name", Value::Null, "rules[1].then[1].name"),
        (
            "/rules/1/then/1",
            json!({"type":"event","event":false}),
            "rules[1].then[1].event",
        ),
        ("/payloads/0/name", json!(false), "payloads[0].name"),
        ("/rules/1", json!(false), "rules[1]"),
    ] {
        let mut value = definition();
        *value.pointer_mut(pointer).unwrap() = bad;
        check(&value, path, Code::InvalidSchema);
    }
}

#[test]
fn absent_and_unknown_fields_are_unambiguous() {
    for (parent, field, path) in [
        ("", "schemaVersion", "schemaVersion"),
        ("/rules/1", "when", "rules[1].when"),
        ("/rules/1/vars/0", "name", "rules[1].vars[0].name"),
        ("/rules/1/when/1", "type", "rules[1].when[1].type"),
        ("/rules/1/then/1", "name", "rules[1].then[1].name"),
    ] {
        let mut value = definition();
        value
            .pointer_mut(parent)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(field)
            .unwrap();
        check(&value, path, Code::InvalidSchema);
    }
    let mut value = definition();
    value["rules"][1]["then"][1]["type"] = json!("other");
    check(&value, "rules[1].then[1].type", Code::UnknownActionType);
    let mut value = definition();
    value["rules"][1]["then"][1]["bad.key"] = json!(1);
    check(
        &value,
        r#"rules[1].then[1]["bad.key"]"#,
        Code::InvalidSchema,
    );
    let mut value = definition();
    value["rules"][1]["a\"[0]"] = json!(0);
    check(&value, r#"rules[1]["a\"[0]"]"#, Code::InvalidSchema);
    check(&Value::Null, "$", Code::InvalidSchema);
}

#[test]
fn valid_deep_metadata_does_not_mask_a_later_error() {
    let mut value = definition();
    value["metadata"] = json!({"extra":(0..125).fold(Value::Null, |child, _| json!({"k":child}))});
    Engine::build(value.clone()).unwrap();
    value["rules"][1]["rank"] = json!({});
    check(&value, "rules[1].rank", Code::InvalidSchema);
}

#[test]
fn count_limits_preserve_the_name_and_first_excess_item() {
    let mut limits = rules::Limits::default();
    limits.compile.max_patterns = 1;
    let mut actions = rules::Limits::default();
    actions.compile.max_actions = 1;
    for (limits, name, path) in [
        (limits, "patterns", "rules[1].when[0]"),
        (actions, "actions", "rules[1].then[1]"),
    ] {
        let compiler = Compiler::with_limits(limits);
        let value = definition();
        let error = compiler.validate(value.to_string()).unwrap_err();
        assert_eq!(error, compiler.validate(value).unwrap_err());
        assert_eq!(error.path(), Some(path));
        assert_eq!(error.info().path(), Some(path));
        assert_eq!(error.rule_id(), Some("ship"));
        let location = error.location().unwrap();
        assert_eq!((location.phase(), location.path()), (Phase::Limit, name));
    }
}

#[test]
fn action_tag_selection_preserves_the_first_invalid_field() {
    let mut value = definition();
    value["rules"][1]["then"][0] = json!({
        "value":false, "type":"assign", "target":"o.qty", "unexpected":true
    });
    check(&value, "rules[1].then[0].unexpected", Code::InvalidSchema);
}
