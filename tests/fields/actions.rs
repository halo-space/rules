use super::*;

fn action(action: Value) -> Value {
    let mut value = source("true");
    value["rules"][0]["then"] = Value::Array(vec![action]);
    value
}

#[test]
fn assignments_check_the_target_then_the_value() -> Result<(), Error> {
    let compiler = compiler();
    let assign = |target, value| action(json!({"type":"assign","target":target,"value":value}));
    rejected(
        &compiler,
        &assign("o.items[0].skuu", "o.typo"),
        Code::ActionTargetNotFound,
        "rules[0].then[0].target",
    );
    rejected(
        &compiler,
        &assign("o.amount", "o.name"),
        Code::InvalidSchema,
        "rules[0].then[0].value",
    );
    rejected(
        &compiler,
        &assign("o.name", "o.missing"),
        Code::UnknownExpressionReference,
        "rules[0].then[0].value",
    );
    for (target, value) in [
        ("o.hold", "null"),
        ("o.tags", "[1,2]"),
        ("o.tags", "o.items"),
    ] {
        rejected(
            &compiler,
            &assign(target, value),
            Code::InvalidSchema,
            "rules[0].then[0].value",
        );
    }
    for (target, value) in [
        ("o.data.id", "o.amount"),
        ("o.hold", "true"),
        ("o.extra.audit", "o.amount"),
        ("o.items[0]['unit-price']", "o.amount + 1"),
    ] {
        compiler.compile(assign(target, value))?.execute(order())?;
    }
    Ok(())
}

#[test]
fn templates_keep_quoted_keys_and_nested_indices() {
    let compiler = compiler();
    let value = action(json!({
        "type":"event","event":"price","payload":{"line.a":[{"value":"sku {{o.name}} {{o.nmae}}"}]}
    }));
    rejected(
        &compiler,
        &value,
        Code::UnknownExpressionReference,
        r#"rules[0].then[0].payload["line.a"][0].value"#,
    );
    let value = action(json!({
        "type":"invoke","name":"save","args":{"lines":[0,{"value":"{{string.trim(o.amount)}}"}]}
    }));
    rejected(
        &compiler,
        &value,
        Code::InvalidSchema,
        "rules[0].then[0].args.lines[1].value",
    );
}
