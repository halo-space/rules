use std::sync::Arc;

use serde_json::json;

use crate::{Error, Limits, Registry, compile, plan::Routes};

#[test]
fn fixed_nodes_share_labels_and_only_store_their_own_links() -> Result<(), Error> {
    let mut registry = Registry::new();
    let labels: Vec<_> = (0..512).map(|i| format!("r{i}")).collect();
    registry.bind("task", labels.iter().map(String::as_str), |_, _| panic!())?;
    let source = json!({
        "id":"chain","entry":"a",
        "nodes":[{"id":"a","kind":"task"},{"id":"b","kind":"task"},{"id":"c","kind":"task"}],
        "edges":[
            {"from":"a","route":"r0","to":"b"},
            {"from":"a","route":"r0","to":"c"},
            {"from":"b","route":"r1","to":"c"}
        ]
    });
    let plan = compile::from_source(source.into(), &registry, Limits::default())?;
    drop(registry);
    let [a, b, c] = &plan.nodes[..] else {
        panic!("expected three nodes")
    };
    let Routes::Shared(first, links) = &a.routes else {
        panic!("expected fan-out")
    };
    let Routes::Direct(second, _, 2) = &b.routes else {
        panic!("expected a single edge")
    };
    let Routes::Shared(last, none) = &c.routes else {
        panic!("expected no edges")
    };
    assert!(Arc::ptr_eq(first, second) && Arc::ptr_eq(second, last));
    assert_eq!(first.len(), labels.len());
    assert_eq!(links.len(), 1);
    assert!(none.is_empty());
    assert_eq!(links.values().next().unwrap().as_slice(), &[1, 2]);
    Ok(())
}
