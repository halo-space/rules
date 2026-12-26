use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{Cache, Compiler, Engine, Error, Limits, Mode, Policy, inspect::Action};
use serde_json::json;

#[test]
fn validation_and_build_report_identical_errors() -> Result<(), Error> {
    let input = json!({"schemaVersion":"1.0","id":"orders","rules":[
        {"id":"off","enabled":false,"when":[{"type":"order","as":"o","where":"x.id == 1"}],"then":[]}
    ]}).to_string();
    let error = Compiler::new()
        .validate(&input)
        .expect_err("disabled references are checked");
    assert_eq!(error.path(), Some("rules[0].when[0].where"));
    assert_eq!(error.rule_id(), Some("off"));
    assert_eq!(error, Engine::build(&input).expect_err("same definition"));
    let mut limits = Limits::default();
    limits.compile.max_rule_bytes = 5;
    let compiler = Compiler::with_limits(limits);
    assert_eq!(
        compiler.validate(&input).expect_err("oversized"),
        compiler.compile(&input).expect_err("oversized")
    );
    Compiler::new().validate(r#"{"schemaVersion":"1.0","id":"valid","rules":[]}"#)
}

#[test]
fn inspection_covers_static_and_dynamic_dependencies_without_invoking_functions()
-> Result<(), Box<dyn std::error::Error>> {
    let count = Arc::new(AtomicUsize::new(0));
    let calls = Arc::clone(&count);
    let mut compiler = Compiler::new();
    compiler.register("app.copy", 1, move |args| {
        calls.fetch_add(1, Ordering::Relaxed);
        Ok(args[0].clone())
    })?;
    let source = json!({
        "schemaVersion":"1.0","id":"orders","policy":"priority","version":"v1",
        "payloads":[{"name":"base","value":{"rate":3,"token":"secret"}},
                    {"name":"rate","expression":"app.copy(base.rate)"}],
        "rules":[
            {"id":"off","enabled":false,"when":[{"type":"trial","as":"t"}],"then":[]},
            {"id":"price","rank":4,"vars":[{"name":"total","expression":"o.items?[0]['net-price'] * rate"}],
             "when":[{"type":"order","as":"o","where":"total > 0 && (true || app.copy(o.active))"},
                     {"type":"user","as":"u","mode":"exists","where":"u.id == o.user"}],
             "then":[
                {"type":"assign","target":"o.total","value":"app.copy(total)"},
                {"type":"event","event":"done","payload":{"nested":[{"str":"{{o.id}}:{{string.trim(o.name)}} / {{o.id}}"}]}},
                {"type":"invoke","name":"save","args":{"total":"{{o.total}}"}}
             ]}
        ]
    });
    let engine = compiler.compile(source.to_string())?;
    let plan = engine.inspect();
    assert_eq!(plan, engine.inspect());
    assert_eq!(count.load(Ordering::Relaxed), 1);
    assert_eq!(plan.policy, Policy::Priority);
    assert_eq!(plan.disabled[0].id, "off");
    assert_eq!(plan.payloads[1].deps.reads, ["base.rate"]);
    assert_eq!(plan.payloads[1].deps.calls, ["app.copy"]);
    let rule = &plan.rules[0];
    assert_eq!((rule.index, rule.rank), (1, 4));
    assert_eq!(
        rule.vars[0].deps.reads,
        [r#"o.items?[0]["net-price"]"#, "rate"]
    );
    assert_eq!(rule.patterns[0].deps.calls, ["app.copy"]);
    assert_eq!(rule.patterns[0].deps.reads, ["o.active", "total"]);
    assert_eq!(rule.patterns[1].mode, Mode::Exists);
    assert_eq!(rule.patterns[1].deps.reads, ["o.user", "u.id"]);
    assert!(
        matches!(&rule.actions[0], Action::Assign { target:"o.total", deps } if deps.reads == ["total"])
    );
    assert!(
        matches!(&rule.actions[1], Action::Event { name:"done", deps }
        if deps.reads == ["o.id", "o.name"] && deps.calls == ["string.trim"])
    );
    assert!(
        matches!(&rule.actions[2], Action::Invoke { name:"save", deps } if deps.reads == ["o.total"])
    );
    assert!(!serde_json::to_string(&plan)?.contains("secret"));
    Ok(())
}

#[test]
fn cached_inspection_preserves_reference_order() -> Result<(), Error> {
    let input = r#"{"schemaVersion":"1.0","id":"cached","rules":[
        {"id":"r","when":[{"type":"order","as":"o","where":"o.a == o.b && o.a > 0"}],"then":[]}
    ]}"#;
    let cache = Cache::new(1)?;
    let a = Compiler::new().compile_cached(input, &cache)?;
    let b = Compiler::new().compile_cached(input, &cache)?;
    assert_eq!(a.inspect(), b.inspect());
    assert_eq!(a.inspect().rules[0].patterns[0].deps.reads, ["o.a", "o.b"]);
    Ok(())
}
