use super::*;

#[test]
fn optional_open_and_reserved_fields_keep_runtime_meaning() -> Result<(), Error> {
    let compiler = compiler();
    for expr in [
        "is_missing(o.hold) && !exists(o.hold) && o.hold == null",
        "o.id == 'a' && o.type == 'order' && o.data.id == 7 && o.data.data == 'x'",
        "o['data']['items']?[0]['unit-price'] == 7 && o.items[0].sku == 's'",
        "is_missing(o.items[12]?.sku) && o.items[9].sku == null",
        "o.extra.region == 'east' && o.raw.any[0] && is_null(o.removed)",
        "exists(o.extra.label) && is_missing(o.extra.missing[2].more)",
    ] {
        let value = source(expr);
        let checked = compiler.compile(value.clone())?.execute(order())?;
        let dynamic = Compiler::new().compile(value)?.execute(order())?;
        assert_eq!(checked, dynamic, "{expr}");
        assert_eq!(checked.stats.hits, 1, "{expr}");
    }
    Ok(())
}

#[test]
fn presence_safe_access_and_short_circuit_do_not_hide_typos() {
    let compiler = compiler();
    for expr in [
        "is_missing(o.hlod)",
        "exists(o?.hlod)",
        "is_null(o.data.hlod)",
        "true || o.hlod",
        "o.items?[0]['hlod'] > 0",
        "o['hlod']",
    ] {
        let error = rejected(
            &compiler,
            &source(expr),
            Code::UnknownExpressionReference,
            "rules[0].when[0].where",
        );
        assert!(error.message().contains("hlod"), "{error}");
    }
}

#[test]
fn aliases_and_quantified_candidates_use_their_own_fact_type() -> Result<(), Error> {
    let mut value = source("row.sku == 's'");
    value["rules"][0]["vars"] = json!([
        {"name":"rows","expression":"o.data.items"},
        {"name":"row","expression":"rows[0]"}
    ]);
    value["rules"][0]["when"][0]["mode"] = json!("exists");
    let compiler = compiler();
    assert_eq!(
        compiler
            .compile(value.clone())?
            .execute(order())?
            .stats
            .hits,
        1
    );
    value["rules"][0]["when"][0]["where"] = json!("row.skuu == 's'");
    rejected(
        &compiler,
        &value,
        Code::UnknownExpressionReference,
        "rules[0].when[0].where",
    );
    value["rules"][0]["vars"][1]["expression"] = json!("rows[0].missing");
    rejected(
        &compiler,
        &value,
        Code::UnknownExpressionReference,
        "rules[0].vars[1].expression",
    );
    Ok(())
}

#[test]
fn literal_arrays_keep_each_alias_and_its_own_fields() -> Result<(), Error> {
    let mut value = source(
        "row.sku == 's' && groups[0][1].region == 'east' && facts[0].id == 'a' && facts[0].data.id == 7",
    );
    value["rules"][0]["vars"] = json!([
        {"name":"groups","expression":"[[o.items[0], o.extra]]"},
        {"name":"rows","expression":"groups[0]"},
        {"name":"row","expression":"rows[0]"},
        {"name":"facts","expression":"[o]"}
    ]);
    let compiler = compiler();
    assert_eq!(
        compiler
            .compile(value.clone())?
            .execute(order())?
            .stats
            .hits,
        1
    );
    for expr in [
        "row.skuu == 's'",
        "is_missing(groups[0][0].region)",
        "exists(facts[0].data.hlod)",
    ] {
        value["rules"][0]["when"][0]["where"] = json!(expr);
        rejected(
            &compiler,
            &value,
            Code::UnknownExpressionReference,
            "rules[0].when[0].where",
        );
    }
    Ok(())
}

#[test]
fn disabled_rules_and_join_bindings_keep_original_locations() -> Result<(), Error> {
    let mut value = source("true");
    value["rules"][0]["enabled"] = json!(false);
    value["rules"][0]["when"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "type":"buyer","as":"b","mode":"not","where":"b.code == o.name"
        }));
    let dynamic = compiler();
    dynamic.validate(value.clone())?;
    let typed = dynamic.with_fields("buyer", [("code", Type::Number)]);
    rejected(
        &typed,
        &value,
        Code::InvalidSchema,
        "rules[0].when[1].where",
    );
    value["rules"][0]["when"][1]["where"] = json!("b.name == o.name");
    rejected(
        &typed,
        &value,
        Code::UnknownExpressionReference,
        "rules[0].when[1].where",
    );
    Ok(())
}
