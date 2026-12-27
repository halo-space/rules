use rules::{Engine, Fact, error::Code};
use serde_json::{Value, json};

fn evaluate(expr: &str, n: &Value) -> Result<Value, rules::Error> {
    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"math","rules":[{
        "id":"r","when":[{"type":"row","as":"r"}],
        "then":[{"type":"assign","target":"r.result","value":expr}]
    }]}))?;
    let output = engine.execute(Fact::new("row", "a", json!({"n":n})))?;
    Ok(output.updates[0].value.clone())
}

#[test]
fn signed_remainder_and_ordinary_bounds() {
    for (expr, result) in [
        ("-7 % 3", -1),
        ("7 % -3", 1),
        ("-7 % -3", -1),
        ("r.n % -1", 0),
    ] {
        assert_eq!(evaluate(expr, &json!(i64::MIN)).unwrap(), json!(result));
    }
    assert_eq!(
        evaluate("-r.n", &json!(i64::MIN)).unwrap(),
        json!(1_u64 << 63)
    );
    for expr in ["-r.n", "r.n + 1", "r.n * r.n"] {
        let error = evaluate(expr, &json!(u64::MAX)).unwrap_err();
        assert_eq!(error.code(), Code::ExpressionEvaluation);
    }
}

#[test]
fn floating_arithmetic_requires_lossless_integer_inputs() {
    for expr in [
        "r.n + 0.0",
        "0.0 - r.n",
        "r.n * 1.0",
        "1.0 % r.n",
        "r.n / 1",
        "1 / r.n",
    ] {
        for n in [9_007_199_254_740_993_i64, -9_007_199_254_740_993] {
            let error = evaluate(expr, &json!(n)).expect_err("integer would round");
            assert_eq!(error.code(), Code::ExpressionEvaluation);
            assert!(error.message().contains("exactly"), "{error}");
            assert_eq!(error.path(), Some("rules[0].then[0]"));
        }
    }
    for expr in ["r.n + 0.0", "r.n / 1", "1 / 3", "-7.5 % 2", "2 % 1.5"] {
        assert!(evaluate(expr, &json!(1_u64 << 63)).unwrap().is_f64());
    }
    assert_eq!(evaluate("-7.5 % 2", &json!(1)).unwrap(), json!(-1.5));
    assert_eq!(evaluate("1 / 3", &json!(1)).unwrap(), json!(1.0 / 3.0));
}

#[test]
fn zero_divisors_and_short_circuiting() {
    for zero in ["0", "0.0", "-0.0"] {
        let error = evaluate(&format!("r.n / {zero}"), &json!(u64::MAX)).unwrap_err();
        assert_eq!(error.message(), "division by zero");
        let error = evaluate(&format!("r.n % {zero}"), &json!(7)).unwrap_err();
        assert_eq!(error.message(), "remainder by zero");
    }
    assert_eq!(
        evaluate("true || r.n / 1 > 0", &json!(u64::MAX)).unwrap(),
        json!(true)
    );
}
