use flows::error::{Info as Flow, Join};
use rules::error::{Info as Rule, Phase};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

// Emitted by halo-flows 0.6.0 with halo-rules 0.8.0, before Flow had a path.
const LEGACY: &str = concat!(
    r#"{"code":"component_execution","message":"limit","node":"check","step":2,"source":{"#,
    r#""code":"resource_limit_exceeded","message":"limit","path":"rules[0].when[0].where","#,
    r#""ruleId":"price","location":{"phase":"limit","path":"function calls"}},"join":null}"#
);

#[test]
fn earlier_snapshots_keep_the_nested_source() {
    let error: Flow = serde_json::from_str(LEGACY).unwrap();
    assert_eq!(error.path(), None);
    assert_eq!((error.node(), error.step()), (Some("check"), Some(2)));
    let source = error.source().unwrap();
    assert_eq!(source.rule_id(), Some("price"));
    assert_eq!(source.path(), Some("rules[0].when[0].where"));
    let location = source.location().unwrap();
    assert_eq!(
        (location.phase(), location.path()),
        (Phase::Limit, "function calls")
    );
    assert_eq!(serde_json::to_string(&error).unwrap(), LEGACY);
}

#[test]
fn host_version_and_extensions_stay_outside_the_snapshot() {
    #[derive(Deserialize, Serialize)]
    struct Report {
        version: u32,
        error: Flow,
        metadata: Value,
    }

    let report = json!({
        "version":1, "metadata":{"retryable":false, "sourcee":"host"},
        "error":{"code":"component_execution","message":"bad input","path":"payload[1].data",
            "node":"check","step":2,"source":{"code":"invalid_fact","message":"bad fact",
                "path":"facts[1].data","location":{"phase":"fact","path":"facts[1].data"}}}
    });
    let decoded: Report = serde_json::from_value(report.clone()).unwrap();
    assert_eq!(decoded.error.path(), Some("payload[1].data"));
    assert_eq!(
        decoded.error.source().unwrap().path(),
        Some("facts[1].data")
    );
    assert_eq!(
        serde_json::to_value(&decoded).unwrap()["metadata"],
        report["metadata"]
    );
    for key in ["version", "retryable", "sourcee"] {
        let mut invalid = report["error"].clone();
        invalid[key] = json!(null);
        assert!(serde_json::from_value::<Flow>(invalid).is_err());
    }
    for key in ["ruleID", "retryable"] {
        let mut invalid = report["error"].clone();
        invalid["source"][key] = json!("unknown");
        assert!(serde_json::from_value::<Rule>(invalid["source"].clone()).is_err());
        assert!(serde_json::from_value::<Flow>(invalid).is_err());
    }
}

#[test]
fn omitted_optional_fields_keep_the_original_wire_format() {
    let minimal = r#"{"code":"invalid_json","message":"bad JSON"}"#;
    let rule: Rule = serde_json::from_str(minimal).unwrap();
    let flow: Flow = serde_json::from_str(minimal).unwrap();
    assert_eq!(
        serde_json::to_string(&rule).unwrap(),
        r#"{"code":"invalid_json","message":"bad JSON","path":null,"ruleId":null,"location":null}"#
    );
    assert_eq!(
        serde_json::to_string(&flow).unwrap(),
        r#"{"code":"invalid_json","message":"bad JSON","node":null,"step":null,"source":null,"join":null}"#
    );
    assert_eq!(
        flow,
        serde_json::from_value(json!({"code":"invalid_json","message":"bad JSON","path":null}))
            .unwrap()
    );
}

#[test]
fn invalid_sources_are_never_silently_dropped() {
    for wire in [
        LEGACY.replace("\"source\":", "\"sourcee\":"),
        LEGACY.replace("\"ruleId\":", "\"ruleID\":"),
        LEGACY.replace("\"phase\":", "\"phaze\":"),
        LEGACY.replace("\"source\":", "\"source\":null,\"source\":"),
    ] {
        assert!(serde_json::from_str::<Flow>(&wire).is_err(), "{wire}");
    }
}

#[test]
fn join_details_retain_their_shape_and_order() {
    for join in [
        Join::Input {
            node: "left".into(),
            step: 3,
        },
        Join::Missing(vec!["right".into(), "left".into()]),
    ] {
        let mut value = json!({"code":"join","message":"failed","node":"merge","join":join});
        let decoded: Flow = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(decoded.join(), Some(&join));
        let details = &mut value["join"];
        match join {
            Join::Input { .. } => details["data"]["stepp"] = json!(3),
            Join::Missing(_) => details["extra"] = json!(null),
        }
        assert!(serde_json::from_value::<Flow>(value).is_err());
    }
}
