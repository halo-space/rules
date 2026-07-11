use std::collections::BTreeMap;

use crate::error::{Error, ErrorCode};
use crate::limits::{Limits, resource_limit_error};
use crate::model::{Fact, FactRef, Matched, Plan};

use super::hit::Hit;
use super::input::validate_facts;
use super::memory::Memory;
use super::{apply_policy, match_rules};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MatchSnapshot {
    pub(crate) matched: Vec<Matched>,
}

impl MatchSnapshot {
    pub(crate) fn from_hits(hits: &[Hit], memory: &Memory) -> Self {
        let matched = hits
            .iter()
            .map(|hit| Matched {
                rule_id: hit.rule_id.clone(),
                bindings: hit
                    .bindings
                    .iter()
                    .map(|(binding, handle)| {
                        let fact = memory
                            .fact(*handle)
                            .expect("scan Hit handle must resolve through Memory");
                        (
                            binding.clone(),
                            FactRef {
                                fact_type: fact.fact_type.clone(),
                                id: fact.id.clone(),
                            },
                        )
                    })
                    .collect::<BTreeMap<_, _>>(),
            })
            .collect();

        Self { matched }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum FactChange {
    Insert(Fact),
    Update(Fact),
    Retract { fact_type: String, id: String },
}

#[derive(Debug, Default)]
pub(crate) struct ScanOracle {
    facts: Vec<Fact>,
}

impl ScanOracle {
    pub(crate) fn new(facts: Vec<Fact>) -> Result<Self, Error> {
        validate_facts(&facts)?;
        Ok(Self { facts })
    }

    pub(crate) fn apply(&mut self, change: FactChange) -> Result<(), Error> {
        let mut next = self.facts.clone();
        match change {
            FactChange::Insert(fact) => next.push(fact),
            FactChange::Update(fact) => {
                let Some(existing) = next.iter_mut().find(|existing| {
                    existing.fact_type == fact.fact_type && existing.id == fact.id
                }) else {
                    return Err(Error::new(
                        ErrorCode::InvalidFact,
                        format!(
                            "oracle update target not found: {}:{}",
                            fact.fact_type, fact.id
                        ),
                    ));
                };
                *existing = fact;
            }
            FactChange::Retract { fact_type, id } => {
                let Some(index) = next
                    .iter()
                    .position(|fact| fact.fact_type == fact_type && fact.id == id)
                else {
                    return Err(Error::new(
                        ErrorCode::InvalidFact,
                        format!("oracle retract target not found: {fact_type}:{id}"),
                    ));
                };
                next.remove(index);
            }
        }

        validate_facts(&next)?;
        self.facts = next;
        Ok(())
    }

    pub(crate) fn snapshot(&self, plan: &Plan, limits: &Limits) -> Result<MatchSnapshot, Error> {
        if self.facts.len() > limits.max_facts {
            return Err(resource_limit_error(
                "facts",
                limits.max_facts,
                self.facts.len(),
            ));
        }

        let memory = Memory::new(self.facts.clone());
        let hits = match_rules(plan.rules(), &memory, limits)?;
        let hits = apply_policy(hits, plan.hit_policy())?;
        Ok(MatchSnapshot::from_hits(&hits, &memory))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{FactChange, ScanOracle};
    use crate::compiler;
    use crate::limits::Limits;
    use crate::model::Fact;

    const RULES: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "oracle_rules",
      "rules": [
        {
          "id": "user_has_order",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    const STRICT: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_oracle_rules",
      "rules": [
        {
          "id": "strict_rule",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.enabled"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    #[test]
    fn oracle_replays_changes_and_preserves_scan_order() {
        let plan = compiler::from_json(RULES, &Limits::default()).expect("rules should compile");
        let mut oracle = ScanOracle::new(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-2", json!({ "userId": "user-2" })),
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
            Fact::new("user", "user-2", json!({})),
        ])
        .expect("fixture should be valid");

        let initial = oracle
            .snapshot(&plan, &Limits::default())
            .expect("initial snapshot should succeed");
        assert_eq!(
            initial
                .matched
                .iter()
                .map(|matched| matched.bindings["order"].id.as_str())
                .collect::<Vec<_>>(),
            vec!["order-1", "order-2"]
        );

        oracle
            .apply(FactChange::Insert(Fact::new(
                "order",
                "order-3",
                json!({ "userId": "user-1" }),
            )))
            .expect("insert should succeed");
        let inserted = oracle
            .snapshot(&plan, &Limits::default())
            .expect("inserted snapshot should succeed");
        assert_eq!(
            inserted
                .matched
                .iter()
                .map(|matched| matched.bindings["order"].id.as_str())
                .collect::<Vec<_>>(),
            vec!["order-1", "order-3", "order-2"]
        );

        oracle
            .apply(FactChange::Update(Fact::new(
                "order",
                "order-1",
                json!({ "userId": "user-2" }),
            )))
            .expect("update should succeed");
        let updated = oracle
            .snapshot(&plan, &Limits::default())
            .expect("updated snapshot should succeed");
        assert_eq!(
            updated
                .matched
                .iter()
                .map(|matched| matched.bindings["order"].id.as_str())
                .collect::<Vec<_>>(),
            vec!["order-3", "order-2", "order-1"]
        );

        oracle
            .apply(FactChange::Retract {
                fact_type: "order".to_owned(),
                id: "order-2".to_owned(),
            })
            .expect("retract should succeed");
        let retracted = oracle
            .snapshot(&plan, &Limits::default())
            .expect("retracted snapshot should succeed");
        assert_eq!(
            retracted
                .matched
                .iter()
                .map(|matched| matched.bindings["order"].id.as_str())
                .collect::<Vec<_>>(),
            vec!["order-3", "order-1"]
        );
    }

    #[test]
    fn oracle_preserves_strict_error_metadata() {
        let plan = compiler::from_json(STRICT, &Limits::default()).expect("rules should compile");
        let oracle = ScanOracle::new(vec![Fact::new("order", "order-1", json!({ "enabled": 1 }))])
            .expect("fixture should be valid");

        let error = oracle
            .snapshot(&plan, &Limits::default())
            .expect_err("strict expression should fail");

        assert_eq!(error.code(), &crate::ErrorCode::ExpressionEvaluation);
        assert_eq!(error.rule_id(), Some("strict_rule"));
        assert!(error.message().contains("must evaluate to boolean"));
    }
}
