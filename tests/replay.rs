use rules::{
    Engine, Fact, FactRef, Matched, Policy,
    error::{Code, Phase},
};
use serde_json::json;

fn engine(policy: Policy) -> Result<Engine, rules::Error> {
    let input = json!({
        "schemaVersion":"1.0","id":"orders","policy":policy,
        "payloads":[{"name":"min","value":50}],
        "rules":[
            {"id":"review","rank":2,
             "vars":[{"name":"score","expression":"o.total / o.items"}],
             "when":[
                 {"type":"user","as":"u"},
                 {"type":"order","as":"o","where":"o.user == u.id && o.active && score >= min"},
                 {"type":"hold","as":"h","mode":"not","where":"h.order == o.id"}
             ],"then":[]},
            {"id":"paid","when":[
                {"type":"order","as":"o","where":"o.active"},
                {"type":"payment","as":"p","mode":"exists","where":"p.order == o.id"}
            ],"then":[]}
        ]
    });
    Engine::build(input)
}

fn order(i: usize, items: usize, active: bool) -> Fact {
    Fact::new(
        "order",
        i.to_string(),
        json!({
            "user":((i + items) % 8).to_string(),"total": i * 5, "items":items, "active":active
        }),
    )
}

fn reference(fact: &Fact) -> FactRef {
    FactRef {
        fact_type: fact.fact_type.clone(),
        id: fact.id.clone(),
    }
}

// Derive the expected business result directly from the current order book.
// User order is 0..8, with orders for each user in input order.
fn expected(facts: &[Fact]) -> Vec<Matched> {
    let mut reviews = Vec::new();
    let mut payments = Vec::new();
    for order in facts
        .iter()
        .filter(|f| f.fact_type == "order" && f.data["active"] == true)
    {
        let has = |kind: &str| {
            facts
                .iter()
                .any(|f| f.fact_type == kind && f.data["order"] == order.id)
        };
        if has("payment") {
            payments.push(Matched {
                rule_id: "paid".into(),
                bindings: [("o".into(), reference(order))].into(),
            });
        }
        if !has("hold")
            && order.data["total"].as_u64().expect("order total")
                >= 50 * order.data["items"].as_u64().expect("item count")
        {
            let user = order.data["user"].as_str().expect("user id");
            reviews.push(Matched {
                rule_id: "review".into(),
                bindings: [
                    (
                        "u".into(),
                        FactRef {
                            fact_type: "user".into(),
                            id: user.into(),
                        },
                    ),
                    ("o".into(), reference(order)),
                ]
                .into(),
            });
        }
    }
    reviews.sort_by(|a, b| a.bindings["u"].id.cmp(&b.bindings["u"].id));
    reviews.extend(payments);
    reviews
}

fn check(engine: &Engine, policy: Policy, facts: &[Fact]) {
    let mut matches = expected(facts);
    let result = engine.execute(facts.to_vec());
    match policy {
        Policy::Unique if matches.len() > 1 => {
            assert_eq!(
                result.expect_err("conflicting orders").code(),
                Code::PolicyConflict
            );
            return;
        }
        Policy::First => matches.truncate(1),
        Policy::Priority if matches.iter().any(|m| m.rule_id == "review") => {
            matches.retain(|m| m.rule_id == "review");
        }
        Policy::All | Policy::Priority | Policy::Unique => {}
    }
    assert_eq!(result.expect("valid orders").matched, matches);
}

#[test]
fn order_replay() -> Result<(), rules::Error> {
    for policy in [Policy::All, Policy::First, Policy::Priority, Policy::Unique] {
        let engine = engine(policy)?;
        let verify = |facts: &[Fact]| check(&engine, policy, facts);
        let mut facts: Vec<_> = (0..8)
            .map(|i| Fact::new("user", i.to_string(), json!({})))
            .collect();
        facts.extend((0..32).map(|i| order(i, 1, true)));
        verify(&facts);
        for i in 0..32 {
            // Reinserting the first order moves it behind all remaining orders.
            let id = i.to_string();
            let index = facts
                .iter()
                .position(|f| f.fact_type == "order" && f.id == id)
                .expect("existing order");
            facts.push(Fact::new("payment", &id, json!({"order":id})));
            verify(&facts);
            facts.push(Fact::new("hold", &id, json!({"order":id})));
            verify(&facts);

            facts[index] = order(i, 0, false);
            verify(&facts);
            facts[index] = order(i, 0, true);
            let error = engine.execute(facts.clone()).expect_err("zero items");
            assert_eq!(error.code(), Code::ExpressionEvaluation);
            assert_eq!(error.rule_id(), Some("review"));
            assert_eq!(error.path(), Some("rules[0].vars[0].expression"));
            assert_eq!(
                error.location().map(rules::error::Location::phase),
                Some(Phase::Match)
            );
            facts[index] = order(i, 2, true);
            verify(&facts);

            for kind in ["payment", "hold", "order"] {
                facts.retain(|f| f.fact_type != kind || f.id != id);
                verify(&facts);
            }
            facts.push(order(i, 1, true));
            verify(&facts);
        }
    }
    Ok(())
}
