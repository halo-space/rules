use super::*;

fn reply(step: usize) -> Reply {
    Reply {
        source: 0,
        step,
        bytes: 0,
        result: Ok(Outcome::Complete(Message::new(0))),
    }
}

#[test]
fn failure_releases_the_prefix_and_keeps_only_the_total() {
    let bytes = Message::new(0).size(usize::MAX).unwrap();
    let limits = Run {
        max_buffer_bytes: bytes,
        ..Run::default()
    };
    let mut stage = Stage::new(&limits, 3);
    stage.push(reply(1));
    assert_eq!(stage.replies.len(), 1);
    for step in 2..=3 {
        stage.push(reply(step));
        assert!(stage.replies.is_empty());
        assert_eq!(stage.bytes, Some(step * bytes));
    }
    assert!(stage.finish().is_err());
}

#[test]
fn overflow_at_the_largest_limit_cannot_reopen_the_group() {
    let limits = Run {
        max_buffer_bytes: usize::MAX,
        ..Run::default()
    };
    let mut stage = Stage::new(&limits, 2);
    stage.bytes = Some(usize::MAX);
    stage.push(reply(1));
    stage.push(reply(2));
    assert!(stage.replies.is_empty());
    assert_eq!(stage.bytes, None);
    assert_eq!(
        stage.finish().err(),
        Some(limit("staged bytes", usize::MAX, usize::MAX))
    );
}

#[test]
fn invalid_message_preserves_the_first_excessive_write() {
    let fresh =
        || Message::with_metadata("界\n".repeat(20), [("trail".into(), true.into())].into());
    let cached = fresh();
    let size = cached.size(usize::MAX).unwrap();
    for max in 0..size {
        let limits = Run {
            max_message_bytes: max,
            ..Run::default()
        };
        let stage = Stage::new(&limits, 2);
        let expected = fresh().size(max).unwrap_err();
        assert_eq!(stage.sum([&fresh()].into_iter()), Err(expected.clone()));
        assert_eq!(stage.sum([&cached].into_iter()), Err(expected));
    }
}
