use rules::{Cache, Compiler, Fact, Limits, error::Code};
use serde_json::json;

#[test]
fn only_equivalent_definitions_share_a_plan() -> Result<(), rules::Error> {
    let cache = Cache::new(6)?;
    let compiler = Compiler::new();
    let input = json!({
        "id":"sale","metadata":{"items":[{"z":"\\\"\n中","a":1.25}]},
        "rules":[{"id":"qty","then":[],"when":[{"as":"o","type":"order","where":"o.qty > 0"}]}],
        "schemaVersion":"1.0"
    });
    let first = compiler.compile_cached(input.clone(), &cache)?;
    let mut canonical = input.clone();
    canonical.sort_all_objects();
    let text = canonical.to_string();
    let bytes = text.len();
    assert_eq!(cache.bytes(), bytes);
    let hit = compiler.compile_cached(format!(" {text}\n"), &cache)?;
    assert!(std::ptr::eq(first.inspect().id, hit.inspect().id));

    let mut other = input.clone();
    other["rules"][0]["when"][0]["where"] = json!("o.qty < 0");
    let different = compiler.compile_cached(other, &cache)?;
    let order = || Fact::new("order", "o", json!({"qty":1}));
    assert_eq!(first.execute(order())?.matched.len(), 1);
    assert!(different.execute(order())?.matched.is_empty());

    let mut limits = Limits::default();
    limits.run.max_visits = 0;
    let limited = Compiler::with_limits(limits).compile_cached(&text, &cache)?;
    assert!(std::ptr::eq(first.inspect().id, limited.inspect().id));
    let error = limited.execute(order()).unwrap_err();
    assert_eq!(error.location().unwrap().path(), "matcher candidate visits");
    assert_eq!(first.execute(order())?.matched.len(), 1);

    limits.compile.max_rules = 0;
    let strict = Compiler::with_limits(limits);
    let error = strict.compile_cached(input.clone(), &cache).unwrap_err();
    assert_eq!(error, strict.compile(input).unwrap_err());
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((cache.len(), cache.bytes()), (2, bytes * 2));
    Ok(())
}

#[test]
fn compact_limits_use_the_first_write_in_input_order() -> Result<(), rules::Error> {
    let input = json!({
        "id":"hot","metadata":{"items":[{"z":"abc\n中","a":"y".repeat(57)}]},
        "rules":[],"schemaVersion":"1.0"
    });
    let mut canonical = input.clone();
    canonical.sort_all_objects();
    let size = canonical.to_string().len();
    let cache = Cache::new(2)?;
    let mut differences = 0;
    for max in 0..size {
        let mut limits = Limits::default();
        limits.compile.max_rule_bytes = max;
        let compiler = Compiler::with_limits(limits);
        let original = compiler.compile(input.clone()).unwrap_err();
        let sorted = compiler.compile(canonical.clone()).unwrap_err();
        differences += usize::from(original != sorted);
        for (source, expected) in [(&input, original), (&canonical, sorted)] {
            let error = compiler.compile_cached(source.clone(), &cache).unwrap_err();
            assert_eq!(error, expected);
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.location().unwrap().path(), "rule bytes");
        }
    }
    assert_eq!(differences > 0, cfg!(feature = "ordered"));
    assert!(cache.is_empty());
    let mut limits = Limits::default();
    limits.compile.max_rule_bytes = size;
    let compiler = Compiler::with_limits(limits);
    compiler.compile_cached(input, &cache)?;
    compiler.compile_cached(canonical, &cache)?;
    assert_eq!((cache.len(), cache.bytes()), (1, size));
    Ok(())
}
