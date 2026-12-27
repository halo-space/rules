use serde_json::json;

use super::{Fact, Lookup, Source, Table};
use crate::runtime::memory::Memory;
use crate::{expression::Budget, limits::Run};

#[test]
fn collisions_keep_exact_buckets_and_order() {
    let memory = Memory::new(vec![
        Fact::new("b", "x", json!({"group":"one", "key":1})),
        Fact::new("b", "y", json!({"group":"one", "key":2})),
        Fact::new("b", "z", json!({"group":"one", "key":1.0})),
        Fact::new("a", "miss", json!({"group":"two", "key":1})),
    ]);
    let handles = memory.candidate_handles("b");
    let fact = |i: usize| memory.fact(handles[i]).expect("candidate");
    let fields = ["group", "key"].map(|name| Lookup {
        current: vec![name.to_owned()],
        binding: "a".into(),
        previous: vec![name.to_owned()],
    });
    let bounds = Budget::run(&Run::default()).values;
    let mut table = Table::new(&fields, fact(0), handles[0], bounds).expect("valid index");
    // Force every build and probe through the first bucket's hash.
    let hash = table.buckets.iter().next().expect("first bucket").hash;
    table.push(hash, fact(1), handles[1]);
    table.push(hash, fact(2), handles[2]);
    let find = |prefix| table.select(hash, Source::Prefix(&[prefix, prefix]));
    assert_eq!(find(fact(0)), [handles[0], handles[2]]);
    assert_eq!(find(fact(1)), [handles[1]]);
    let miss = memory
        .fact(memory.candidate_handles("a")[0])
        .expect("prefix");
    assert_eq!(find(miss), []);
}
