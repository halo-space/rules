use std::collections::BTreeMap;
use std::fmt::Debug;

use flows::{Completion, Emit, Message, Outcome, Registry, Route, Runner, Vars};
use rules::{Command, Engine, Event, Fact, Update, error::Code, json::encode};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn nested(depth: usize) -> Value {
    (0..depth).fold(Value::Null, |next, index| {
        if index % 2 == 0 {
            Value::Array(vec![next])
        } else {
            Value::Object([("key".into(), next)].into_iter().collect())
        }
    })
}

fn object(depth: usize) -> Value {
    let mut data = json!({});
    data["nested"] = nested(depth - 1);
    data
}

fn boundary<T: Serialize + DeserializeOwned + PartialEq + Debug>(record: &T, fits: bool) {
    let bytes = serde_json::to_vec(record).unwrap();
    let encoded = encode(record, bytes.len());
    let decoded = serde_json::from_slice::<T>(&bytes);
    if fits {
        assert_eq!(encoded.unwrap(), bytes);
        assert_eq!(&decoded.unwrap(), record);
    } else {
        let error = encoded.unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.location().unwrap().path(), "JSON depth");
        assert!(decoded.unwrap_err().to_string().contains("recursion limit"));
    }
}

#[test]
fn rules_count_each_container_on_the_deepest_path() {
    let engine = Engine::build(json!({"id":"wire","schemaVersion":"1.0","rules":[]})).unwrap();
    for depth in 124..=127 {
        let input = vec![Fact::new("item", "a", object(depth))];
        engine.check(&input).unwrap();
        boundary(&input[0], depth <= 126);
        boundary(&input, depth <= 125);
        let result = engine.execute(input).unwrap();
        boundary(&result, depth <= 124);
    }
    for depth in [124, 125] {
        let mut result = engine.execute(Fact::new("item", "a", json!({}))).unwrap();
        result.events.push(Event {
            rule_id: "r".into(),
            name: "checked".into(),
            payload: object(depth),
        });
        boundary(&result, depth == 124);
        result.events.clear();
        result.commands.push(Command {
            name: "save".into(),
            args: object(depth),
            rule_id: "r".into(),
            bindings: BTreeMap::new(),
        });
        boundary(&result, depth == 124);
        result.commands.clear();
        result.updates.push(Update {
            fact_type: "item".into(),
            id: "a".into(),
            path: "copy".into(),
            value: nested(depth),
        });
        boundary(&result, depth == 124);
    }
}

#[test]
fn flow_counts_metadata_and_later_completions() {
    let mut registry = Registry::new();
    registry
        .bind("send", ["out"], |_, message| {
            Box::pin(async move {
                let route = Route::new("out")?;
                Ok(Outcome::Emit(vec![
                    Emit::new(route.clone(), Message::new(0)),
                    Emit::new(route, message),
                ]))
            })
        })
        .unwrap();
    let runner = Runner::build(
        json!({"id":"wire","entry":"s","nodes":[{"id":"s","kind":"send"}]}),
        &registry,
    )
    .unwrap();
    for depth in 122..=127 {
        let fields = || BTreeMap::from([("trace".into(), nested(depth))]);
        boundary(&Vars::from(fields()), depth <= 125);
        for (message, extra) in [
            (Message::new(nested(depth)), 0),
            (Message::with_metadata(0, fields()), 1),
        ] {
            runner.check(&message).unwrap();
            boundary(&message, depth + extra <= 126);
            let output = pollster::block_on(runner.run(message)).unwrap();
            let later = &output.completions()[1];
            assert!(matches!(later, Completion::Unhandled { .. }));
            boundary(later, depth + extra <= 125);
            boundary(&output, depth + extra <= 123);
        }
    }
}

#[test]
fn host_wrapper_uses_one_more_level() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Envelope {
        record: Completion,
    }

    for depth in [124, 125] {
        let record = Completion::Complete {
            node: "s".into(),
            message: Message::new(nested(depth)),
        };
        boundary(&record, true);
        boundary(&Envelope { record }, depth == 124);
    }
}
