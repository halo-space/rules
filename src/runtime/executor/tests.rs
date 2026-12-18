use std::collections::HashMap;

use super::{Hooks, Output, execute};
use crate::error::Code;
use crate::runtime::context::Context;
use crate::runtime::hit::Hit;

#[test]
fn rejects_unknown_rule_index_before_recording_a_match() {
    let hit = Hit {
        rule_index: 1,
        rule_id: "missing".to_owned(),
        rank: 0,
        sequence: 0,
        binding_sequence: 0,
        bindings: HashMap::new(),
    };

    let limits = crate::Limits::default();
    let error = execute(
        &[],
        &[hit],
        &mut Context::new(Vec::new(), &limits, &HashMap::new()),
        &mut Output::new(&limits),
        &mut Hooks::Silent,
    )
    .expect_err("invalid rule index must fail");

    assert_eq!(error.code(), &Code::InvalidFact);
    assert_eq!(error.rule_id(), Some("missing"));
}
