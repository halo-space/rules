use std::collections::HashSet;

use crate::Limits;
use crate::model::compiled::{Lookup, Predicate};

use crate::compiler::condition::parse_condition;

#[test]
fn classifies_first_pattern_condition_as_alpha() {
    let condition = parse_condition(
        Some("order.amount >= 5000"),
        "order",
        &HashSet::new(),
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile");

    let condition = condition.expect("condition should exist");
    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Alpha(_)]
    ));
    assert_eq!(condition.lookups.len(), 0);
}

#[test]
fn classifies_current_binding_condition_as_alpha() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(
        Some("order.amount >= 5000"),
        "order",
        &exposed,
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile");

    let condition = condition.expect("condition should exist");
    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Alpha(_)]
    ));
    assert_eq!(condition.lookups.len(), 0);
}

#[test]
fn classifies_constant_condition_as_alpha() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(Some("true"), "order", &exposed, "rule", &Limits::default())
        .expect("condition should compile");

    let condition = condition.expect("condition should exist");
    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Alpha(_)]
    ));
    assert_eq!(condition.lookups.len(), 0);
}

#[test]
fn classifies_previous_binding_condition_as_join() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(
        Some("order.userId == user.id && order.amount >= 5000"),
        "order",
        &exposed,
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile");

    let condition = condition.expect("condition should exist");
    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Join(_), Predicate::Alpha(_)]
    ));
    assert_eq!(
        condition.lookups,
        vec![Lookup {
            current: vec!["userId".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["id".to_owned()],
        }]
    );
}

#[test]
fn normalizes_reversed_equality_lookup() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(
        Some("user.id == order.userId"),
        "order",
        &exposed,
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile")
    .expect("condition should exist");

    assert_eq!(
        condition.lookups,
        vec![Lookup {
            current: vec!["userId".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["id".to_owned()],
        }]
    );
}

#[test]
fn extracts_leading_composite_equality_lookups_in_source_order() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(
        Some("order.tenant == user.tenant && user.key == order.userKey"),
        "order",
        &exposed,
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile")
    .expect("condition should exist");

    assert_eq!(
        condition.lookups,
        vec![
            Lookup {
                current: vec!["tenant".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["tenant".to_owned()],
            },
            Lookup {
                current: vec!["userKey".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["key".to_owned()],
            },
        ]
    );
    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Join(_), Predicate::Join(_)]
    ));
}

#[test]
fn lookup_extraction_stops_at_first_non_indexable_predicate() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(
        Some(
            "order.tenant == user.tenant && order.amount >= user.minimum && \
                 order.userKey == user.key",
        ),
        "order",
        &exposed,
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile")
    .expect("condition should exist");

    assert_eq!(
        condition.lookups,
        vec![Lookup {
            current: vec!["tenant".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["tenant".to_owned()],
        }]
    );
    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Join(_), Predicate::Join(_), Predicate::Join(_)]
    ));
}

#[test]
fn keeps_nested_disjunction_as_one_alpha_predicate() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(
        Some("order.userId == user.id && (order.vip || order.manual)"),
        "order",
        &exposed,
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile")
    .expect("condition should exist");

    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Join(_), Predicate::Alpha(_)]
    ));
}

#[test]
fn does_not_extract_lookup_after_an_alpha_predicate() {
    let exposed = HashSet::from(["user"]);

    let condition = parse_condition(
        Some("order.active == true && order.userId == user.id"),
        "order",
        &exposed,
        "rule",
        &Limits::default(),
    )
    .expect("condition should compile")
    .expect("condition should exist");

    assert!(matches!(
        condition.predicates.as_slice(),
        [Predicate::Alpha(_), Predicate::Join(_)]
    ));
    assert_eq!(condition.lookups.len(), 0);
}

#[test]
fn only_identical_oriented_pairs_share_a_lookup() {
    let condition = parse_condition(
        Some(
            "b.k == a.k && b.g == a.g && a.k == b.k && b.k == t.k && b.k == a.g && \
              b.g == a.k && b.k == a.k && b.x > 0 && b.last == a.last",
        ),
        "b",
        &HashSet::from(["a", "t"]),
        "rule",
        &Limits::default(),
    )
    .expect("valid equalities")
    .expect("condition");
    let columns: Vec<_> = condition
        .lookups
        .iter()
        .map(|lookup| {
            (
                lookup.current[0].as_str(),
                lookup.binding.as_str(),
                lookup.previous[0].as_str(),
            )
        })
        .collect();
    assert_eq!(
        columns,
        [
            ("k", "a", "k"),
            ("g", "a", "g"),
            ("k", "t", "k"),
            ("k", "a", "g"),
            ("g", "a", "k"),
        ]
    );
    assert_eq!(condition.predicates.len(), 9);
}
