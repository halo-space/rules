use std::sync::{Arc, Mutex};

use rules::{
    Cache, Compiler, Error, Fact, Limits,
    error::{Code, Phase},
};
use serde_json::{Value, json};

use super::{order, source};

mod defaults;

fn limits(bytes: usize) -> Limits {
    let mut limits = Limits::default();
    limits.run.max_pending_bytes = bytes;
    limits
}

fn limit(error: &Error, resource: &str, path: &str) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    let location = error.location().unwrap();
    assert_eq!(
        (location.phase(), location.path()),
        (Phase::Limit, resource)
    );
    assert_eq!(error.path(), Some(path));
}

#[test]
fn frames_release_before_the_next_sibling_or_group() -> Result<(), Error> {
    // Each addition produces one byte. A borrowed literal adds nothing.
    for (condition, bytes) in [
        ("1 + 1 == 2 && 2 + 2 == 4", 1),
        ("(1+1) == ((2+2) - 2)", 2),
        ("list.length([1+1, 2+2, 3+3]) == 3", 2),
        ("list.contains([1+1,2], 2)", 4),
        ("list.contains([[o.amount]], [42])", 4),
        ("[o.id, o.amount] == [o.id, 42]", 3),
        ("!list.contains([1,2], 3+1)", 3),
        ("string.upper('a') == 'A'", 3),
    ] {
        let input = source(condition);
        let engine = Compiler::with_limits(limits(bytes)).compile(&input)?;
        assert_eq!(engine.execute(order())?.stats.hits, 1, "{condition}");
        let err = Compiler::with_limits(limits(bytes - 1))
            .compile(input)?
            .execute(order())
            .unwrap_err();
        limit(&err, "pending bytes", "rules[0].when[0].where");
    }
    Ok(())
}

#[test]
fn references_and_final_operands_need_no_live_charge() -> Result<(), Error> {
    for condition in [
        "o.id == 'a' && o.type == 'order'",
        "string.trim(o.id) == 'a'",
        "3 == list.length([o.amount, o.id, 1+2])",
        "o.amount == (40+2)",
        "true || (1+1 == 2)",
        "false && list.contains([1],1) || true",
    ] {
        let engine = Compiler::with_limits(limits(0)).compile(source(condition))?;
        assert_eq!(engine.execute(order())?.stats.hits, 1, "{condition}");
    }
    Ok(())
}

#[test]
fn calls_stop_at_the_first_unaffordable_operand() -> Result<(), Error> {
    let log = Arc::new(Mutex::new(Vec::new()));
    for (max, expected) in [
        (0, vec![1]),
        (1, vec![1, 2]),
        (2, vec![1, 2, 3, 4, 5]),
        (9, vec![1, 2, 3, 4, 5]),
    ] {
        let mut compiler = Compiler::with_limits(limits(max));
        let calls = log.clone();
        compiler.register("tap", 1, move |args| {
            calls.lock().unwrap().push(args[0].as_u64().unwrap());
            Ok(args[0].clone())
        })?;
        for (name, marker) in [("inner", 4), ("outer", 5)] {
            let calls = log.clone();
            compiler.register(name, 2, move |args| {
                calls.lock().unwrap().push(marker);
                Ok(Value::Array(args.to_vec()))
            })?;
        }
        let engine = compiler.compile(source("outer(tap(1),inner(tap(2),tap(3))) == [1,[2,3]]"))?;
        let result = engine.execute(order());
        if max == 9 {
            assert_eq!(result?.stats.hits, 1);
        } else {
            // The complete returned array needs 9 bytes as a left operand.
            limit(
                &result.unwrap_err(),
                "pending bytes",
                "rules[0].when[0].where",
            );
        }
        assert_eq!(std::mem::take(&mut *log.lock().unwrap()), expected);
    }
    Ok(())
}

#[test]
fn previous_checks_win_before_suspension() -> Result<(), Error> {
    for (condition, args, values, depth, resource) in [
        ("list.contains([o.amount],1/0)", 6, 32, 4, "argument bytes"),
        ("list.contains([o.amount],1/0)", 7, 32, 4, "pending bytes"),
        ("list.contains([o.amount],1/0)", 8, 3, 4, "value bytes"),
        ("list.contains([[1]],1/0)", 32, 32, 1, "value depth"),
        ("list.contains([[1]],1/0)", 2, 32, 0, "argument bytes"),
        ("[1 / 0] == [1]", 32, 1, 4, "value bytes"),
    ] {
        let mut config = limits(0);
        config.run.max_args_bytes = args;
        config.run.max_value_bytes = values;
        config.run.max_value_depth = depth;
        let err = Compiler::with_limits(config)
            .compile(source(condition))?
            .execute(order())
            .unwrap_err();
        limit(&err, resource, "rules[0].when[0].where");
    }
    Ok(())
}

