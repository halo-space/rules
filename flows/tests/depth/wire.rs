use std::collections::BTreeMap;

use flows::{Limits, Message, Outcome, Vars};
use pollster::block_on;
use rules::json::encode;

use super::{DEEP, MAX, arrays, metadata, objects, single};

#[test]
fn transport_rejection_leaves_local_admission_and_cleanup_intact() {
    let runner = single(Limits::default(), Outcome::Complete);
    for depth in [MAX, MAX + 1, DEEP] {
        for message in [Message::new(arrays(depth)), metadata(depth)] {
            let error = encode(&message, usize::MAX).unwrap_err();
            assert_eq!(error.location().unwrap().path(), "JSON depth");
            if depth == MAX {
                runner.check(&message).unwrap();
                let output = block_on(runner.run(message)).unwrap();
                assert_eq!(encode(&output, usize::MAX).unwrap_err(), error);
            } else {
                let local = runner.check(&message).unwrap_err();
                assert_eq!(block_on(runner.run(message)).unwrap_err(), local);
            }
        }
        let vars = Vars::from(BTreeMap::from([("key".into(), objects(depth))]));
        let error = encode(&vars, usize::MAX).unwrap_err();
        assert_eq!(error.location().unwrap().path(), "JSON depth");
        let input = (vars, Message::new(0));
        let checked = runner.check(&input);
        assert_eq!(checked.is_ok(), depth == MAX);
        assert_eq!(block_on(runner.run(input)).map(|_| ()), checked);
    }
}
