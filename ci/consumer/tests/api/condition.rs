use flows::{Message, Registry, Runner, decision, run::Options};
use pollster::block_on;
use rules::{Compiler, Limits, error::Phase};
use serde_json::{Value, json};

use super::order;

#[test]
fn match_limits_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    for (condition, visits, resource, path) in [
        (
            "o.qty == 0",
            1,
            "matcher candidate visits",
            "rules[1].when[1]",
        ),
        ("o.qty == 0", 2, "value bytes", "rules[1].when[1].where"),
        ("qty == 0", 2, "value bytes", "rules[1].vars[0].expression"),
    ] {
        let mut limits = Limits::default();
        limits.run.max_visits = visits;
        limits.run.max_value_bytes = 0;
        let compiler = Compiler::with_limits(limits);
        let rules = json!({"schemaVersion":"1.0","id":"orders","rules":[
            {"id":"off","enabled":false,"when":[{"type":"order","as":"a"}],"then":[]},
            {"id":"price","vars":[{"name":"qty","expression":"o.qty"}],
             "when":[{"type":"order","as":"a"},{"type":"order","as":"o","where":condition}],"then":[]}
        ]});
        let engine = compiler.compile(rules.clone())?;
        let original = engine.execute(order()).unwrap_err();
        assert_eq!(original.code(), rules::error::Code::ResourceLimitExceeded);
        assert_eq!(original.path(), Some(path));
        assert_eq!(original.rule_id(), Some("price"));
        let location = original.location().unwrap();
        assert_eq!(
            (location.phase(), location.path()),
            (Phase::Limit, resource)
        );
        let wire = serde_json::to_vec(&original.info())?;
        let snapshot: rules::error::Info = serde_json::from_slice(&wire)?;
        assert_eq!(snapshot, original.info());
        let json: Value = serde_json::from_slice(&wire)?;
        assert_eq!(json["ruleId"], "price");
        assert_eq!(json["path"], path);
        assert_eq!(json["location"], json!({"phase":"limit","path":resource}));

        check_flow(compiler, &rules, &original)?;
    }
    Ok(())
}

fn check_flow(
    compiler: Compiler,
    rules: &Value,
    original: &rules::Error,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    registry.register(decision::KIND, decision::Factory::new(compiler))?;
    let runner = Runner::build(
        json!({"id":"flow","entry":"check","nodes":[
            {"id":"check","kind":"decision","config":{"rules":rules}}
        ]}),
        &registry,
    )?;
    let input = || Message::new(json!([order()]));
    let error = block_on(runner.run(input())).unwrap_err();
    assert_eq!(
        block_on(runner.explain(input(), Options::new()))
            .unwrap_err()
            .error,
        error
    );
    let cause = std::error::Error::source(&error).and_then(|e| e.downcast_ref::<rules::Error>());
    assert_eq!(cause, Some(original));
    let wire = serde_json::to_vec(&error.info())?;
    let decoded: flows::error::Info = serde_json::from_slice(&wire)?;
    assert_eq!(decoded, error.info());
    assert_eq!((decoded.node(), decoded.step()), (Some("check"), Some(1)));
    assert_eq!(decoded.path(), None);
    assert_eq!(decoded.code(), flows::error::Code::ComponentExecution);
    assert_eq!(decoded.source(), Some(&original.info()));
    let envelope: Value = serde_json::from_slice(&wire)?;
    assert!(envelope.get("path").is_none());
    assert_eq!(envelope["source"], serde_json::to_value(original.info())?);
    Ok(())
}

#[test]
fn variable_storage_keeps_the_source_in_both_envelopes() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    assert_eq!(limits.run.max_vars_bytes, 32 * 1024 * 1024);
    limits.run.max_vars_bytes = 2;
    let compiler = Compiler::with_limits(limits);
    let rules = json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"price","vars":[{"name":"base","expression":"[o.qty]"},
                             {"name":"total","expression":"list.length(base)"}],
        "when":[{"type":"order","as":"o","where":"total > 0"}],"then":[]
    }]});
    let engine = compiler.compile(rules.clone())?;
    let error = engine.execute(order()).unwrap_err();
    assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("price"));
    assert_eq!(error.path(), Some("rules[0].vars[0].expression"));
    assert_eq!(error.location().unwrap().path(), "variable bytes");
    check_flow(compiler, &rules, &error)
}

#[test]
fn pending_operands_report_the_active_source() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    assert_eq!(limits.compile.max_pending_bytes, 16 * 1024 * 1024);
    assert_eq!(limits.run.max_pending_bytes, 32 * 1024 * 1024);
    limits.run.max_pending_bytes = 1;
    let compiler = Compiler::with_limits(limits);
    let rules = json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"check","vars":[{"name":"active","expression":"list.contains([o.qty], 1 / 0)"}],
        "when":[{"type":"order","as":"o","where":"active"}],"then":[]
    }]});
    let engine = compiler.compile(rules.clone())?;
    assert_eq!(engine.limits().max_pending_bytes, 1);
    let error = engine.execute(order()).unwrap_err();
    assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("check"));
    assert_eq!(error.path(), Some("rules[0].vars[0].expression"));
    assert_eq!(error.location().unwrap().path(), "pending bytes");
    check_flow(compiler, &rules, &error)
}

#[test]
fn total_bindings_keep_the_rule_path_inside_flow_errors() -> Result<(), Box<dyn std::error::Error>>
{
    let mut limits = Limits::default();
    assert_eq!(limits.run.max_total_bindings, 1_000_000);
    limits.run.max_total_bindings = 1;
    let compiler = Compiler::with_limits(limits);
    let rules = json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"price","when":[{"type":"order","as":"a"},
            {"type":"order","as":"o","mode":"exists","where":"true"}],"then":[]
    }]});
    let engine = compiler.compile(rules.clone())?;
    let error = engine.execute(order()).unwrap_err();
    assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("price"));
    assert_eq!(error.path(), Some("rules[0].when[1]"));
    let location = error.location().unwrap();
    assert_eq!(
        (location.phase(), location.path()),
        (Phase::Limit, "bindings")
    );
    check_flow(compiler, &rules, &error)
}
