use super::*;

#[test]
fn incompatible_operands_are_compile_errors() {
    let compiler = compiler();
    rejected(
        &compiler,
        &source("is_missing(42)"),
        Code::InvalidSchema,
        "rules[0].when[0].where",
    );
    for expr in [
        "o.amount",
        "o.name && true",
        "!o.amount",
        "-o.name > 0",
        "o.amount + '1' == 1",
        "o.amount == o.name",
        "o.name < 5",
        "o.hold >= true",
        "o.name in o.extra",
        "o.amount not in o.tags",
        "o.amount in ['x','y']",
        "list.contains(o.tags, o.amount)",
        "string.contains(o.name, o.amount)",
        "string.upper(o.amount) == 'A'",
        "date.before(o.name, o.hold)",
        "list.length(o.name) > 0",
        "o.extra.label + 1 > 0",
        "o.id == 1",
        "o.data.id == 'x'",
        "exists(o.items.sku)",
        "is_missing(o.extra[0])",
        "o.name?.length == 0",
    ] {
        let error = rejected(
            &compiler,
            &source(expr),
            Code::InvalidSchema,
            "rules[0].when[0].where",
        );
        assert!(error.message().contains("found"), "{expr}: {error}");
    }
}

#[test]
fn typed_results_propagate_without_running_expressions() -> Result<(), Error> {
    let mut value = source("total > threshold && list.contains(o.tags, string.lower(o.name))");
    value["payloads"] = json!([{"name":"threshold","value":4}]);
    value["rules"][0]["vars"] = json!([
        {"name":"total","expression":"o.amount + list.length(o.items)"}
    ]);
    compiler().validate(value.clone())?;
    value["payloads"][0]["value"] = json!("4");
    rejected(
        &compiler(),
        &value,
        Code::InvalidSchema,
        "rules[0].when[0].where",
    );
    for expr in [
        "true || o.amount / 0 > 1",
        "o.name in []",
        "o.amount in [42,'n']",
        "o.name < 'b'",
        "list.length(o.tags) >= 0",
        "is_null(o.hold) || o.hold",
        "o.raw.dynamic == o.extra.unknown",
        "date.before(o.name, 'bad-date')",
    ] {
        compiler().validate(source(expr))?;
    }
    Ok(())
}
