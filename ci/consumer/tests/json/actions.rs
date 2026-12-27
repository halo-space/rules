use rules::{
    Compiler, Decision, Fact, Limits,
    error::{Code, Info},
};
use serde_json::json;

#[test]
fn values_keep_their_wire_form_across_actions() {
    let mut data = rules::json::decode(
        r#"{"src":{"$serde_json::private::Number":"21","z":true,"a":[null,1.25]},"label":" x "}"#,
        usize::MAX,
    )
    .unwrap();
    #[cfg(feature = "precision")]
    let number = super::precision::number("18446744073709551617");
    #[cfg(not(feature = "precision"))]
    let number = json!(u64::MAX);
    data["src"]["n"] = number;
    let id = "a\"\\\n雪";
    let fact = || Fact::new("order", id, data.clone());
    let engine = |bytes| {
        let mut limits = Limits::default();
        limits.run.max_decision_bytes = bytes;
        Compiler::with_limits(limits)
            .compile(json!({"schemaVersion":"1.0","id":"shop","rules":[{
                "id":"copy","vars":[{"name":"label","expression":"string.trim(o.label)"}],
                "when":[{"type":"order","as":"o"}],
                "then":[
                    {"type":"assign","target":"o.copy","value":"[o.src,[o.id,label]]"},
                    {"type":"event","event":"seen","payload":{
                        "copy":"{{o.copy}}","text":"id={{o.id}};{{null}}{{label}}:{{[o.src,o.src]}}"
                    }},
                    {"type":"invoke","name":"save","args":{"pair":"{{[o.src,o.src]}}"}}
                ]
            }]}))
            .unwrap()
    };
    let result = engine(usize::MAX).execute(fact()).unwrap();
    let src = &data["src"];
    let pair = json!([src, src]);
    assert_eq!(result.updates[0].value, json!([src, [id, "x"]]));
    assert_eq!(result.events[0].payload["copy"], result.updates[0].value);
    assert_eq!(
        result.events[0].payload["text"],
        format!("id={id};x:{pair}")
    );
    assert_eq!(result.commands[0].args["pair"], pair);
    let wire = serde_json::to_vec(&result).unwrap();
    assert_eq!(serde_json::from_slice::<Decision>(&wire).unwrap(), result);
    assert_eq!(engine(wire.len()).execute(fact()).unwrap(), result);
    let error = engine(wire.len() - 1).execute(fact()).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), None);
    assert_eq!(error.location().unwrap().path(), "decision bytes");
    let info = error.info();
    let wire = serde_json::to_vec(&info).unwrap();
    assert_eq!(serde_json::from_slice::<Info>(&wire).unwrap(), info);
}
