//! Check order rules before publishing them. The host supplies the data contract.
use rules::{
    Compiler, Error, Fact,
    error::Code,
    inspect::{Fields, Type},
};
use serde_json::{Value, json};

fn definition(condition: &str) -> Value {
    json!({
        "schemaVersion":"1.0", "id":"shipping",
        "rules":[{"id":"approve",
            "when":[{"type":"order","as":"o","where":condition}],
            "then":[{"type":"event","event":"approved","payload":{"id":"{{o.id}}"}}]
        }]
    })
}

fn main() -> Result<(), Error> {
    let line = Fields::from([("price", Type::Number)]);
    let compiler = Compiler::new().with_fields(
        "order",
        [
            ("hold", Type::Bool.optional()),
            ("lines", Type::Object(line).array()),
            ("extra", Type::Object(Fields::default().open())),
        ],
    );

    let order = Fact::new(
        "order",
        "A",
        json!({
            "lines":[{"price":25}], "extra":{"channel":"web"}
        }),
    );
    // With dynamic data, a misspelled field also appears missing.
    let typo = definition("is_missing(o.hlod)");
    assert_eq!(
        Compiler::new()
            .compile(typo.clone())?
            .execute(order.clone())?
            .stats
            .events,
        1
    );
    for (rule, code) in [
        (typo, Code::UnknownExpressionReference),
        (definition("o.lines[0].price > '20'"), Code::InvalidSchema),
    ] {
        let error = compiler.validate(rule).expect_err("invalid order rule");
        assert_eq!(error.code(), code);
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
        println!("{error}");
    }

    let engine = compiler.compile(definition(
        "is_missing(o.hold) && exists(o.lines[0]) && o.lines[0].price > 20 && o.extra.channel == 'web'",
    ))?;
    let decision = engine.execute(order)?;
    assert_eq!(decision.stats.events, 1);
    println!("approved {}", decision.events[0].payload["id"]);
    Ok(())
}
