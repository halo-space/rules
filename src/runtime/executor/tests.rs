use std::collections::HashMap;

use super::execute_hits;
use crate::ErrorCode;
use crate::runtime::context::Context;
use crate::runtime::hit::Hit;

#[test]
fn rejects_unknown_rule_index_before_recording_a_match() {
    let hit = Hit {
        rule_index: 1,
        rule_id: "missing".to_owned(),
        salience: 0,
        sequence: 0,
        binding_sequence: 0,
        bindings: HashMap::new(),
    };

    let error = execute_hits(
        &[],
        &[hit],
        Context::new(
            Vec::new(),
            crate::Limits::default(),
            std::collections::HashMap::new(),
        ),
        None,
    )
    .expect_err("invalid rule index must fail");

    assert_eq!(error.code(), &ErrorCode::InvalidFact);
    assert_eq!(error.rule_id(), Some("missing"));
}
