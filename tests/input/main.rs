mod budget;
mod depth;
mod identity;
mod json;
mod numbers;
mod parser;
mod release;
mod template;
mod text;

use rules::{Cache, Compiler, Error};
use serde_json::{Value, json};

fn rule(condition: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"input","rules":[{
        "id":"check","when":[{"type":"item","as":"i","where":condition}],"then":[]
    }]})
}

fn rejected(compiler: &Compiler, text: &str) -> Error {
    let cache = Cache::new(1).unwrap();
    let error = compiler.validate(text).expect_err("invalid definition");
    assert_eq!(compiler.compile(text).unwrap_err(), error);
    assert_eq!(compiler.compile_cached(text, &cache).unwrap_err(), error);
    assert!(cache.is_empty());
    error
}
