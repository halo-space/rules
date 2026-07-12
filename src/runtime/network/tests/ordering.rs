use super::*;

#[test]
fn settling_reports_errors_in_rule_order() {
    let limits = Limits::default();
    let plan = compiler::from_json(STRICT_ORDER, &limits).expect("strict rules should compile");
    let network = Network::compile(&plan).expect("strict rules should build a network");
    let facts = vec![
        Fact::new("order", "order-1", json!({ "first": false, "second": 1 })),
        Fact::new("order", "order-2", json!({ "first": 1, "second": false })),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&network, limits).expect("state should initialize");
    for fact in facts {
        state
            .insert(fact)
            .expect("insert should store strict results");
    }

    let candidate = state
        .snapshot()
        .expect_err("candidate snapshot should preserve strict error");
    let expected = oracle
        .snapshot(&plan, &limits)
        .expect_err("scan snapshot should preserve strict error");
    assert_eq!(candidate, expected);
    assert_eq!(candidate.rule_id(), Some("first_rule"));
}
