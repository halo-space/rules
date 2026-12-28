use std::collections::HashSet;
use std::rc::Rc;

use super::{Batch, Indices, Layout};

#[test]
fn shared_bases_keep_each_suffix_and_restart_on_early_changes() {
    let first = Indices::new(&[1, 2, 3, 4], None);
    let second = Indices::new(&[1, 2, 5, 6], Some(&first));
    let third = Indices::new(&[1, 2, 3, 7], Some(&second));
    let changed = Indices::new(&[8, 2, 3, 7], Some(&third));
    let base = |row: &Indices| match row {
        Indices::Wide { base, .. } => Rc::clone(base),
        _ => panic!("expected a wide row"),
    };
    assert!(Rc::ptr_eq(&base(&first), &base(&second)));
    assert!(Rc::ptr_eq(&base(&first), &base(&third)));
    assert!(!Rc::ptr_eq(&base(&third), &base(&changed)));
    drop(first);
    assert_eq!(second.parts(), (&[1, 2][..], &[5, 6][..]));
    assert_eq!(third.parts(), (&[1, 2, 3][..], &[7][..]));
    assert_eq!(changed.parts(), (&[8, 2, 3, 7][..], &[][..]));
}

#[test]
fn identity_uses_names_and_input_indices_across_layouts() {
    let left = Layout::new(["z", "b", "a"].into_iter());
    let right = Layout::new(["a", "z", "b"].into_iter());
    let renamed = Layout::new(["a", "z", "x"].into_iter());
    let mut batch = Batch::new();
    let first = batch
        .capture(&left, [("b", 1), ("a", 0), ("z", 1)].into_iter(), None)
        .unwrap();
    let second = batch
        .capture(
            &left,
            [("a", 4), ("z", 1), ("b", 1)].into_iter(),
            Some(&first),
        )
        .unwrap();
    let other = batch
        .capture(
            &right,
            [("b", 1), ("z", 1), ("a", 4)].into_iter(),
            Some(&second),
        )
        .unwrap();
    let changed = batch
        .capture(&renamed, [("x", 1), ("z", 1), ("a", 4)].into_iter(), None)
        .unwrap();
    assert_eq!(
        serde_json::to_string(&second).unwrap(),
        r#"{"a":4,"b":1,"z":1}"#
    );
    let rows = HashSet::from([second]);
    assert!(rows.contains(&other));
    assert!(!rows.contains(&first));
    assert!(!rows.contains(&changed));
}

#[test]
fn missing_or_duplicate_slots_never_reuse_an_earlier_index() {
    let layout = Layout::new(["a", "b"].into_iter());
    let mut batch = Batch::new();
    let first = batch
        .capture(&layout, [("a", 1), ("b", 2)].into_iter(), None)
        .unwrap();
    for pairs in [
        vec![("a", 0)],
        vec![("a", 0), ("a", 1)],
        vec![("b", 0), ("c", 1)],
    ] {
        assert!(
            batch
                .capture(&layout, pairs.into_iter(), Some(&first))
                .is_err()
        );
    }
}
