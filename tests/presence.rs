use rules::{Engine, Fact};
use serde_json::json;

#[test]
fn quoted_fact_keys_preserve_presence_and_identity() {
    let input = json!({
        "schemaVersion":"1.0","id":"read","rules":[{
            "id":"check","when":[{"type":"order","as":"o","where":
                "exists(o['risk-level']) && o['risk-level'] == o.data['risk-level'] && is_null(o['note']) && !is_missing(o['note']) && is_missing(o['absent']) && o['id'] == 'key' && o['type'] == 'order' && o['data']['id'] == 'business' && exists(o['id']) && !exists(o['id'].field)"}],
            "then":[{"type":"event","event":"seen","payload":{"level":"{{o['risk-level']}}"}}]
        }]
    });
    let decision = Engine::from_json(input.to_string())
        .unwrap()
        .execute(Fact::new(
            "order",
            "key",
            json!({"risk-level":"high","id":"business","note":null}),
        ))
        .unwrap();
    assert_eq!(decision.events[0].payload["level"], "high");
}

#[test]
fn safe_indexes_accept_both_spellings() {
    for path in ["o.items?.[0]", "o.items?[0]"] {
        let input = json!({"schemaVersion":"1.0","id":"read","rules":[{
            "id":"safe","when":[{"type":"order","as":"o","where":format!("{path} == null")}],"then":[]
        }]});
        let engine = Engine::from_json(input.to_string()).unwrap();
        let decision = engine
            .execute(Fact::new("order", "key", json!({"items":false})))
            .unwrap();
        assert_eq!(decision.matched.len(), 1);
    }
}

#[test]
fn fact_and_data_share_strict_and_safe_index_semantics() {
    for root in ["o", "o.data"] {
        let input = |condition: &str| {
            json!({"schemaVersion":"1.0","id":"read","rules":[{
                "id":"index","when":[{"type":"order","as":"o","where":condition}],"then":[]
            }]})
            .to_string()
        };
        let fact = Fact::new("order", "o1", json!({"0":null}));
        let strict =
            Engine::from_json(input(&format!("{root}[0] == null"))).expect("valid index syntax");
        let error = strict
            .execute(fact.clone())
            .expect_err("object used as an array");
        assert_eq!(error.code(), &rules::error::Code::ExpressionEvaluation);
        let condition = format!(
            "is_missing({root}[0]) && {root}?[0] == null && exists({root}['0']) && is_null({root}['0'])"
        );
        let safe = Engine::from_json(input(&condition)).expect("valid safe index");
        assert_eq!(safe.execute(fact).expect("safe access").matched.len(), 1);
    }
}
