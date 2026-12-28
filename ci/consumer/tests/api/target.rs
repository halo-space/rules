use rules::{Compiler, Limits, Mode, error::Code};
use serde_json::json;

#[test]
fn target_checks_agree_with_complete_rules() {
    let bindings = [("o", Mode::One), ("a", Mode::Exists), ("h", Mode::Not)];
    let patterns = bindings.map(|(name, mode)| json!({"type":"order","as":name,"mode":mode}));
    let compiler = Compiler::new();
    for path in [
        "o.value",
        "o.data.id",
        "o.items[0]['unit-price']",
        "o['data']['type']",
        "o",
        "o.data",
        "o.id",
        "o..bad",
        "o?.value",
        "o[0]",
        "a.x",
        "h.x",
        "u.x",
    ] {
        let checked = compiler.validate_target(path, bindings);
        let rule = json!({"schemaVersion":"1.0","id":"orders","rules":[{
            "id":"price","when":patterns,"then":[{"type":"assign","target":path,"value":"1"}]
        }]});
        let full = compiler.validate(rule);
        assert_eq!(checked.is_ok(), full.is_ok(), "{path}: {full:?}");
        if let Err(error) = checked {
            let cause = full.unwrap_err();
            assert_eq!(error.code(), Code::ActionTargetNotFound);
            assert_eq!(error.code(), cause.code());
            assert_eq!(error.message(), cause.message());
            assert_eq!(error.path(), None);
            assert_eq!(error.rule_id(), None);
            assert_eq!(cause.path(), Some("rules[0].then[0].target"));
        }
    }
}

#[test]
fn standalone_targets_use_the_compiler_limits() {
    let mut limits = Limits::default();
    limits.compile.max_expression_tokens = 3;
    let compiler = Compiler::with_limits(limits);
    let bindings = [("o", Mode::One)];
    compiler.validate_target("o.x", bindings).unwrap();
    let error = compiler.validate_target("o.x.y", bindings).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), None);
}
