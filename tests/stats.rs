use rules::{Engine, Fact};
use serde_json::json;

#[test]
fn bindings_include_discarded_prefixes_and_retained_quantifiers() {
    let rule = json!({"id":"check","when":[{"type":"order","as":"o"},{"type":"payment","as":"p"}],"then":[]});
    let mut input = json!({"schemaVersion":"1.0","id":"stats","policy":"first","rules":[rule]});
    let orders = vec![
        Fact::new("order", "o1", json!({})),
        Fact::new("order", "o2", json!({})),
    ];
    let stats = Engine::from_json(input.to_string())
        .unwrap()
        .execute(orders.clone())
        .unwrap()
        .stats;
    assert_eq!((stats.bindings, stats.hits), (2, 0));
    input["rules"][0]["when"][1]["mode"] = json!("not");
    input["rules"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"second","when":[{"type":"order","as":"o","mode":"exists"}],"then":[]}));
    let stats = Engine::from_json(input.to_string())
        .unwrap()
        .execute(orders)
        .unwrap()
        .stats;
    assert_eq!((stats.bindings, stats.hits, stats.selected_hits), (5, 3, 1));
}
