use rules::{Compiler, Engine, Fact, Limits, error::Code};
use serde_json::json;

fn engine(limits: &Limits) -> Engine {
    let source = r#"{"schemaVersion":"1.0","id":"preflight","rules":[{"id":"r","when":[{"type":"order","as":"order"}],"then":[]}]}"#;
    Compiler::with_limits(*limits)
        .compile(source)
        .expect("rule should compile")
}

#[test]
fn engine_check_accepts_valid_input_and_exposes_limits() {
    let mut limits = Limits::default();
    limits.run.max_facts = 2;
    let engine = engine(&limits);

    assert_eq!(engine.limits(), limits.run);
    engine
        .check(Fact::new("order", "order-1", json!({"amount": 10})))
        .expect("valid input should pass preflight");
}

#[test]
fn engine_check_rejects_shape_identity_duplicates_and_count() {
    let mut limits = Limits::default();
    limits.run.max_facts = 1;
    let limited = engine(&limits);

    let empty_type = limited
        .check(Fact::new(" ", "id", json!({})))
        .expect_err("empty type should fail preflight");
    assert_eq!(empty_type.code(), Code::InvalidFact);

    let invalid_data = limited
        .check(Fact::new("order", "id", json!("not an object")))
        .expect_err("non-object data should fail preflight");
    assert_eq!(invalid_data.code(), Code::InvalidFact);

    let duplicate = engine(&Limits::default())
        .check(vec![
            Fact::new("order", "same", json!({})),
            Fact::new("order", "same", json!({})),
        ])
        .expect_err("duplicate identity should fail preflight");
    assert_eq!(duplicate.code(), Code::DuplicateFactId);

    let too_many = limited
        .check(vec![
            Fact::new("order", "one", json!({})),
            Fact::new("order", "two", json!({})),
        ])
        .expect_err("fact count should fail preflight");
    assert_eq!(too_many.code(), Code::ResourceLimitExceeded);
    assert!(too_many.message().contains("facts"));
}

#[test]
fn engine_check_rejects_fact_and_total_input_bytes() {
    let mut limits = Limits::default();
    limits.run.max_fact_bytes = 1;
    let fact_limits = engine(&limits);
    let fact_error = fact_limits
        .check(Fact::new("order", "id", json!({"value": 1})))
        .expect_err("fact bytes should fail preflight");
    assert_eq!(fact_error.code(), Code::ResourceLimitExceeded);
    assert!(fact_error.message().contains("fact bytes"));

    let mut limits = Limits::default();
    limits.run.max_input_bytes = 20;
    limits.run.max_fact_bytes = 100;
    let total_limits = engine(&limits);
    let total_error = total_limits
        .check(vec![
            Fact::new("order", "one", json!({"value": 1})),
            Fact::new("order", "two", json!({"value": 2})),
        ])
        .expect_err("total input bytes should fail preflight");
    assert_eq!(total_error.code(), Code::ResourceLimitExceeded);
    assert!(total_error.message().contains("input bytes"));
}

#[test]
fn borrowed_checks_preserve_the_first_error_for_competing_failures() {
    let mut limits = Limits::default();
    limits.run.max_input_bytes = 1;
    limits.run.max_fact_bytes = 1;
    let valid = || Fact::new("order", "one", json!({}));
    let invalid = || Fact::new("order", "", json!(null));
    let mut counted = limits;
    counted.run.max_facts = 1;
    for (config, facts, code, path) in [
        (
            counted,
            vec![invalid(), valid()],
            Code::ResourceLimitExceeded,
            "facts[1]",
        ),
        (
            limits,
            vec![valid(), invalid()],
            Code::InvalidFact,
            "facts[1].id",
        ),
        (
            limits,
            vec![valid(), valid()],
            Code::DuplicateFactId,
            "facts[1].id",
        ),
        (
            limits,
            vec![valid(), Fact::new("order", "one", json!(null))],
            Code::InvalidFact,
            "facts[1].data",
        ),
        (limits, vec![valid()], Code::ResourceLimitExceeded, "facts"),
        (limits, vec![], Code::ResourceLimitExceeded, "facts"),
    ] {
        let engine = engine(&config);
        let error = engine.check(facts.as_slice()).expect_err("invalid group");
        assert_eq!(error.code(), code);
        assert_eq!(error.path(), Some(path));
        assert_eq!(engine.check(&facts).unwrap_err().info(), error.info());
        assert_eq!(
            engine.check_batch([&facts]).next(),
            Some(Err(error.clone()))
        );
        assert_eq!(engine.check(facts.clone()).unwrap_err(), error);
        assert_eq!(engine.execute(facts).unwrap_err(), error);
    }
}

#[test]
fn borrowed_checks_leave_inputs_available_for_fresh_validation() {
    let engine = engine(&Limits::default());
    let mut fact = Fact::new("order", "one", json!({}));
    engine.check(&fact).expect("valid fact");
    fact.id.clear();
    let error = engine.check(&fact).unwrap_err();
    assert_eq!(error.path(), Some("facts[0].id"));
    assert_eq!(engine.execute(fact).unwrap_err(), error);

    let mut facts = vec![Fact::new("order", "", json!({}))];
    assert!(engine.check(&facts).is_err());
    facts[0].id = "repaired".into();
    assert_eq!(engine.execute(facts).unwrap().matched.len(), 1);
}
