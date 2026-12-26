use rules::{
    Engine, Fact,
    error::{Code, Phase},
};
use serde_json::json;

#[test]
fn rules_error_info_round_trips_stable_fields() {
    let engine = Engine::build(json!({
        "schemaVersion":"1.0", "id":"risk_check", "rules":[{
            "id":"risk", "when":[{"type":"order","as":"o","where":"1 / o.qty > 0"}],
            "then":[]
        }]
    }))
    .expect("valid rule");
    let error = engine
        .execute(Fact::new("order", "one", json!({"qty":0})))
        .expect_err("zero denominator");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.location().expect("source").phase(), Phase::Match);
    let info = error.info();
    let value = serde_json::to_value(&info).expect("info should serialize");

    assert_eq!(value["code"], "expression_evaluation");
    assert_eq!(value["message"], "division by zero");
    assert_eq!(value["path"], "rules[0].when[0].where");
    assert_eq!(value["ruleId"], "risk");
    assert_eq!(value["location"]["phase"], "match");
    assert_eq!(value["location"]["path"], "rules[0].when[0].where");

    let decoded: rules::error::Info = serde_json::from_value(value).expect("info should decode");
    assert_eq!(decoded, info);
    assert_eq!(
        serde_json::to_value(decoded).expect("decoded info"),
        json!({
            "code": "expression_evaluation",
            "message": "division by zero",
            "path": "rules[0].when[0].where",
            "ruleId": "risk",
            "location": {"phase": "match", "path": "rules[0].when[0].where"}
        })
    );
}
