use std::collections::BTreeMap;

use rules::{Decision, Engine, Error, Fact, Observer, error::Code, observer::Hits};
use serde_json::{Value, json};

use super::{ORDERS, output};

type Batch = Vec<(String, BTreeMap<String, usize>)>;

#[derive(Debug, Default, PartialEq)]
struct Trace {
    hits: Option<Batch>,
    selected: Option<Batch>,
    actions: Vec<(String, usize)>,
}

fn batch(hits: Hits<'_>) -> Batch {
    hits.rows()
        .map(|(id, bindings)| {
            (
                id.to_owned(),
                bindings
                    .map(|(key, index)| (key.to_owned(), index))
                    .collect(),
            )
        })
        .collect()
}

impl Observer for Trace {
    fn on_matches(&mut self, hits: Hits<'_>) {
        self.hits = Some(batch(hits));
    }
    fn on_selection(&mut self, hits: Hits<'_>) {
        self.selected = Some(batch(hits));
    }
    fn on_action(&mut self, id: &str, index: usize) {
        self.actions.push((id.to_owned(), index));
    }
}

fn run(engine: &Engine, facts: Vec<Fact>) -> (Trace, Result<Decision, Error>) {
    let mut trace = Trace::default();
    let result = engine.execute_with_observer(facts, &mut trace);
    (trace, result)
}

#[test]
fn imports_match_handwritten_json_and_execution_for_all_policies() {
    let mut hand: Value = serde_json::from_str(include_str!("../../orders/rules.json")).unwrap();
    let samples: Value = serde_json::from_str(include_str!("../../orders/samples.json")).unwrap();
    for policy in ["all", "first", "priority", "unique"] {
        hand["policy"] = json!(policy);
        let imported = output(&["orders", policy], ORDERS);
        assert_eq!(imported, hand);
        let expected = Engine::build(hand.clone()).unwrap();
        let actual = Engine::build(imported).unwrap();
        for sample in samples["cases"].as_array().unwrap() {
            let facts: Vec<Fact> = serde_json::from_value(sample["facts"].clone()).unwrap();
            assert_eq!(
                run(&actual, facts.clone()),
                run(&expected, facts),
                "{policy} {sample}"
            );
        }
        let order = Fact::new("order", "A", json!({"amount":1000,"vip":true}));
        let (trace, result) = run(&actual, vec![order]);
        assert_eq!(trace.hits.as_ref().unwrap().len(), 3);
        let ids: &[&str] = match policy {
            "all" => &["review", "audit", "notice"],
            "first" => &["review"],
            "priority" => &["review", "audit"],
            "unique" => {
                assert_eq!(result.unwrap_err().code(), Code::PolicyConflict);
                assert!(trace.selected.is_none());
                assert_eq!(trace.actions, [] as [(String, usize); 0]);
                continue;
            }
            _ => unreachable!(),
        };
        let decision = result.unwrap();
        assert_eq!(
            decision
                .matched
                .iter()
                .map(|m| m.rule_id.as_str())
                .collect::<Vec<_>>(),
            ids
        );
        assert_eq!(decision.events[0].payload["status"], "review");
        assert_eq!(decision.commands[0].args["items"][0]["amount"], 1000);
    }
}

#[test]
fn repeated_action_columns_keep_cross_kind_order_and_update_visibility() {
    let csv = r#"id,when:order:o,assign:o.stage,event:step,assign:o.stage,invoke:save,event:step
r,*,'one',"{""stage"":""{{o.stage}}""}",'two',"{""stage"":""{{o.stage}}""}","{""stage"":""{{o.stage}}""}""#;
    let engine = Engine::build(output(&["steps", "all"], csv)).unwrap();
    let (trace, result) = run(&engine, vec![Fact::new("order", "A", json!({}))]);
    let decision = result.unwrap();
    assert_eq!(
        trace.actions,
        (0..5).map(|i| ("r".to_owned(), i)).collect::<Vec<_>>()
    );
    assert_eq!(decision.events[0].payload["stage"], "one");
    assert_eq!(decision.commands[0].args["stage"], "two");
    assert_eq!(decision.events[1].payload["stage"], "two");
    assert_eq!(decision.facts[0].data["stage"], "two");
}
