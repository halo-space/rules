use flows::{Completion, Error, ErrorCode, Message, Runner, Stats};
use serde_json::json;

use super::plan;

#[test]
fn each_prefix_completes_at_its_last_node() -> Result<(), Error> {
    let stages = ["parse", "chunk", "embed", "store"];
    for steps in 1..=stages.len() {
        let runner = Runner::new(plan::build(steps)?);
        for id in ["invoice-7", "manual-42"] {
            let metadata = [
                ("document".to_owned(), json!(id)),
                ("request".to_owned(), json!(format!("request-{id}"))),
                ("tenant".to_owned(), json!(format!("tenant-{id}"))),
                ("trace".to_owned(), json!({"source": [1, 2]})),
                ("stages".to_owned(), json!("owned by caller")),
            ]
            .into();
            let input = Message::with_metadata(json!({"object":id,"stages":[]}), metadata);
            let output = pollster::block_on(runner.run(input.clone()))?;
            assert_eq!(
                *output.stats(),
                Stats {
                    steps,
                    emits: steps - 1,
                    completions: 1
                }
            );
            let [Completion::Complete { node, message }] = output.completions() else {
                panic!("the final configured node must complete normally");
            };
            assert_eq!(node, stages[steps - 1]);
            assert_eq!(message.metadata(), input.metadata());
            let trace: Vec<_> = stages[..steps]
                .iter()
                .map(|stage| json!({"stage": stage, "document": id}))
                .collect();
            assert_eq!(message.payload(), &json!({"object":id, "stages":trace}));
        }
    }
    Ok(())
}

#[test]
fn invalid_lengths_and_inputs_fail_early() -> Result<(), Error> {
    for steps in [0, 5, usize::MAX] {
        let error = plan::build(steps).expect_err("unsupported prefix");
        assert_eq!(error.code(), ErrorCode::InvalidConfiguration);
    }
    let runner = Runner::new(plan::build(4)?);
    for input in [
        Message::new(json!({"stages":[]})),
        Message::with_metadata(
            json!({"stages":[]}),
            [("document".to_owned(), json!(" "))].into(),
        ),
        Message::with_metadata(
            json!({"stages":0}),
            [("document".to_owned(), json!("a"))].into(),
        ),
    ] {
        let error = pollster::block_on(runner.run(input)).expect_err("invalid document");
        assert_eq!(error.code(), ErrorCode::InvalidMessage);
        assert_eq!(error.node(), Some("parse"));
        assert_eq!(error.step(), Some(1));
    }
    Ok(())
}
