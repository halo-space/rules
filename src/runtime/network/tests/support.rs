use super::*;

pub(super) fn assert_differential(input: &str, facts: Vec<Fact>) {
    assert_differential_with_limits(input, facts, Limits::default());
}

pub(super) fn assert_differential_with_limits(input: &str, facts: Vec<Fact>, limits: Limits) {
    let plan = compiler::from_json(input, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("rules should build a network");
    let mut state = State::new(&network, limits).expect("state should initialize");
    let mut oracle = ScanOracle::new(Vec::new()).expect("empty oracle should be valid");

    assert_eq!(
        state.snapshot(),
        oracle.snapshot(&plan, &limits),
        "candidate and scan should agree before inserts"
    );

    for fact in facts {
        state
            .insert(fact.clone())
            .expect("candidate insert should succeed");
        oracle
            .apply(FactChange::Insert(fact))
            .expect("oracle insert should succeed");
        assert_eq!(
            state.snapshot(),
            oracle.snapshot(&plan, &limits),
            "candidate and scan should agree after each insert"
        );
    }
}

pub(super) fn apply_change(
    state: &mut State<'_>,
    oracle: &mut ScanOracle,
    plan: &crate::model::Plan,
    limits: &Limits,
    change: FactChange,
) {
    match &change {
        FactChange::Insert(fact) => state
            .insert(fact.clone())
            .expect("candidate insert should succeed"),
        FactChange::Update(fact) => state
            .update(fact.clone())
            .expect("candidate update should succeed"),
        FactChange::Retract { fact_type, id } => state
            .retract(fact_type, id)
            .expect("candidate retract should succeed"),
    }
    oracle.apply(change).expect("oracle change should succeed");
    assert_eq!(
        state.snapshot(),
        oracle.snapshot(plan, limits),
        "candidate and scan should agree after lifecycle change"
    );
}
