use flows::error::Code;
use pollster::block_on;

use super::{Error, Limits, Message, Outcome, Registry, fan, options, send};

fn forward() -> Result<Registry, Error> {
    let mut registry = Registry::new();
    registry.bind("work", ["next"], |_, message| {
        Box::pin(async move { send(message) })
    })?;
    registry.bind("end", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    Ok(registry)
}

fn size(message: &Message) -> usize {
    serde_json::to_vec(message).unwrap().len()
}

#[test]
fn each_forwarded_copy_reserves_its_own_bytes() -> Result<(), Error> {
    let input = Message::with_metadata("a\n界", [("trace".into(), "x\\y".into())].into());
    let bytes = size(&input);
    let mut limits = Limits::default();
    limits.run.max_message_bytes = bytes;
    limits.run.max_buffer_bytes = 3 * bytes;
    let runner = fan(forward()?, limits)?;
    runner.check(&input)?;
    for width in [1, 3] {
        let output = block_on(runner.run_with(input.clone(), options(width)))?;
        assert_eq!(output.completions().len(), 3);
        for completion in output.completions() {
            assert_eq!(completion.message(), &input);
        }
    }
    limits.run.max_buffer_bytes -= 1;
    let tight = fan(forward()?, limits)?;
    tight.check(&input)?;
    for width in [1, 3] {
        let error = block_on(tight.run_with(input.clone(), options(width))).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert!(error.message().contains("buffer bytes"));
        assert_eq!((error.node(), error.step()), (Some("start"), Some(1)));
    }
    Ok(())
}

#[test]
fn measured_replies_still_pay_for_staging_and_retention() -> Result<(), Error> {
    let input = Message::new(1);
    let measured = Message::new("larger reply");
    let mut limits = Limits::default();
    limits.run.max_buffer_bytes = 3 * size(&measured) - 1;
    let warm = fan(forward()?, limits)?;
    warm.check(&measured)?;
    let mut registry = Registry::new();
    registry.bind("work", ["next"], move |_, _| {
        let reply = measured.clone();
        Box::pin(async move { Ok(Outcome::Complete(reply)) })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream work"))?;
    let runner = fan(registry, limits)?;
    for (width, resource, node, step) in [(1, "buffer bytes", "c", 4), (3, "staged bytes", "a", 2)]
    {
        let error = block_on(runner.run_with(input.clone(), options(width))).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert!(error.message().contains(resource));
        assert_eq!((error.node(), error.step()), (Some(node), Some(step)));
    }
    Ok(())
}
