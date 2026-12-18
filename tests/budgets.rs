use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{Cache, Collector, Compiler, Engine, Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

fn source(condition: &str, vars: &[Value]) -> String {
    json!({"schemaVersion":"1.0","id":"limits","rules":[{
        "id":"check","vars":vars,"when":[{"type":"item","as":"i","where":condition}],"then":[]
    }]})
    .to_string()
}

fn item() -> Fact {
    Fact::new("item", "a", json!({"n":1,"list":[[1]]}))
}

fn limit(error: &Error, name: &str) {
    assert_eq!(error.code(), &Code::ResourceLimitExceeded);
    assert_eq!(error.location().expect("budget location").path(), name);
}

#[test]
fn input_counts_identity_array_framing_and_data_before_start() -> Result<(), Error> {
    let facts = vec![item(), Fact::new("item", "引号\"\n", json!({}))];
    let bytes = serde_json::to_vec(&facts).unwrap().len();
    let build = |max_input_bytes| {
        Engine::from_json_with_limits(
            source("true", &[]),
            Limits {
                max_input_bytes,
                ..Limits::default()
            },
        )
    };
    build(bytes)?.execute(facts.clone())?;
    let mut observer = Collector::new();
    let error = build(bytes - 1)?
        .execute_with_observer(facts, &mut observer)
        .expect_err("combined input");
    limit(&error, "input bytes");
    assert_eq!(error.path(), Some("facts[1]"));
    assert_eq!(observer.events(), []);
    build(2)?.execute(Vec::<Fact>::new())?;
    limit(
        &build(1)?.execute(Vec::<Fact>::new()).unwrap_err(),
        "input bytes",
    );
    Ok(())
}

#[test]
fn intermediate_values_check_bytes_depth_and_short_circuit() -> Result<(), Error> {
    let mut vars = vec![json!({"name":"v0","expression":"i.n"})];
    for i in 1..=11 {
        let prev = i - 1;
        vars.push(json!({"name":format!("v{i}"),"expression":format!("[v{prev},v{prev}]")}));
    }
    let run = |condition, max_value_bytes, max_value_depth| {
        Engine::from_json_with_limits(
            source(condition, &vars),
            Limits {
                max_value_bytes,
                max_value_depth,
                max_decision_bytes: 512,
                ..Limits::default()
            },
        )?
        .execute(item())
    };
    let cond = "list.length(v11) == 2";
    run(cond, 8189, 11)?;
    let error = run(cond, 8188, 11).expect_err("one byte over");
    limit(&error, "value bytes");
    assert_eq!(error.path(), Some("rules[0].vars[11].expression"));
    limit(&run(cond, 8189, 10).unwrap_err(), "value depth");
    limit(
        &run("list.length(i.list) == 1", 100, 1).unwrap_err(),
        "value depth",
    );
    run("true || list.length(v11) == 2", 4, 0)?;
    run("i.n == 1", 4, 0)?;
    Ok(())
}

#[test]
fn calls_check_encoded_arguments_before_host_code() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let bytes = serde_json::to_vec(&json!(["界", 1])).unwrap().len();
    let build = |max_args_bytes| -> Result<Compiler, Error> {
        let calls = calls.clone();
        let mut compiler = Compiler::with_limits(Limits {
            max_args_bytes,
            max_call_bytes: 4,
            ..Limits::default()
        });
        compiler.register("verify", 2, move |_| {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(json!(true))
        })?;
        Ok(compiler)
    };
    let input = source("verify('界', i.n)", &[]);
    build(bytes)?.compile(&input)?.execute(item())?;
    let error = build(bytes - 1)?
        .compile(&input)?
        .execute(item())
        .unwrap_err();
    limit(&error, "argument bytes");
    let input=json!({"schemaVersion":"1.0","id":"args","rules":[],"payloads":[{"name":"check","expression":"verify('界',1)"}]}).to_string();
    limit(
        &build(bytes - 1)?.compile(&input).unwrap_err(),
        "argument bytes",
    );
    assert_eq!(calls.load(Ordering::Relaxed), 1);

    let cache = Cache::new(2)?;
    let input = input.replace("verify('界',1)", "list.length([1,2])");
    let cached = |max_args_bytes| {
        Engine::from_json_cached_with_limits(
            &input,
            &cache,
            Limits {
                max_args_bytes,
                ..Limits::default()
            },
        )
    };
    cached(7)?;
    limit(&cached(6).unwrap_err(), "argument bytes");
    Ok(())
}

#[test]
fn template_overflow_stops_before_later_calls() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let observe = calls.clone();
    let mut compiler = Compiler::with_limits(Limits {
        max_decision_bytes: 300,
        ..Limits::default()
    });
    compiler.register("later", 0, move |_| {
        observe.fetch_add(1, Ordering::Relaxed);
        Ok(json!(0))
    })?;
    for template in [
        json!({"a":"{{i.text}}:{{i.text}}:{{later()}}"}),
        json!({"a":[{"b":"{{i.text}}"},"{{i.text}}","{{later()}}"]}),
        json!({"a":"body={{i.data}}:{{later()}}"}),
    ] {
        for action in [
            json!({"type":"event","event":"notify","payload":template}),
            json!({"type":"invoke","name":"notify","args":template}),
        ] {
            let input = json!({"schemaVersion":"1.0","id":"template","rules":[{
                "id":"emit","when":[{"type":"item","as":"i"}],"then":[action]
            }]});
            let err = compiler
                .compile(input.to_string())?
                .execute(Fact::new("item", "x", json!({"text":"界\"\n".repeat(24)})))
                .unwrap_err();
            limit(&err, "decision bytes");
            let field = if action["type"] == "event" {
                "payload"
            } else {
                "args"
            };
            let prefix = format!("rules[0].then[0].{field}.a");
            assert!(
                err.path().is_some_and(|path| path.starts_with(&prefix)),
                "{err}"
            );
            assert_eq!(calls.load(Ordering::Relaxed), 0);
        }
    }
    Ok(())
}

#[test]
fn empty_calls_and_return_values_have_independent_bounds() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let run = |max_args_bytes, max_value_bytes, max_value_depth| {
        let calls = calls.clone();
        let mut compiler = Compiler::with_limits(Limits {
            max_args_bytes,
            max_value_bytes,
            max_value_depth,
            ..Limits::default()
        });
        compiler.register("values", 0, move |_| {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(json!([[10]]))
        })?;
        compiler
            .compile(source("values() == [[10]]", &[]))?
            .execute(item())
    };
    limit(&run(1, 6, 2).unwrap_err(), "argument bytes");
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    limit(&run(2, 5, 2).unwrap_err(), "value bytes");
    limit(&run(2, 6, 1).unwrap_err(), "value depth");
    assert_eq!(run(2, 6, 2)?.matched.len(), 1);
    assert_eq!(calls.load(Ordering::Relaxed), 3);
    Ok(())
}
