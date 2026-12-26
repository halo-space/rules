use flows::error::Code;
use pollster::block_on;
use serde_json::json;

use super::{Emit, Error, Limits, Message, Outcome, Registry, Route, Runner, fan, options, pause};

const ID: &str = "flow\"\\\n中";
const NODE: &str = "a\t\"界";
const EXIT: &str = "no\\\u{0001}target";

fn terminal(limits: Limits, count: usize) -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("finish", [EXIT], move |_, message| {
        Box::pin(async move {
            if count == 0 {
                return Ok(Outcome::Complete(message));
            }
            let item = Emit::new(Route::new(EXIT)?, message);
            Ok(Outcome::Emit(vec![item; count]))
        })
    })?;
    let graph = json!({"id":ID,"entry":NODE,"nodes":[{"id":NODE,"kind":"finish"}]});
    Runner::build_with(graph, &registry, limits)
}

#[test]
fn compact_bytes_include_escapes_routes_commas_and_final_counters() -> Result<(), Error> {
    let input = Message::with_metadata(
        json!({"text":"\n💡","values":[1.5,null,false]}),
        [("a\"b".into(), json!({"foo":"\t"}))].into(),
    );
    for count in [0, 1, 12] {
        let mut limits = Limits::default();
        let output = block_on(terminal(limits, count)?.run(input.clone()))?;
        let total = serde_json::to_vec(&output).unwrap().len();
        let records = serde_json::to_vec(output.completions()).unwrap().len() - 2;
        limits.run.max_output_bytes = total;
        let runner = terminal(limits, count)?;
        assert_eq!(block_on(runner.run(input.clone()))?, output);

        for max in [total - 1, records] {
            limits.run.max_output_bytes = max;
            let runner = terminal(limits, count)?;
            runner.check(&input)?;
            let error = block_on(runner.run(input.clone())).expect_err("outer output");
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.path(), Some("$"));
            assert_eq!((error.node(), error.step()), (None, None));
            assert!(
                error
                    .message()
                    .ends_with(&format!("maximum {max}, actual {total}"))
            );
        }

        limits.run.max_output_bytes = records - 1;
        let error = block_on(terminal(limits, count)?.run(input.clone())).expect_err("record");
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!((error.node(), error.step()), (Some(NODE), Some(1)));
        assert!(error.message().ends_with(&format!("actual {records}")));
    }
    Ok(())
}

#[test]
fn count_message_and_buffer_still_win_before_record_size() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("grow", [], |_, _| {
        Box::pin(async { Ok(Outcome::Complete(Message::new("x".repeat(128)))) })
    })?;
    for (count, message, buffer, name) in [
        (0, 64, 64, "completed branches"),
        (1, 64, 64, "message bytes"),
        (1, 256, 64, "buffer bytes"),
        (1, 256, 256, "output bytes"),
    ] {
        let mut limits = Limits::default();
        limits.run.max_output_bytes = 0;
        limits.run.max_completions = count;
        limits.run.max_message_bytes = message;
        limits.run.max_buffer_bytes = buffer;
        let graph = json!({"id":"f","entry":"a","nodes":[{"id":"a","kind":"grow"}]});
        let runner = Runner::build_with(graph, &registry, limits)?;
        let input = Message::new(1);
        runner.check(&input)?;
        let error = block_on(runner.run(input)).expect_err("limit");
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert!(error.message().contains(name), "{error}");
    }
    Ok(())
}

#[test]
fn parallel_dispatch_rejects_the_same_record_as_serial_dispatch() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("work", ["next"], |ctx, message| {
        Box::pin(async move {
            if ctx.id() == "a" {
                pause().await;
            }
            Ok(Outcome::Complete(message))
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream work"))?;
    let mut limits = Limits::default();
    let input = Message::new(1);
    let first = flows::Completion::Complete {
        node: "a".into(),
        message: input.clone(),
    };
    limits.run.max_output_bytes = serde_json::to_vec(&first).unwrap().len();
    let runner = fan(registry, limits)?;
    let expected = block_on(runner.run(input.clone())).expect_err("second completion");
    assert_eq!((expected.node(), expected.step()), (Some("b"), Some(3)));
    assert!(expected.message().contains("output bytes"));
    let failure = block_on(runner.explain(input, options(3))).expect_err("parallel");
    assert_eq!(failure.error, expected);
    assert_eq!(failure.steps.len(), 4);
    Ok(())
}
