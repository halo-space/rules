use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{Compiler, Error, Fact, Limits};
use serde_json::json;

#[test]
fn preparation_and_each_batch_item_get_fresh_counters() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let mut compiler = Compiler::with_limits(Limits {
        max_calls: 1,
        max_call_bytes: 2,
        max_args_bytes: 4,
        ..Limits::default()
    });
    compiler.register("copy", 1, move |args| {
        seen.fetch_add(1, Ordering::Relaxed);
        Ok(args[0].clone())
    })?;
    let engine = compiler.compile_value(json!({"schemaVersion":"1.0","id":"phases",
        "payloads":[{"name":"min","expression":"copy(10)"},
                    {"name":"flag","expression":"true || copy(1) == 1"}],
        "rules":[{"id":"check","vars":[{"name":"n","expression":"copy(o.amount)"}],
            "when":[{"type":"order","as":"o","where":"flag && (o.skip || (n >= min && n == o.amount))"}],"then":[]}]
    }))?;
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let fact = |id, skip| Fact::new("order", id, json!({"skip":skip,"amount":12}));
    let mut items = engine.batch([
        vec![fact("a", true)],
        vec![fact("b", false), fact("c", false)],
        vec![fact("d", false)],
    ]);
    assert_eq!(items.next().expect("short circuit")?.matched.len(), 1);
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let err = items
        .next()
        .expect("two facts")
        .expect_err("second callback denied");
    assert_eq!(err.location().expect("limit").path(), "function calls");
    assert_eq!(err.path(), Some("rules[0].vars[0].expression"));
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    assert_eq!(items.next().expect("fresh item")?.matched.len(), 1);
    assert_eq!(calls.load(Ordering::Relaxed), 3);
    Ok(())
}

#[test]
fn payload_storage_and_intermediate_values_use_different_caps() -> Result<(), Error> {
    let input = json!({"schemaVersion":"1.0","id":"values",
        "payloads":[{"name":"list","expression":"[10,20]"}],
        "rules":[{"id":"check","when":[{"type":"order","as":"o","where":"list.length(list) == 2"}],"then":[]}]
    });
    let compile = |max_payload_bytes, max_value_bytes| {
        Compiler::with_limits(Limits {
            max_payload_bytes,
            max_value_bytes,
            ..Limits::default()
        })
        .compile_value(input.clone())
    };
    let err = compile(6, 7).expect_err("seven payload bytes");
    assert_eq!(
        err.location().expect("payload limit").path(),
        "payload bytes"
    );
    let fact = || Fact::new("order", "a", json!({}));
    let err = compile(7, 6)?
        .execute(fact())
        .expect_err("seven runtime bytes");
    assert_eq!(err.location().expect("value limit").path(), "value bytes");
    assert_eq!(compile(7, 7)?.execute(fact())?.matched.len(), 1);
    Ok(())
}
