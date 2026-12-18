use rules::{Engine, Fact, error::Code};
use serde_json::{Value, json};

fn definition(mode: &str) -> Value {
    let payloads = (0..1000)
        .map(|i| json!({"name":format!("p{i}"),"value":i}))
        .collect::<Vec<_>>();
    json!({"schemaVersion":"1.0","id":"scope","payloads":payloads,"rules":[{
        "id":"check",
        "vars":[
            {"name":"base","expression":"o.amount + p999"},
            {"name":"eligible","expression":"base > p999"},
            {"name":"related","expression":"u.id == o.owner && eligible"}
        ],
        "when":[
            {"type":"order","as":"o","where":"eligible"},
            {"type":"user","as":"u","mode":mode,"where":"related"}
        ],
        "then":[
            {"type":"assign","target":"o.total","value":"base"},
            {"type":"event","event":"seen","payload":{"total":"{{o.total}}","fee":"{{p999}}"}},
            {"type":"invoke","name":"send","args":{"total":"{{base}}","fee":"{{p999}}"}}
        ]
    }]})
}

#[test]
fn shared_names_and_current_candidates_work_across_scopes() {
    for (mode, owner) in [("exists", "alice"), ("not", "bob")] {
        let result = Engine::from_value(definition(mode))
            .expect("legal references")
            .execute(vec![
                Fact::new("order", "1", json!({"amount":1,"owner":owner})),
                Fact::new("user", "alice", json!({})),
            ])
            .expect("order matches");
        assert_eq!(result.matched.len(), 1);
        assert_eq!(result.matched[0].bindings.len(), 1);
        assert_eq!(result.facts[0].data["total"], 1000);
        assert_eq!(result.facts[1].id, "alice");
        assert_eq!(result.events[0].payload, json!({"total":1000,"fee":999}));
        assert_eq!(result.commands[0].args, result.events[0].payload);
    }
}

#[test]
fn quantified_names_do_not_escape_into_later_patterns() {
    for mode in ["exists", "not"] {
        for (condition, path) in [
            ("u.id == x.id", "rules[0].when[2].where"),
            ("related", "rules[0].vars[2].expression"),
        ] {
            let mut input = definition(mode);
            input["rules"][0]["when"]
                .as_array_mut()
                .expect("patterns")
                .push(json!({"type":"other","as":"x","where":condition}));
            let error = Engine::from_value(input).expect_err("out of scope");
            assert_eq!(error.code(), &Code::UnknownPatternReference);
            assert_eq!(error.rule_id(), Some("check"));
            assert_eq!(error.path(), Some(path));
        }
    }
}

#[test]
fn first_unavailable_name_keeps_its_source_location() {
    for (pointer, expr, first, path) in [
        (
            "/vars/0/expression",
            "eligible + other",
            "eligible",
            "vars[0].expression",
        ),
        (
            "/then/0/value",
            "p999 + missing1 + missing2",
            "missing1",
            "then[0].value",
        ),
        (
            "/then/1/payload/total",
            "{{related}}",
            "related",
            "then[1].payload.total",
        ),
        ("/then/2/args/total", "{{u.id}}", "u", "then[2].args.total"),
    ] {
        let mut input = definition("exists");
        *input["rules"][0].pointer_mut(pointer).expect("expression") = json!(expr);
        let error = Engine::from_value(input).expect_err("unknown reference");
        assert_eq!(error.code(), &Code::UnknownExpressionReference);
        assert!(error.message().contains(&format!("`{first}`")));
        assert_eq!(error.rule_id(), Some("check"));
        assert_eq!(error.path(), Some(format!("rules[0].{path}").as_str()));
    }
}
