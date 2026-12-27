use std::collections::BTreeMap;
use std::fmt::Debug;

use flows::{Completion, Message, Output, Registry, Route, Runner, Vars, decision};
use rules::{Decision, Engine, Fact};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

const KEY: &str = "$serde_json::private::Number";

fn business() -> Value {
    let numbers = if cfg!(feature = "precision") {
        let text = format!(
            "[18446744073709551617,-18446744073709551618,0.12345678901234567890123456789,{}]",
            "9".repeat(1024)
        );
        let values: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(values.to_string(), text);
        values
    } else {
        json!([21, -23, 0.125, u64::MAX])
    };
    json!([
        {(KEY):"21"}, {(KEY):"not a number","z":null}, {"first":true,(KEY):["21"]},
        {"nested":[{(KEY):21}, {(KEY):null}]}, numbers
    ])
}

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(record: &T) {
    let wire = serde_json::to_value(record).unwrap();
    let text = serde_json::to_string(record).unwrap();
    assert_eq!(
        rules::json::encode(record, text.len()).unwrap(),
        text.as_bytes()
    );
    let escaped = text.replace('$', r"\u0024");
    assert_ne!(escaped, text);
    for read in [
        serde_json::from_str::<T>(&text).unwrap(),
        serde_json::from_reader::<_, T>(escaped.as_bytes()).unwrap(),
        T::deserialize(&wire).unwrap(),
        serde_json::from_value(wire.clone()).unwrap(),
    ] {
        assert_eq!(&read, record);
        assert_eq!(serde_json::to_value(&read).unwrap(), wire);
    }
}

#[test]
fn typed_fields_keep_business_objects_and_exact_numbers() {
    #[derive(Debug, PartialEq, Deserialize, Serialize)]
    struct Envelope {
        #[serde(deserialize_with = "rules::json::field")]
        data: Value,
    }

    round_trip(&Envelope { data: business() });
    let fact = Fact::new("order", "a", json!({(KEY):"21"}));
    round_trip(&fact);
    let vars = Vars::from(BTreeMap::from([(KEY.into(), business())]));
    round_trip(&vars);
    let message = Message::with_metadata(business(), vars.values().clone());
    round_trip(&message);
    round_trip(&Completion::Complete {
        node: "end".into(),
        message: message.clone(),
    });
    round_trip(&Completion::Unhandled {
        node: "end".into(),
        route: Route::new("retry").unwrap(),
        message,
    });
}

#[test]
fn actions_and_flow_output_preserve_the_original_data() {
    let program = json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"save","when":[{"type":"order","as":"o"}],
        "then":[
            {"type":"assign","target":"o.copy","value":"o.source"},
            {"type":"event","event":"created","payload":{"record":"{{o.source}}"}},
            {"type":"invoke","name":"save","args":{"record":"{{o.copy}}"}}
        ]
    }]});
    let original = business();
    let fact = Fact::new("order", "a", json!({"source":original}));
    let expected = Engine::build(program.clone())
        .unwrap()
        .execute(fact.clone())
        .unwrap();
    assert_eq!(expected.facts[0].data["copy"], original);
    assert_eq!(expected.updates[0].value, original);
    assert_eq!(expected.events[0].payload["record"], original);
    assert_eq!(expected.commands[0].args["record"], original);
    round_trip(&expected);
    round_trip(&expected.updates[0]);
    round_trip(&expected.events[0]);
    round_trip(&expected.commands[0]);

    let mut registry = Registry::new();
    decision::register(&mut registry).unwrap();
    let runner = Runner::build(
        json!({"id":"shop","entry":"d","nodes":[
            {"id":"d","kind":"decision","config":{"rules":program}}
        ]}),
        &registry,
    )
    .unwrap();
    let message = Message::with_metadata(
        json!([fact]),
        BTreeMap::from([("trace".into(), original.clone())]),
    );
    let bytes = serde_json::to_vec(&message).unwrap();
    let input: Message = serde_json::from_slice(&bytes).unwrap();
    let output: Output = pollster::block_on(runner.run(input)).unwrap();
    round_trip(&output);
    let message = output.completions()[0].message();
    assert_eq!(message.metadata()["trace"], original);
    let restored = Decision::deserialize(message.payload()).unwrap();
    assert_eq!(restored, expected);
}

