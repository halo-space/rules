use std::borrow::Cow;

use serde_json::json;

use super::Values;

#[test]
fn a_lone_source_needs_no_table() {
    let mut values = Values::default();
    for index in [1023, 0, 999] {
        assert!(values.get(index).is_none());
        assert!(!values.clear());
        let stored = values.insert(index, Cow::Owned(json!(index)), 1024);
        assert_eq!(stored, &json!(index));
        assert!(values.get((index + 1) % 1024).is_none());
        assert!(values.sparse.get().is_none());
        assert!(values.dense.get().is_none());
        assert!(values.clear());
    }
}

#[test]
fn earlier_results_stay_borrowable_as_tables_fill() {
    let mut values = Values::default();
    let first = values.insert(1023, Cow::Owned(json!(["first"])), 1024);
    let second = values.insert(77, Cow::Owned(json!(["second"])), 1024);
    for index in [55, 800, 12, 901, 4, 1000] {
        values.insert(index, Cow::Owned(json!(index)), 1024);
    }
    assert!(values.dense.get().is_none());
    values.insert(0, Cow::Owned(json!(0)), 1024);
    assert!(values.dense.get().is_some());
    assert!(std::ptr::eq(first, values.get(1023).unwrap().as_ref()));
    assert!(std::ptr::eq(second, values.get(77).unwrap().as_ref()));
    assert_eq!(first[0], "first");
    assert_eq!(second[0], "second");
    assert!(values.clear());
    assert!((0..1024).all(|i| values.get(i).is_none()));
}

#[test]
fn changing_read_sets_reuse_storage_without_reusing_results() {
    for count in [2, 8, 9, 10, 32, 1024] {
        let mut values = Values::default();
        for (round, reads) in [count, 1, 0, 8, 2, 9, count - 1, count]
            .into_iter()
            .enumerate()
        {
            for i in 0..reads.min(count) {
                let index = (i + round) % count;
                assert!(values.get(index).is_none());
                values.insert(index, Cow::Owned(json!(round)), count);
            }
            for i in 0..count {
                let index = (i + round) % count;
                let expected = (i < reads).then(|| json!(round));
                assert_eq!(values.get(index).map(AsRef::as_ref), expected.as_ref());
            }
            assert_eq!(values.clear(), reads > 0);
        }
    }
}

#[test]
fn rejected_writes_do_not_allocate_or_publish_a_result() -> Result<(), crate::Error> {
    use super::super::{Operand, Slots};
    use crate::Compiler;

    let vars = (0..12)
        .map(|i| json!({"name":format!("v{i}"),"expression":"1"}))
        .collect::<Vec<_>>();
    let plan = Compiler::new().plan(
        json!({
            "schemaVersion":"1.0","id":"charge","rules":[{
                "id":"check","vars":vars,"when":[{"type":"row","as":"r"}],"then":[]
            }]
        })
        .into(),
    )?;
    let vars = plan.rules()[0].vars.as_deref().unwrap();
    for limit in [0, 1, 8] {
        let slots = Slots::new(vars, limit);
        for i in 0..limit {
            slots
                .pending(&format!("v{i}"))
                .unwrap()
                .store(Operand::Owned(json!(1)))?;
        }
        let error = slots
            .pending("v11")
            .unwrap()
            .store(Operand::Owned(json!(1)))
            .unwrap_err();
        assert_eq!(error.code(), crate::error::Code::ResourceLimitExceeded);
        assert_eq!(slots.bytes.get().used(), limit);
        assert!(slots.get("v11").is_none());
        assert_eq!(slots.values.first.get().is_some(), limit > 0);
        assert_eq!(slots.values.sparse.get().is_some(), limit > 1);
        assert!(slots.values.dense.get().is_none());
    }
    Ok(())
}
