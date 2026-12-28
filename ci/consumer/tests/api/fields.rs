use std::error::Error as _;

use flows::{Registry, Runner, decision, error::Info};
use rules::{
    Cache, Compiler, Error,
    error::Code,
    inspect::{Fields, Type},
};
use serde_json::{Value, json};

#[test]
fn decision_nodes_retain_the_field_error_and_original_path()
-> Result<(), Box<dyn std::error::Error>> {
    let source = super::definition("{{o.lines[0].prcie}}");
    let fields: Fields = [("price", Type::Number)].into_iter().collect();
    let compiler = Compiler::new().with_fields(
        "order",
        [
            ("lines", Type::Object(fields).array()),
            ("status", Type::String.optional()),
        ],
    );
    verify(
        compiler,
        source,
        Code::UnknownExpressionReference,
        "rules[0].then[1].args.lines[0].price",
        "o.lines[0].prcie",
    )
}

#[test]
fn decision_nodes_retain_inner_assignment_conflicts() -> Result<(), Box<dyn std::error::Error>> {
    let mut source = super::definition("0");
    source["rules"][0]["vars"] = json!([
        {"name":"prices","expression":"[[],['x']]"},
        {"name":"alias","expression":"prices"}
    ]);
    source["rules"][0]["then"][1] = json!({"type":"assign","target":"o.grid","value":"alias"});
    let compiler = Compiler::new().with_fields(
        "order",
        [
            ("grid", Type::Number.array().array()),
            ("status", Type::String),
        ],
    );
    verify(
        compiler,
        source,
        Code::InvalidSchema,
        "rules[0].then[1].value",
        "expects number, found string",
    )
}

fn verify(
    compiler: Compiler,
    source: Value,
    code: Code,
    path: &str,
    detail: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let cache = Cache::new(1)?;
    Compiler::new().compile_cached(source.clone(), &cache)?;
    let cause = compiler.validate(source.to_string()).unwrap_err();
    assert_eq!(cause.code(), code);
    assert_eq!(cause.rule_id(), Some("price"));
    assert_eq!(cause.path(), Some(path));
    assert!(cause.message().contains(detail));
    assert_eq!(
        compiler.compile_cached(source.clone(), &cache).unwrap_err(),
        cause
    );
    let mut registry = Registry::new();
    registry.register(decision::KIND, decision::Factory::new(compiler))?;
    let graph = json!({"id":"flow","entry":"check","nodes":[
        {"id":"check","kind":"decision","config":{"rules":source}}
    ]});
    for error in [
        Runner::build(graph.to_string(), &registry).unwrap_err(),
        Runner::build(graph, &registry).unwrap_err(),
    ] {
        assert_eq!(
            error.source().and_then(|e| e.downcast_ref::<Error>()),
            Some(&cause)
        );
        let info: Info = serde_json::from_slice(&serde_json::to_vec(&error.info())?)?;
        assert_eq!(info.code(), flows::error::Code::InvalidConfiguration);
        assert_eq!(info.node(), Some("check"));
        let outer = format!("nodes[0].config.rules.{path}");
        assert_eq!(info.path(), Some(outer.as_str()));
        assert_eq!(info.source(), Some(&cause.info()));
    }
    Ok(())
}
