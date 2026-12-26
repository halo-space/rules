use rules::{
    Compiler, Fact,
    error::{Code, Phase},
};
use serde_json::json;

use super::{rejected, rule};

#[test]
fn oversized_literals_are_compile_errors() {
    let compiler = Compiler::new();
    for digits in [309, 1024, 8192] {
        let n = "9".repeat(digits);
        for literal in [n.clone(), format!("-{n}"), format!("{n}.0")] {
            let text = rule(&format!("i.n < {literal}")).to_string();
            let error = rejected(&compiler, &text);
            assert_eq!(error.code(), Code::ExpressionParse);
            assert_eq!(error.rule_id(), Some("check"));
            assert_eq!(error.path(), Some("rules[0].when[0].where"));
            assert_eq!(error.location().unwrap().phase(), Phase::Compile);
        }
    }
}

#[test]
fn overflow_is_local_to_one_batch_item() {
    for (expr, input) in [
        ("i.n + 1 > 0", json!(u64::MAX)),
        ("i.n - 1 < 2", json!(i64::MIN)),
        ("i.n * i.n > 0", json!(u64::MAX)),
        ("i.n * i.n > 0", json!(f64::MAX)),
    ] {
        let engine = Compiler::new().compile(rule(expr)).unwrap();
        let mut results =
            engine.batch([input, json!(1)].map(|n| Fact::new("item", "1", json!({"n":n}))));
        let error = results.next().unwrap().unwrap_err();
        assert_eq!(error.code(), Code::ExpressionEvaluation);
        assert_eq!(error.location().unwrap().phase(), Phase::Match);
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
        assert_eq!(results.next().unwrap().unwrap().matched.len(), 1);
    }
}
