use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

fn schema() -> Compiler {
    Compiler::new().with_fields(
        "order",
        [
            ("grid", Type::Number.array().array()),
            ("cube", Type::Number.array().array().array().optional()),
            ("tags", Type::String.array()),
            ("raw", Type::Any),
            ("open", Type::Object(Fields::default().open())),
            ("amount", Type::Number),
        ],
    )
}

fn assign(target: &str, expr: &str) -> Value {
    let mut rule = source("true");
    rule["rules"][0]["then"] = json!([
        {"type":"event","event":"before"},
        {"type":"assign","target":target,"value":expr}
    ]);
    rule
}

const VALUE: &str = "rules[0].then[1].value";

#[test]
fn known_inner_items_and_dimensions_must_fit() {
    let compiler = schema();
    for (target, expr, expected, actual) in [
        ("o.grid", "[['x']]", "number", "string"),
        ("o.grid", "[[1],['x']]", "number", "string"),
        ("o.grid", "[[],[false],['x']]", "number", "boolean"),
        ("o.grid", "[[o.raw],[null]]", "number", "null"),
        ("o.grid", "[o.raw,[false]]", "number", "boolean"),
        ("o.grid", "[o.tags]", "number", "string"),
        ("o.grid", "[[[1]]]", "number", "array"),
        ("o.grid", "[1]", "array", "number"),
        ("o.cube", "[[[]],[[o.tags[0]]]]", "number", "string"),
        ("o.cube[0]", "[['x']]", "number", "string"),
    ] {
        let error = rejected(&compiler, &assign(target, expr), Code::InvalidSchema, VALUE);
        assert_eq!(
            error.message(),
            format!("assignment to `{target}` expects {expected}, found {actual}"),
            "{expr}"
        );
    }
}

#[test]
fn aliases_and_literal_indexes_keep_each_row_type() -> Result<(), Error> {
    let compiler = schema();
    let mut doc = assign("o.grid", "copy");
    doc["rules"][0]["vars"] = json!([
        {"name":"groups","expression":"[[1],['x']]"},
        {"name":"alias","expression":"groups"},
        {"name":"bad","expression":"alias[1]"},
        {"name":"wrapped","expression":"[bad]"},
        {"name":"copy","expression":"wrapped"}
    ]);
    for expr in ["groups", "alias", "wrapped", "copy", "[alias[1]]", "[bad]"] {
        doc["rules"][0]["then"][1]["value"] = json!(expr);
        rejected(&compiler, &doc, Code::InvalidSchema, VALUE);
    }
    for expr in ["[alias[0]]", "[groups[9]]", "[[alias[0][0]]]"] {
        doc["rules"][0]["then"][1]["value"] = json!(expr);
        compiler.validate(doc.clone())?;
    }
    Ok(())
}

#[test]
fn empty_dynamic_and_mixed_rows_keep_runtime_behavior() -> Result<(), Error> {
    let compiler = schema();
    let input = || {
        Fact::new(
            "order",
            "a",
            json!({"grid":[],"amount":2,"raw":"x","open":{"region":"NE"}}),
        )
    };
    for expr in [
        "[]",
        "[[]]",
        "[[],[1,2]]",
        "[[o.amount]]",
        "[[o.raw]]",
        "[o.raw,[1]]",
        "[o.raw, o.open.row]",
        "[[o.open.region]]",
        "[[1,'x']]",
    ] {
        let doc = assign("o.grid", expr);
        let checked = compiler.compile(doc.clone())?.execute(input())?;
        let dynamic = Compiler::new().compile(doc)?.execute(input())?;
        assert_eq!(checked, dynamic, "{expr}");
    }
    let doc = assign("o.grid", "[['x']]");
    let dynamic = Compiler::new().compile(doc.clone())?.execute(input())?;
    let other = Compiler::new()
        .with_fields("buyer", Fields::default())
        .compile(doc)?
        .execute(input())?;
    assert_eq!(dynamic, other);
    assert_eq!(dynamic.facts[0].data["grid"], json!([["x"]]));
    Ok(())
}

#[test]
fn checking_a_variable_does_not_call_the_host() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let mut compiler = schema();
    compiler.register("host.copy", 1, move |args| {
        seen.fetch_add(1, Ordering::Relaxed);
        Ok(args[0].clone())
    })?;
    let mut doc = assign("o.grid", "[row, row]");
    doc["rules"][0]["vars"] = json!([{"name":"row","expression":"[host.copy('x')]"}]);
    let engine = compiler.compile(doc)?;
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let result = engine.execute(Fact::new("order", "a", json!({"grid":[]})))?;
    assert_eq!(result.facts[0].data["grid"], json!([["x"], ["x"]]));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    Ok(())
}

#[test]
fn target_and_expression_errors_precede_assignment_conflicts() {
    let compiler = schema();
    let expr = "[['x'], [o.miss]]";
    rejected(
        &compiler,
        &assign("o.bad", expr),
        Code::ActionTargetNotFound,
        "rules[0].then[1].target",
    );
    let error = rejected(
        &compiler,
        &assign("o.grid", expr),
        Code::UnknownExpressionReference,
        VALUE,
    );
    assert!(error.message().contains("o.miss"));
}

#[test]
fn shared_rows_are_checked_at_each_distinct_depth() {
    let compiler = Compiler::new().with_fields(
        "order",
        [("tensor", Type::Number.array().array().array().array())],
    );
    let mut doc = assign("o.tensor", "[group, [group]]");
    doc["rules"][0]["vars"] = json!([
        {"name":"row","expression":"[1]"},
        {"name":"pair","expression":"[row, row]"},
        {"name":"group","expression":"[pair, pair]"}
    ]);
    let error = rejected(&compiler, &doc, Code::InvalidSchema, VALUE);
    assert!(error.message().contains("expects number, found array"));
}

#[test]
fn repeated_aliases_do_not_expand_their_logical_tree() -> Result<(), Error> {
    let mut vars = vec![json!({"name":"v0","expression":"[1]"})];
    let mut field = Type::Number.array();
    for i in 0..48 {
        vars.push(json!({"name":format!("v{}", i+1),"expression":format!("[v{i}, v{i}]")}));
        field = field.array();
    }
    let mut doc = assign("o.deep", "v48");
    doc["rules"][0]["vars"] = Value::Array(vars);
    Compiler::new()
        .with_fields("order", [("deep", field)])
        .validate(doc)?;
    Ok(())
}

#[test]
fn later_actions_reuse_declarations_but_not_assignment_hints() {
    let mut doc = assign("o.grid", "[row, [2]]");
    doc["rules"][0]["vars"] = json!([{"name":"row","expression":"[1]"}]);
    doc["rules"][0]["then"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"assign","target":"o.grid","value":"[row, ['x']]"}));
    doc["rules"][0]["enabled"] = json!(false);
    rejected(
        &schema(),
        &doc,
        Code::InvalidSchema,
        "rules[0].then[2].value",
    );
}