#[test]
fn tag_order_does_not_change_message_decoding() {
    let message = Message::new(business());
    let raw = serde_json::to_string(&message).unwrap();
    for text in [
        format!(r#"{{"message":{raw},"node":"n","type":"complete"}}"#),
        format!(r#"{{"message":{raw},"route":"ok","node":"n","type":"unhandled"}}"#),
    ] {
        let done: Completion = serde_json::from_str(&text).unwrap();
        assert_eq!(done.message(), &message);
    }
}

#[test]
fn duplicate_decoded_business_keys_are_rejected() {
    let repeated =
        r#"{"$serde_json::private::Number":"21","\u0024serde_json::private::Number":"22"}"#;
    let fact = format!(r#"{{"type":"x","id":"a","data":{{"list":[{repeated}]}}}}"#);
    let vars = format!(r#"{{"variables":{repeated}}}"#);
    let message = format!(r#"{{"payload":true,"metadata":{repeated}}}"#);
    let output = format!(
        r#"{{"node":"n","message":{{"payload":{repeated},"metadata":{{}}}},"type":"complete"}}"#
    );
    for error in [
        serde_json::from_str::<Fact>(&fact).unwrap_err(),
        serde_json::from_str::<Vars>(&vars).unwrap_err(),
        serde_json::from_str::<Message>(&message).unwrap_err(),
        serde_json::from_str::<Completion>(&output).unwrap_err(),
    ] {
        assert!(
            error.to_string().contains("duplicate JSON object key"),
            "{error}"
        );
    }
}

#[test]
fn facts_require_names_even_inside_decisions() {
    let positional = json!(["order", "a", {}]);
    let wire = serde_json::to_vec(&positional).unwrap();
    assert!(serde_json::from_slice::<Fact>(&wire).is_err());
    assert!(Fact::deserialize(&positional).is_err());
    assert_eq!(
        Fact::try_from(positional.clone()).unwrap_err(),
        rules::fact::Shape::Object
    );

    let fact = Fact::new("order", "a", json!({"nested":business()}));
    let input = serde_json::to_value(&fact).unwrap();
    assert_eq!(Fact::try_from(input).unwrap(), fact);
    round_trip(&fact);
    let engine = Engine::build(json!({"id":"shape","schemaVersion":"1.0","rules":[]})).unwrap();
    let mut decision = serde_json::to_value(engine.execute(fact).unwrap()).unwrap();
    decision["facts"][0] = positional;
    assert!(serde_json::from_str::<Decision>(&decision.to_string()).is_err());
    assert!(serde_json::from_value::<Decision>(decision).is_err());
}

#[test]
fn message_envelopes_reject_positional_and_extra_fields() {
    for raw in [
        r#"[1,{}]"#,
        r#"{"payload":1,"metadata":{},"meta":2}"#,
        r#"{"bytes":0,"payload":null,"metadata":{}}"#,
    ] {
        let input: Value = serde_json::from_str(raw).unwrap();
        assert!(serde_json::from_reader::<_, Message>(raw.as_bytes()).is_err());
        assert!(Message::deserialize(&input).is_err());
        assert!(serde_json::from_value::<Message>(input).is_err());
        for completion in [
            format!(r#"{{"type":"complete","node":"n","message":{raw}}}"#),
            format!(r#"{{"message":{raw},"node":"n","route":"out","type":"unhandled"}}"#),
        ] {
            assert!(serde_json::from_str::<Completion>(&completion).is_err());
        }
    }
}

#[test]
fn envelope_names_and_arrays_remain_business_data() {
    let data = json!({"meta":[1,{}],"bytes":null,"payload":business(),"metadata":[false]});
    let message = Message::with_metadata(
        data.clone(),
        BTreeMap::from([
            ("bytes".into(), data),
            ("meta".into(), business()),
            ("payload".into(), json!([1, {}])),
        ]),
    );
    round_trip(&message);
    let bytes = serde_json::to_vec(&message).unwrap();
    let decoded: Message = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&decoded).unwrap(), bytes);
}
