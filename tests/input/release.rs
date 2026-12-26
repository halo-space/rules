use std::cell::Cell;

use rules::{Engine, Fact, error::Code};
use serde_json::{Value, json};

use super::rule;

fn deep() -> Fact {
    let mut data = json!({"keep": true});
    data["list"] = (0..20_000).fold(Value::Null, |next, _| Value::Array(vec![next]));
    Fact::new("item", "deep", data)
}

#[test]
fn rejected_borrow_remains_intact_until_the_owner_drops_it() {
    let engine = Engine::build(rule("true")).unwrap();
    let fact = deep();
    let error = engine.check(&fact).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("facts[0].data"));
    assert_eq!(fact.data["keep"], true);
    assert!(fact.data["list"].is_array());
    assert_eq!(engine.check(&fact).unwrap_err(), error);
}

#[test]
fn unchecked_struct_literal_releases_nested_objects_and_siblings() {
    let mut data = Value::Null;
    for _ in 0..20_000 {
        let mut parent = json!({"left":[], "right":{}});
        parent["next"] = data;
        data = parent;
    }
    drop(Fact {
        fact_type: "item".into(),
        id: "deep".into(),
        data,
    });
}

#[test]
fn first_error_releases_the_unread_tail_without_pulling_it() {
    let engine = Engine::build(rule("true")).unwrap();
    let seen = Cell::new(0);
    let inputs = || {
        vec![Fact::new("item", "", json!({})), deep()]
            .into_iter()
            .inspect(|_| seen.set(seen.get() + 1))
    };

    let error = engine
        .batch(inputs())
        .collect::<Result<Vec<_>, _>>()
        .unwrap_err();
    assert_eq!(seen.get(), 1);
    assert_eq!(error.code(), Code::InvalidFact);
    assert_eq!(error.path(), Some("facts[0].id"));

    seen.set(0);
    let checked = engine.check_batch(inputs()).collect::<Result<(), _>>();
    assert_eq!(seen.get(), 1);
    assert_eq!(checked, Err(error));
}

#[test]
fn dropping_a_batch_only_releases_stored_groups() {
    let engine = Engine::build(rule("true")).unwrap();
    let seen = Cell::new(0);
    let groups = || {
        vec![vec![Fact::new("item", "first", json!({}))], vec![deep()]]
            .into_iter()
            .inspect(|_| seen.set(seen.get() + 1))
    };

    drop(engine.batch(groups()));
    drop(engine.check_batch(groups()));
    assert_eq!(seen.get(), 0);

    let first = engine.batch(groups()).next().unwrap().unwrap();
    assert_eq!(first.facts[0].id, "first");
    assert_eq!(seen.get(), 1);
    seen.set(0);
    engine
        .check_batch(groups())
        .take(1)
        .collect::<Result<(), _>>()
        .unwrap();
    assert_eq!(seen.get(), 1);
}

#[test]
fn malformed_owned_records_release_rejected_and_unread_fields() {
    for key in ["type", "id", "extra"] {
        let mut record = json!({"type":"item","id":"a","data":{}});
        record["data"] = deep().into_parts().2;
        record[key] = deep().into_parts().2;
        let error = Fact::try_from(record).expect_err("malformed shape");
        assert_eq!(error.field(), Some(key));
    }
    let error = Fact::try_from(Value::Array(vec![deep().into_parts().2])).unwrap_err();
    assert_eq!(error.field(), None);
}
