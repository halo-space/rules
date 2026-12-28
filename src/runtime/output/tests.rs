use crate::{Compiler, Error, Fact, Limits, Policy, size::Budget};
use serde_json::json;

#[test]
fn staged_bytes_match_wire_order_for_ties_and_each_output_array() -> Result<(), Error> {
    let rule = |id: &str| {
        json!({
            "id":id,"rank":-2,"when":[{"type":"order","as":"o"}],
            "then":[
                {"type":"assign","target":"o.text","value":"o.next"},
                {"type":"event","event":"changed","payload":{"note":"{{o.text}}"}},
                {"type":"invoke","name":"send","args":{"note":"{{o.text}}"}}
            ]
        })
    };
    let facts = vec![
        Fact::new(
            "order",
            "大\"单",
            json!({"text":"old","next":"长\n\\".repeat(15)}),
        ),
        Fact::new("order", "b", json!({"text":"x".repeat(1024),"next":""})),
    ];
    for policy in [Policy::All, Policy::Priority] {
        let source = json!({"schemaVersion":"1.0","id":"sales","version":"1","policy":policy,
            "rules":[rule("z"),rule("a")]})
        .to_string();
        let execute = |limit| {
            let mut limits = Limits::default();
            limits.run.max_decision_bytes = limit;
            Compiler::with_limits(limits)
                .compile(&source)?
                .execute(facts.clone())
        };
        let decision = execute(usize::MAX)?;
        assert_eq!(decision.stats.selected, 4);
        assert_eq!(decision.stats.actions, 12);
        let bytes = serde_json::to_vec(&decision).unwrap().len();
        assert_eq!(execute(bytes)?, decision);
        // The first failed write must match the complete encoder, even
        // when the limit falls inside a multi-byte string or number.
        for short in [1, 2, 7, 41, 120, 220, 280] {
            let limit = bytes - short;
            let error = Budget::new("decision bytes", limit)
                .charge(&decision)
                .unwrap_err();
            assert_eq!(execute(limit).unwrap_err().info(), error.info());
        }
    }
    Ok(())
}
