//! Compare stable engine diagnostics independently of human-readable wording.
use rules::Error;
use serde_json::json;

use crate::diff::Diff;
use crate::suite::{Expect, Failure, Stage};

pub(super) fn success(failure: &Failure) -> Diff {
    Diff::new(
        "error",
        failure.rule_id.as_deref(),
        &json!(failure.code),
        &json!("success"),
    )
}

pub(super) fn compare(expect: &Expect, stage: Stage, error: &Error) -> Option<Diff> {
    let phase = error.location().map(rules::error::Location::phase);
    let Expect::Error(want) = expect else {
        return Some(Diff::new(
            "error",
            error.rule_id(),
            &json!("success"),
            &json!({
                "stage": stage, "code": error.code(), "phase": phase, "path": error.path()
            }),
        ));
    };
    let rule = error.rule_id().or(want.rule_id.as_deref());
    if want.stage != stage {
        return Some(Diff::new(
            "error.stage",
            rule,
            &json!(want.stage),
            &json!(stage),
        ));
    }
    if want.code != error.code() {
        return Some(Diff::new(
            "error.code",
            rule,
            &json!(want.code),
            &json!(error.code()),
        ));
    }
    if let Some(id) = &want.rule_id
        && Some(id.as_str()) != error.rule_id()
    {
        return Some(Diff::new(
            "error.ruleId",
            rule,
            &json!(id),
            &json!(error.rule_id()),
        ));
    }
    if let Some(expected) = want.phase
        && Some(expected) != phase
    {
        return Some(Diff::new(
            "error.phase",
            rule,
            &json!(expected),
            &json!(phase),
        ));
    }
    if let Some(path) = &want.path
        && Some(path.as_str()) != error.path()
    {
        return Some(Diff::new(
            "error.path",
            rule,
            &json!(path),
            &json!(error.path()),
        ));
    }
    None
}
