use std::collections::HashMap;

use serde_json::Value;

use crate::expression::{Scope, evaluate};
use crate::limits::{Limits, resource_limit_error};
use crate::model::compiled;
use crate::model::{Decision, Event, ExecutionStats, Fact, Invocation, Matched, UpdatedFact};

use super::memory::{FactHandle, Memory};

#[derive(Debug)]
pub(crate) struct Context {
    memory: Memory,
    matched: Vec<Matched>,
    events: Vec<Event>,
    updated_facts: Vec<UpdatedFact>,
    invocations: Vec<Invocation>,
    stats: ExecutionStats,
    limits: Limits,
    payloads: HashMap<String, Value>,
}

impl Context {
    pub(crate) fn new(facts: Vec<Fact>, limits: Limits, payloads: HashMap<String, Value>) -> Self {
        Self {
            memory: Memory::new(facts),
            matched: Vec::new(),
            events: Vec::new(),
            updated_facts: Vec::new(),
            invocations: Vec::new(),
            stats: ExecutionStats::default(),
            limits,
            payloads,
        }
    }

    pub(crate) fn payloads(&self) -> &HashMap<String, Value> {
        &self.payloads
    }

    pub(crate) fn fact_mut(&mut self, handle: FactHandle) -> Option<&mut Fact> {
        self.memory.fact_mut(handle)
    }

    pub(crate) const fn memory(&self) -> &Memory {
        &self.memory
    }

    pub(crate) fn push_matched(&mut self, matched: Matched) {
        self.matched.push(matched);
    }

    pub(crate) fn stats_mut(&mut self) -> &mut ExecutionStats {
        &mut self.stats
    }

    pub(crate) fn set_match_stats(
        &mut self,
        rules_considered: usize,
        patterns_considered: usize,
        hits_produced: usize,
        candidate_visits: usize,
        bindings_produced: usize,
    ) {
        self.stats.rules_considered = rules_considered;
        self.stats.patterns_considered = patterns_considered;
        self.stats.hits_produced = hits_produced;
        self.stats.candidate_visits = candidate_visits;
        self.stats.bindings_produced = bindings_produced;
    }

    pub(crate) fn push_event(&mut self, event: Event) -> Result<(), crate::Error> {
        if self.events.len() >= self.limits.max_events {
            return Err(resource_limit_error(
                "events",
                self.limits.max_events,
                self.events.len() + 1,
            ));
        }
        self.events.push(event);
        self.stats.events_produced += 1;
        Ok(())
    }

    pub(crate) fn push_updated_fact(
        &mut self,
        updated_fact: UpdatedFact,
    ) -> Result<(), crate::Error> {
        if self.updated_facts.len() >= self.limits.max_updated_facts {
            return Err(resource_limit_error(
                "updated facts",
                self.limits.max_updated_facts,
                self.updated_facts.len() + 1,
            ));
        }
        self.updated_facts.push(updated_fact);
        self.stats.updated_facts += 1;
        Ok(())
    }

    pub(crate) fn push_invocation(&mut self, invocation: Invocation) -> Result<(), crate::Error> {
        if self.invocations.len() >= self.limits.max_invocations {
            return Err(resource_limit_error(
                "invocations",
                self.limits.max_invocations,
                self.invocations.len() + 1,
            ));
        }
        self.invocations.push(invocation);
        self.stats.invocations_produced += 1;
        Ok(())
    }

    pub(crate) fn into_decision(self, id: String, version: Option<String>) -> Decision {
        Decision::from_parts(
            id,
            version,
            self.matched,
            self.events,
            self.updated_facts,
            self.invocations,
            self.memory.into_facts(),
            self.stats,
        )
    }
}

pub(crate) fn evaluate_payloads(
    definitions: &[compiled::Payload],
) -> Result<HashMap<String, Value>, crate::Error> {
    let mut values: HashMap<String, Value> = HashMap::new();
    for definition in definitions {
        let mut scope = Scope::new();
        for (name, value) in &values {
            scope.insert(name.clone(), value.clone());
        }
        let value = evaluate(&definition.value, &scope)
            .map_err(|error| error.with_path(format!("payloads.{}", definition.name)))?;
        if let Some(type_name) = definition.type_name.as_deref()
            && !matches_payload_type(type_name, &value)
        {
            return Err(crate::Error::new(
                crate::ErrorCode::ExpressionEvaluation,
                format!(
                    "payload `{}` evaluated to an unexpected type",
                    definition.name
                ),
            )
            .with_path(format!("payloads.{}", definition.name)));
        }
        values.insert(definition.name.clone(), value);
    }
    Ok(values)
}

fn matches_payload_type(type_name: &str, value: &Value) -> bool {
    match type_name {
        "string" => value.is_string(),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "null" => value.is_null(),
        _ => false,
    }
}
