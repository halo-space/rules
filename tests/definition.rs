use rules::{
    Cache, Compiler, Engine, Error, Fact,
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

fn check(value: &Value, path: &str, code: Code) -> Error {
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
    assert!(cache.is_empty());
    error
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

#[test]
fn positional_records_stop_at_the_record_path() {
    let root = json!([
        "1.0",
        "orders",
        "v1",
        "orders",
        "demo",
        "stateless",
        "all",
        [],
        [],
        []
    ]);
    let error = check(&root, "$", Code::InvalidSchema);
    assert_eq!(error.rule_id(), None);

    for (pointer, record, path, rule) in [
        (
            "/payloads/0",
            json!(["min", "number", 1]),
            "payloads[0]",
            None,
        ),
        (
            "/rules/1",
            json!(["ship","name","description",true,0,null,null,false,[],
            [{"type":"order","as":"o"}],[]]),
            "rules[1]",
            None,
        ),
        (
            "/rules/1/vars/0",
            json!(["cost", "1"]),
            "rules[1].vars[0]",
            Some("ship"),
        ),
        (
            "/rules/1/when/1",
            json!(["user", "u", "true", "one"]),
            "rules[1].when[1]",
            Some("ship"),
        ),
        (
            "/rules/0/when/0",
            json!(["order", "o"]),
            "rules[0].when[0]",
            Some("off"),
        ),
        (
            "/rules/1/then/1",
            json!(["invoke", "send", {}]),
            "rules[1].then[1]",
            Some("ship"),
        ),
    ] {
        for bad in [record, json!([]), json!(false), Value::Null] {
            let mut value = definition();
            *value.pointer_mut(pointer).unwrap() = bad;
            let error = check(&value, path, Code::InvalidSchema);
            assert_eq!(error.rule_id(), rule);
            assert_eq!(error.info().rule_id(), rule);
        }
    }
}

#[test]
fn records_are_checked_before_static_functions() {
    let mut compiler = Compiler::new();
    compiler
        .register("touch", 0, |_| {
            panic!("invalid records must not run callbacks")
        })
        .unwrap();
    for (field, path) in [("when", "rules[1].when[1]"), ("then", "rules[1].then[1]")] {
        let mut value = definition();
        value["payloads"] = json!([{"name":"min","expression":"touch()"}]);
        value["rules"][1][field][1] = json!([]);
        let error = compiler.validate(value).unwrap_err();
        assert_eq!(error.code(), Code::InvalidSchema);
        assert_eq!(error.path(), Some(path));
    }
}

#[test]
fn business_arrays_keep_their_values_and_order() {
    let items = json!([["order", "o"], ["cost", "1"]]);
    let source = json!({
        "id":"shop","schemaVersion":"1.0","metadata":{"rules":[["keep"]]},
        "payloads":[{"name":"items","value":items}],
        "rules":[{"id":"r","when":[{"type":"order","as":"o"}],
            "metadata":{"vars":[["x","y"]]},
            "then":[{"type":"event","event":"ok","payload":{"when":"{{items}}"}},
                    {"type":"invoke","name":"save","args":{"then":items}}]}]
    });
    let output = Engine::build(source)
        .unwrap()
        .execute(Fact::new("order", "a", json!({})))
        .unwrap();
    assert_eq!(output.events[0].payload["when"], items);
    assert_eq!(output.commands[0].args["then"], items);
}
