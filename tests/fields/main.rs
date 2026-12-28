use rules::{
    Compiler, Error, Fact,
    error::{Code, Phase},
    inspect::{Fields, Type},
};
use serde_json::{Value, json};

mod actions;
mod arrays;
mod isolation;
mod paths;
mod types;

fn compiler() -> Compiler {
    let item = Fields::from([("unit-price", Type::Number), ("sku", Type::String)]);
    let extra = Fields::from([("label", Type::String)]).open();
    Compiler::new().with_fields(
        "order",
        [
            ("hold", Type::Bool.optional()),
            ("amount", Type::Number),
            ("name", Type::String),
            ("items", Type::Object(item).array()),
            ("tags", Type::String.array()),
            ("extra", Type::Object(extra)),
            ("raw", Type::Any),
            ("id", Type::Number),
            ("data", Type::String),
            ("removed", Type::Null),
        ],
    )
}

fn source(expr: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"orders","rules":[
        {"id":"check","when":[{"type":"order","as":"o","where":expr}],"then":[]}
    ]})
}

fn order() -> Fact {
    Fact::new(
        "order",
        "a",
        json!({
            "amount":42, "name":"alice", "items":[{"sku":"s","unit-price":7}],
            "tags":["a"],"extra":{"label":"approved","region":"east"}, "id":7, "data":"x",
            "removed":null, "raw":{"any":[true]}
        }),
    )
}

fn rejected(compiler: &Compiler, value: &Value, code: Code, path: &str) -> Error {
    let error = compiler.validate(value.clone()).expect_err("invalid rule");
    assert_eq!(error.code(), code, "{error}");
    assert_eq!(error.path(), Some(path), "{error}");
    assert_eq!(error.location().unwrap().phase(), Phase::Compile);
    assert_eq!(error.rule_id(), Some("check"));
    let text = value.to_string();
    assert_eq!(compiler.compile(&text).unwrap_err(), error);
    assert_eq!(compiler.validate(text).unwrap_err(), error);
    error
}
