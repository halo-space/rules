use serde_json::json;

use super::{Operand, Slots};
use crate::{Compiler, Error};

#[test]
fn aliases_reuse_storage_without_merging_independent_expressions() -> Result<(), Error> {
    let mut declarations = vec![json!({"name":"v0","expression":"o.list"})];
    for i in 1..1022 {
        declarations.push(json!({"name":format!("v{i}"),"expression":format!("v{}",i-1)}));
    }
    declarations.push(json!({"name":"first","expression":"v1021[0]"}));
    declarations.push(json!({"name":"other","expression":"o.list"}));

    let plan = Compiler::new().plan(
        json!({
            "schemaVersion":"1.0", "id":"slots","rules":[{
                "id":"check","vars":declarations,"when":[{"type":"order","as":"o"}],"then":[]
            }]
        })
        .into(),
    )?;
    let vars = plan.rules()[0].vars.as_deref().unwrap();
    let mut slots = Slots::new(vars, 1024);
    assert_eq!(vars.slots(), 3);
    let source = slots.pending("v0").unwrap();
    assert_eq!(source.index, slots.pending("v1021").unwrap().index);
    assert_ne!(source.index, slots.pending("first").unwrap().index);
    assert_ne!(source.index, slots.pending("other").unwrap().index);
    let stored = source.store(Operand::Owned(json!([1])))?;
    assert!(std::ptr::eq(stored, slots.get("v1021").unwrap().as_ref()));
    assert!(slots.pending("v1021").is_none());
    slots.clear();
    assert!(slots.get("v0").is_none());
    assert!(slots.get("v1021").is_none());
    Ok(())
}

#[test]
fn sparse_and_full_resets_can_alternate() -> Result<(), Error> {
    let declarations = (0..8)
        .map(|i| json!({"name":format!("v{i}"),"expression":"o.qty"}))
        .collect::<Vec<_>>();
    let plan = Compiler::new().plan(
        json!({
            "schemaVersion":"1.0","id":"switch","rules":[{
                "id":"check","vars":declarations,"when":[{"type":"order","as":"o"}],"then":[]
            }]
        })
        .into(),
    )?;
    let vars = plan.rules()[0].vars.as_deref().unwrap();
    let mut slots = Slots::new(vars, 1024);
    for names in [
        &["v2", "v0", "v7"][..],
        &[],
        &["v1", "v5", "v0", "v3", "v6", "v7", "v4", "v2"],
        &["v6"],
        &["v3", "v1"],
    ] {
        assert!(slots.pending("v2").is_some());
        for &name in names {
            let first = slots.pending(name).unwrap();
            let second = slots.pending(name).unwrap();
            let stored = first.store(Operand::Owned(json!([name])))?;
            assert!(std::ptr::eq(
                stored,
                second.store(Operand::Owned(json!(0)))?
            ));
        }
        for &name in names {
            assert_eq!(slots.get(name).map(AsRef::as_ref), Some(&json!([name])));
        }
        slots.clear();
        for i in 0..8 {
            assert!(slots.get(&format!("v{i}")).is_none());
        }
        assert_eq!(slots.bytes.get().used(), 0);
    }
    Ok(())
}

#[test]
fn failed_store_does_not_publish_or_change_the_charge() -> Result<(), Error> {
    let plan = Compiler::new().plan(
        json!({
            "schemaVersion":"1.0","id":"store","rules":[{
                "id":"check","vars":[{"name":"a","expression":"0"},{"name":"b","expression":"1"}],
                "when":[{"type":"order","as":"o"}],"then":[]
            }]
        })
        .into(),
    )?;
    let vars = plan.rules()[0].vars.as_deref().unwrap();
    let slots = Slots::new(vars, 2);
    let first = slots.pending("a").unwrap();
    let repeat = slots.pending("a").unwrap();
    first.store(Operand::Owned(json!(0)))?;
    assert_eq!(repeat.store(Operand::Local(&json!(999)))?, &json!(0));
    let local = json!("large");
    assert!(
        slots
            .pending("b")
            .unwrap()
            .store(Operand::Local(&local))
            .is_err()
    );
    assert!(slots.get("b").is_none());
    assert_eq!(slots.get("a").map(AsRef::as_ref), Some(&json!(0)));
    assert_eq!(slots.bytes.get().used(), 1);
    slots
        .pending("b")
        .unwrap()
        .store(Operand::Owned(json!(1)))?;
    assert_eq!(slots.get("b").map(AsRef::as_ref), Some(&json!(1)));
    assert_eq!(slots.bytes.get().used(), 2);
    Ok(())
}
