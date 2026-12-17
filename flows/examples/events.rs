use flows::{Message, Outcome, Plan, Registry, Runner, decision};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.bind("sink", [], |ctx, message| {
        Box::pin(async move {
            let (payload, mut metadata) = message.into_parts();
            metadata.insert("handled".to_owned(), json!(ctx.node_id()));
            Ok(Outcome::Complete(Message::with_metadata(payload, metadata)))
        })
    })?;

    let plan = Plan::from_json(
        r#"
        {
          "id":"event_routing",
          "entry":"evaluate",
          "strict":true,
          "nodes":[
            {
              "id":"evaluate",
              "kind":"decision",
              "config":{"rules":{
                "schemaVersion":"1.0",
                "id":"event_rules",
                "rules":[{
                  "id":"large_order",
                  "when":[{"type":"order","as":"order","where":"order.amount >= 10000"}],
                  "then":[]
                }]
              }}
            },
            {"id":"notify","kind":"sink"},
            {"id":"archive","kind":"sink"}
          ],
          "edges":[
            {"from":"evaluate","to":"notify","route":"matched"},
            {"from":"evaluate","to":"archive","route":"unmatched"}
          ]
        }
        "#,
        &registry,
    )?;

    let runner = Runner::new(plan);
    for (id, amount, request, target) in [
        ("order-1", 12000, "req-1", "notify"),
        ("order-2", 100, "req-2", "archive"),
    ] {
        let message = Message::with_metadata(
            json!([{"type":"order","id":id,"data":{"amount":amount}}]),
            [("request".to_owned(), json!(request))].into(),
        );
        let output = pollster::block_on(runner.run(message))?;
        let completion = &output.completions()[0];
        assert_eq!(completion.node(), target);
        assert_eq!(completion.message().metadata()["handled"], target);
        assert_eq!(completion.message().metadata()["request"], request);
        println!("{}", serde_json::to_string_pretty(completion)?);
    }
    Ok(())
}
