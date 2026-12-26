use std::borrow::Cow;

use serde_json::json;

use super::Slots;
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
    let mut slots = Slots::new(vars);
    assert_eq!(slots.values.len(), 3);
    let source = slots.pending("v0").unwrap();
    assert_eq!(source.index, slots.pending("v1021").unwrap().index);
    assert_ne!(source.index, slots.pending("first").unwrap().index);
    assert_ne!(source.index, slots.pending("other").unwrap().index);
    let stored = source.store(Cow::Owned(json!([1])));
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
    let mut slots = Slots::new(vars);
    for names in [
        &["v2", "v0", "v7"][..],
        &[],
        &["v1", "v5", "v0", "v3", "v6", "v7", "v4", "v2"],
        &["v6"],
        &["v3", "v1"],
    ] {
        assert!(slots.pending("v2").is_some());
        assert_eq!(slots.used.get(), 0);
        for &name in names {
            let first = slots.pending(name).unwrap();
            let second = slots.pending(name).unwrap();
            let stored = first.store(Cow::Owned(json!([name])));
            assert!(std::ptr::eq(stored, second.store(Cow::Owned(json!(0)))));
        }
        assert_eq!(slots.used.get(), names.len());
        for &name in names {
            assert_eq!(slots.get(name).map(AsRef::as_ref), Some(&json!([name])));
        }
        slots.clear();
        assert!(slots.values.iter().all(|entry| entry.value.get().is_none()));
    }
    Ok(())
}
