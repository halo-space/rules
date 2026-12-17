use super::support::apply_change;
use super::*;

/// Replay inserts, type-dependent joins, toggles, errors and retractions.
/// Each comparison includes the selected order and every bound fact ID.
#[test]
fn order_replay_agrees_at_every_snapshot() {
    for policy in ["all", "first", "priority", "unique"] {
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
        let limits = Limits::default();
        let plan = compiler::from_json(&input.to_string(), &limits).expect("valid orders");
        let index = Index::compile(&plan).expect("indexable orders");
        let mut facts = (0..8)
            .map(|i| Fact::new("user", i.to_string(), json!({})))
            .collect::<Vec<_>>();
        facts.extend((0..32).map(|i| order(i, 1, true)));
        let mut state = State::load(&index, limits, facts.clone()).expect("valid cold load");
        let mut scan = ScanOracle::new(facts).expect("valid order facts");
        assert_eq!(state.snapshot(), scan.snapshot(&plan, &limits));
        for i in 0..32 {
            let id = i.to_string();
            for change in [
                FactChange::Insert(Fact::new("payment", &id, json!({"order":id}))),
                FactChange::Insert(Fact::new("hold", &id, json!({"order":id}))),
                FactChange::Update(order(i, 0, false)),
                FactChange::Update(order(i, 0, true)),
                FactChange::Update(order(i, 2, true)),
                FactChange::Retract {
                    fact_type: "payment".to_owned(),
                    id: id.clone(),
                },
                FactChange::Retract {
                    fact_type: "hold".to_owned(),
                    id: id.clone(),
                },
                FactChange::Retract {
                    fact_type: "order".to_owned(),
                    id: id.clone(),
                },
                FactChange::Insert(order(i, 1, true)),
            ] {
                apply_change(&mut state, &mut scan, &plan, &limits, change);
            }
        }
    }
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
