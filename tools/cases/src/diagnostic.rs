//! Stable summary for a failed replay. Keep source paths and resources separate.
use rules::error::{Code, Info, Phase};
use serde::Serialize;

use crate::suite::Stage;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    stage: Stage,
    code: Code,
    rule_id: Option<String>,
    phase: Option<Phase>,
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resource: Option<String>,
}

impl Diagnostic {
    pub fn new(stage: Stage, info: &Info) -> Self {
        let location = info.location();
        Self {
            stage,
            code: info.code(),
            phase: location.map(rules::error::Location::phase),
            rule_id: info.rule_id().map(str::to_owned),
            path: info.path().map(str::to_owned),
            resource: location
                .filter(|loc| loc.phase() == Phase::Limit)
                .map(|loc| loc.path().to_owned()),
        }
    }
}
