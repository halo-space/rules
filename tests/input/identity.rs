use rules::{
    Compiler, Engine, Fact, Limits,
    error::{Code, Phase},
    observer::Collector,
};
use serde_json::{Value, json};

fn engine(count: usize, bytes: usize) -> Engine {
    let mut limits = Limits::default();
    limits.run.max_facts = count;
    limits.run.max_input_bytes = bytes;
    Compiler::with_limits(limits)
        .compile(super::rule("true"))
        .expect("valid rule")
}

#[test]
fn each_label_is_bounded_before_formatting() {
    let engine = engine(2, 1);
    for exact in [
        "x".repeat(64),
        "密".repeat(21) + "x",
        "🙂".repeat(16),
        "\0".repeat(64),
    ] {
        assert_eq!(exact.len(), 64);
        let long = format!("{exact}x");
        for (id, label) in [(&exact, exact.as_str()), (&long, "<omitted>")] {
            let bad = Fact::new("item", id, Value::Null);
            let error = engine.check(&bad).unwrap_err();
            assert_eq!(error.code(), Code::InvalidFact);
            assert_eq!(error.path(), Some("facts[0].data"));
            assert_eq!(
                error.message(),
                format!("fact `{label}` data must be a JSON object, found null")
            );
            for (kind, shown) in [(&exact, exact.as_str()), (&long, "<omitted>")] {
                let fact = Fact::new(kind, id, json!({}));
                let error = engine.check(&[fact.clone(), fact]).unwrap_err();
                assert_eq!(error.code(), Code::DuplicateFactId);
                assert_eq!(error.path(), Some("facts[1].id"));
                assert_eq!(
                    error.message(),
                    format!("duplicate fact identity: {shown}:{label}")
                );
            }
        }
    }
}

#[test]
fn shape_and_identity_still_precede_bytes_but_follow_count() {
    let id = "private".repeat(32_768);
    let make = |data| Fact::new("item", &id, data);
    let first = make(json!({}));
    let invalid = vec![first.clone(), make(json!([]))];
    let duplicate = vec![first.clone(), first];
    let count = engine(1, 1).check(&invalid).unwrap_err();
    assert_eq!(count.code(), Code::ResourceLimitExceeded);
    assert_eq!(count.path(), Some("facts[1]"));
    assert_eq!(count.location().unwrap().path(), "facts");

    let engine = engine(2, 1);
    let mut events = Collector::new();
    let mut checks = engine.check_batch([&invalid, &duplicate]);
    for (facts, code, path) in [
        (&invalid, Code::InvalidFact, "facts[1].data"),
        (&duplicate, Code::DuplicateFactId, "facts[1].id"),
    ] {
        let error = engine.check(facts.as_slice()).unwrap_err();
        assert_eq!(error.code(), code);
        assert_eq!(error.path(), Some(path));
        assert_eq!(error.location().unwrap().phase(), Phase::Fact);
        assert!(!error.message().contains("private"));
        assert!(serde_json::to_vec(&error.info()).unwrap().len() < 256);
        assert_eq!(checks.next().unwrap().unwrap_err(), error);
        assert_eq!(engine.check(facts.clone()).unwrap_err(), error);
        assert_eq!(
            engine
                .execute_with_observer(facts.clone(), &mut events)
                .unwrap_err(),
            error
        );
        let failure = engine.explain(facts.clone()).unwrap_err();
        assert_eq!(*failure.error, error);
        assert_eq!(failure.steps, []);
    }
    assert_eq!(events.events(), []);
}

#[test]
fn full_identities_determine_duplicates_matching_and_input_bytes() {
    let prefix = "p".repeat(128);
    let facts = vec![
        Fact::new("item", format!("{prefix}a"), json!({})),
        Fact::new("item", format!("{prefix}b"), json!({})),
        Fact::new(format!("{prefix}a"), "id", json!({})),
        Fact::new(format!("{prefix}b"), "id", json!({})),
    ];
    let bytes = serde_json::to_vec(&facts).unwrap().len();
    let result = engine(4, bytes).execute(facts.clone()).unwrap();
    assert_eq!(result.facts, facts);
    assert_eq!(result.matched.len(), 2);
    for (hit, fact) in result.matched.iter().zip(&facts) {
        assert_eq!(hit.bindings["i"].id, fact.id);
    }
    let error = engine(4, bytes - 1).check(&facts).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), "input bytes");
    assert_eq!(error.path(), Some("facts[3]"));
}
