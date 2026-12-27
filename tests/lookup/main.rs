use rules::{
    Compiler, Engine, Error, Fact, Limits,
    error::{Code, Phase},
};
use serde_json::json;

mod keys;
mod miss;
mod order;
mod values;
mod visits;

const INDEX: &str = "b.owner == a.id";
const SCAN: &str = "b.data['owner'] == a.id";

fn engine(condition: &str, bytes: usize, visits: usize) -> Engine {
    let mut limits = Limits::default();
    limits.run.max_value_bytes = bytes;
    limits.run.max_visits = visits;
    build(condition, &limits)
}

fn build(condition: &str, limits: &Limits) -> Engine {
    Compiler::with_limits(*limits)
        .compile(json!({
            "schemaVersion":"1.0","id":"joins","rules":[{
                "id":"orders","when":[
                    {"type":"user","as":"a"},
                    {"type":"order","as":"b","where":condition}
                ],"then":[]
            }]
        }))
        .expect("valid join")
}

fn user(id: &str, group: usize) -> Fact {
    Fact::new("user", id, json!({"group":group}))
}

fn order(id: &str, owner: &str, group: usize) -> Fact {
    Fact::new("order", id, json!({"group":group, "owner":owner}))
}

fn failure(indexed: &str, scan: &str, bytes: usize, facts: &[Fact]) -> Error {
    let index = engine(indexed, bytes, 100);
    let ordered = engine(scan, bytes, 100);
    let expected = ordered
        .explain(facts.to_vec())
        .expect_err("ordered evaluation must fail");
    let actual = index
        .explain(facts.to_vec())
        .expect_err("lookup must preserve the failure");
    assert_eq!(actual, expected);
    assert_eq!(actual.error.rule_id(), Some("orders"));
    let error = *actual.error;
    assert_eq!(index.execute(facts.to_vec()), Err(error.clone()));
    error
}

fn limit(error: &Error, name: &str) {
    limit_at(error, name, "rules[0].when[1].where");
}

fn limit_at(error: &Error, name: &str, path: &str) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    let location = error.location().expect("limit location");
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), name);
    assert_eq!(error.path(), Some(path));
    assert_eq!(error.rule_id(), Some("orders"));
}
