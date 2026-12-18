use rules::{Engine, Fact, error::Code};
use serde_json::json;

fn compile(condition: &str) -> Result<Engine, rules::Error> {
    Engine::from_json(
        json!({"schemaVersion":"1.0","id":"bounds","rules":[{
            "id":"r","when":[{"type":"item","as":"i","where":condition}],"then":[]
        }]})
        .to_string(),
    )
}

#[test]
fn integer_literals_stay_in_range() {
    for value in [
        "18446744073709551616 == 18446744073709551617",
        "-9223372036854775809 < 0",
        "-(9223372036854775809) < 0",
    ] {
        let err = compile(value).expect_err("out-of-range literal");
        assert_eq!(err.code(), &Code::ExpressionParse);
        assert_eq!(err.path(), Some("rules[0].when[0].where"));
    }
    for value in [
        "i.low == -9223372036854775808",
        "i.high == 18446744073709551615",
        "9007199254740993 != 9007199254740992",
        "1 / 2 == 0.5",
        "0 - 9223372036854775808 == i.low",
    ] {
        let fact = Fact::new("item", "1", json!({"low":i64::MIN,"high":u64::MAX}));
        assert_eq!(
            compile(value)
                .expect("in range")
                .execute(fact)
                .expect("valid input")
                .matched
                .len(),
            1
        );
    }
}

#[test]
fn quoted_keys_read_back_after_assignment() -> Result<(), rules::Error> {
    let engine = Engine::from_json(
        json!({"schemaVersion":"1.0","id":"order","rules":[{
            "id":"r","when":[{"type":"item","as":"o"}],"then":[
                {"type":"assign","target":"o['a.b'][0]['amount + tax']","value":"7"},
                {"type":"assign","target":"o.data['id']","value":"o['a.b'][0]['amount + tax']"},
                {"type":"assign","target":"o['risk-level']","value":"o.data.id"}
            ]
        }]})
        .to_string(),
    )?;
    let decision = engine.execute(Fact::new("item", "x", json!({"a.b":[{}]})))?;
    assert_eq!(decision.facts[0].id, "x");
    assert_eq!(
        decision.facts[0].data,
        json!({"a.b":[{"amount + tax":7}],"id":7,"risk-level":7})
    );
    Ok(())
}
