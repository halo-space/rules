use rules::{Engine, Fact, Observer, error::Code, observer::Hits};
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Default)]
struct Audit {
    stages: Vec<String>,
    rows: Vec<Vec<(String, BTreeMap<String, usize>)>>,
}

impl Audit {
    fn record(&mut self, stage: &str, hits: Hits<'_>) {
        self.stages.push(stage.to_owned());
        self.rows.push(
            hits.rows()
                .map(|(id, pairs)| {
                    (
                        id.to_owned(),
                        pairs.map(|(key, index)| (key.to_owned(), index)).collect(),
                    )
                })
                .collect(),
        );
    }
}

impl Observer for Audit {
    fn on_matches(&mut self, hits: Hits<'_>) {
        self.record("match", hits);
    }
    fn on_selection(&mut self, hits: Hits<'_>) {
        self.record("select", hits);
    }
    fn on_hit(&mut self, id: &str) {
        self.stages.push(id.to_owned());
    }
    fn on_action(&mut self, id: &str, i: usize) {
        self.stages.push(format!("{id}.{i}"));
    }
    fn on_error(&mut self, _: &rules::Error) {
        self.stages.push("error".to_owned());
    }
}

fn plan(policy: &str, amount: &str) -> Result<Engine, rules::Error> {
    Engine::build(
        json!({"schemaVersion":"1.0","id":"orders","policy":policy,"rules":[
            {"id":"low","when":[{"type":"item","as":"i"}],"then":[]},
            {"id":"high","rank":2,"when":[{"type":"order","as":"o"},{"type":"item","as":"i"},
                {"type":"gate","as":"g","mode":"exists"}],
             "then":[{"type":"event","event":"ready"},{"type":"assign","target":"o.price","value":amount}]}
        ]}),
    )
}

fn facts() -> Vec<Fact> {
    ["item", "order", "gate", "item"]
        .into_iter()
        .enumerate()
        .map(|(i, kind)| Fact::new(kind, i.to_string(), json!({})))
        .collect()
}

#[test]
fn batches_preserve_positions_and_existing_notifications() -> Result<(), rules::Error> {
    let engine = plan("first", "4")?;
    let mut audit = Audit::default();
    let result = engine.execute_with_observer(facts(), &mut audit)?;
    assert_eq!(result, engine.execute(facts())?);
    assert_eq!(
        audit.stages,
        ["match", "select", "high", "high.0", "high.1"]
    );
    assert_eq!(audit.rows[0].len(), result.stats.hits);
    assert_eq!(audit.rows[0][0].0, "low");
    assert_eq!(audit.rows[0][1].1["i"], 3);
    assert_eq!(
        audit.rows[0][3].1,
        BTreeMap::from([("o".into(), 1), ("i".into(), 3)])
    );
    assert_eq!(audit.rows[1], audit.rows[0][2..3]);
    let mut empty = Audit::default();
    engine.execute_with_observer(Vec::<Fact>::new(), &mut empty)?;
    assert_eq!(empty.stages, ["match", "select"]);
    assert!(empty.rows.iter().all(Vec::is_empty));
    Ok(())
}

#[test]
fn only_completed_stages_are_observable() -> Result<(), rules::Error> {
    let engine = plan("unique", "4")?;
    let mut audit = Audit::default();
    let conflict = engine
        .execute_with_observer(facts(), &mut audit)
        .unwrap_err();
    assert_eq!(conflict.code(), Code::PolicyConflict);
    assert_eq!(audit.stages, ["match", "error"]);
    let mut audit = Audit::default();
    let engine = plan("first", "1 / 0")?;
    let failure = engine
        .execute_with_observer(facts(), &mut audit)
        .unwrap_err();
    assert_eq!(failure, engine.execute(facts()).unwrap_err());
    assert_eq!(audit.stages, ["match", "select", "high", "high.0", "error"]);
    Ok(())
}
