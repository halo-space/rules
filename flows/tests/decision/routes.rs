use flows::{Error, Plan, Registry, Runner, decision};
use serde_json::{Value, json};

use super::{Complete, facts};

fn routes(strict: bool, unhandled: &Value, edges: &Value) -> Result<Plan, Error> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.register("sink", Complete)?;
    let graph = json!({
        "id":"route","strict":strict,"entry":"check","nodes":[
            {"id":"check","kind":"decision","unhandled":unhandled,"config":{"rules":{
                "schemaVersion":"1.0","id":"orders","rules":[{"id":"check_order",
                "when":[{"type":"order","as":"o","where":"o.amount > 0"}],"then":[]}]
            }}},
            {"id":"a","kind":"sink"},{"id":"b","kind":"sink"}
        ],"edges":edges
    });
    Plan::from_json(graph.to_string(), &registry)
}

#[test]
fn strict_exits_distinguish_missing_routes_from_unhandled_and_complete() {
    let edges = json!([{"from":"check","route":"matched","to":"a"},{"from":"check","route":"matched","to":"b"}]);
    let error = routes(true, &json!([]), &edges).expect_err("unmatched has no exit");
    assert_eq!(error.code(), flows::error::Code::InvalidDefinition);
    assert_eq!(error.node(), Some("check"));
    assert!(error.message().contains("unmatched"));
    for (strict, exits) in [(true, json!(["unmatched"])), (false, json!([]))] {
        let runner = Runner::new(routes(strict, &exits, &edges).expect("valid exits"));
        let output = pollster::block_on(runner.run(facts(0))).expect("unhandled");
        assert!(
            matches!(output.completions(),[flows::Completion::Unhandled{route,..}] if route.as_str()=="unmatched")
        );
        let output = pollster::block_on(runner.run(facts(1))).expect("connected");
        assert!(matches!(
            output.completions(),
            [
                flows::Completion::Complete { .. },
                flows::Completion::Complete { .. }
            ]
        ));
    }
}

#[test]
fn explicit_exits_must_be_declared_unique_and_unconnected() {
    for strict in [false, true] {
        for exits in [
            json!(["unknown"]),
            json!(["unmatched", "unmatched"]),
            json!(["matched"]),
            json!([" "]),
        ] {
            let edges = json!([{"from":"check","route":"matched","to":"a"},{"from":"check","route":"matched","to":"b"}]);
            let error = routes(strict, &exits, &edges).expect_err("invalid exits");
            assert_eq!(error.node(), Some("check"));
        }
    }
}

#[test]
fn route_index_preserves_interleaved_target_order() {
    let edges = json!([
        {"from":"check","route":"matched","to":"b"},
        {"from":"check","route":"unmatched","to":"a"},
        {"from":"check","route":"matched","to":"a"}
    ]);
    let runner = Runner::new(routes(true, &json!([]), &edges).expect("valid strict graph"));
    for (amount, expected) in [(1, vec!["b", "a"]), (0, vec!["a"]), (1, vec!["b", "a"])] {
        let output = pollster::block_on(runner.run(facts(amount))).expect("valid run");
        let actual: Vec<_> = output
            .completions()
            .iter()
            .map(flows::Completion::node)
            .collect();
        assert_eq!(actual, expected);
    }
}