#[test]
fn compile_and_run_use_separate_limits_on_a_shared_cache() -> Result<(), Error> {
    let cache = Cache::new(4)?;
    let input = json!({"schemaVersion":"1.0","id":"s","payloads":[
        {"name":"x","value":"a"},{"name":"p","expression":"list.contains([x],x)"}],
        "rules":[{"id":"r","when":[{"type":"order","as":"o","where":"p && list.contains([o.id],o.id)"}],"then":[]}]});
    let build = |compile, run| {
        let mut config = limits(run);
        config.compile.max_pending_bytes = compile;
        Compiler::with_limits(config).compile_cached(input.clone(), &cache)
    };
    assert_eq!(build(2, 2)?.execute(order())?.stats.hits, 1);
    let err = build(2, 1)?.execute(order()).unwrap_err();
    limit(&err, "pending bytes", "rules[0].when[0].where");
    assert_eq!(cache.len(), 1);
    limit(
        &build(1, 2).unwrap_err(),
        "pending bytes",
        "payloads[1].expression",
    );
    assert_eq!(cache.len(), 1);
    Ok(())
}

#[test]
fn nested_variables_keep_the_innermost_path_and_reset_between_items() -> Result<(), Error> {
    let mut vars = vec![json!({"name":"v0","expression":"true"})];
    for i in 1..48 {
        vars.push(
            json!({"name":format!("v{i}"),"expression":format!("list.contains([o.text],v{})",i-1)}),
        );
    }
    let def = json!({"schemaVersion":"1.0","id":"s","rules":[{
        "id":"r","vars":vars,
        "when":[{"type":"order","as":"o","where":"o.id == 'skip' || exists(v47)"}],"then":[]
    }]});
    let input = || Fact::new("order", "a", json!({"text":"field"}));
    let exact = Compiler::with_limits(limits(94)).compile(def.clone())?;
    let error = exact.execute(input()).unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.path(), Some("rules[0].vars[1].expression"));
    assert!(
        error
            .message()
            .contains("cannot compare string and boolean")
    );
    let tight = Compiler::with_limits(limits(91)).compile(def)?;
    let mut batch = tight.batch([input(), Fact::new("order", "skip", json!({})), input()]);
    let first = batch.next().unwrap().unwrap_err();
    limit(&first, "pending bytes", "rules[0].vars[2].expression");
    assert_eq!(batch.next().unwrap()?.stats.hits, 1);
    assert_eq!(batch.next().unwrap().unwrap_err(), first);
    assert_eq!(*tight.explain(input()).unwrap_err().error, first);
    Ok(())
}

#[test]
fn live_bytes_include_escaped_owned_text_and_array_framing() -> Result<(), Error> {
    let text = "雪\n\"\\";
    let bytes = serde_json::to_vec(&[text]).unwrap().len();
    let fact = || Fact::new("order", "a", json!({"note":text}));
    let input = source("list.contains([string.upper(o.note)], o.note)");
    assert_eq!(
        Compiler::with_limits(limits(bytes))
            .compile(&input)?
            .execute(fact())?
            .stats
            .hits,
        1
    );
    let error = Compiler::with_limits(limits(bytes - 1))
        .compile(input)?
        .execute(fact())
        .unwrap_err();
    limit(&error, "pending bytes", "rules[0].when[0].where");
    Ok(())
}

#[test]
fn borrowed_text_still_costs_bytes_when_stored() -> Result<(), Error> {
    let mut config = limits(0);
    config.run.max_vars_bytes = 2;
    let input = json!({"schemaVersion":"1.0","id":"s","rules":[{
        "id":"r","vars":[{"name":"id","expression":"string.trim(o.id)"}],
        "when":[{"type":"order","as":"o","where":"id == o.id"}],"then":[]
    }]});
    let error = Compiler::with_limits(config)
        .compile(input)?
        .execute(order())
        .unwrap_err();
    limit(&error, "variable bytes", "rules[0].vars[0].expression");
    Ok(())
}

#[test]
fn action_errors_preserve_the_nested_template_path() -> Result<(), Error> {
    let input = json!({"schemaVersion":"1.0","id":"s","rules":[{
        "id":"r","when":[{"type":"order","as":"o"}],
        "then":[{"type":"invoke","name":"save","args":{"lines":[
            {"ok":"{{string.upper(o.id) == 'A'}}"}]}}]
    }]});
    let error = Compiler::with_limits(limits(2))
        .compile(input)?
        .execute(order())
        .unwrap_err();
    limit(&error, "pending bytes", "rules[0].then[0].args.lines[0].ok");
    assert_eq!(error.rule_id(), Some("r"));
    Ok(())
}
