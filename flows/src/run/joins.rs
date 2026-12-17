use std::collections::{BTreeMap, btree_map::Entry};

use serde_json::Value;

use crate::{Error, ErrorCode, Message, Plan};

/// A completed join stays closed for the rest of the run.
#[derive(Default)]
pub(super) struct Joins(BTreeMap<usize, Group>);

enum Group {
    Waiting(Parts),
    Done,
}

struct Parts {
    payloads: Vec<Option<Value>>,
    metadata: BTreeMap<String, Value>,
    remaining: usize,
    bytes: usize,
}

impl Joins {
    pub(super) fn push(
        &mut self,
        target: usize,
        slot: usize,
        width: usize,
        message: Message,
        bytes: usize,
    ) -> Result<Option<(Message, usize)>, Error> {
        let (payload, metadata) = message.into_parts();
        let group = match self.0.entry(target) {
            Entry::Vacant(entry) => entry.insert(Group::Waiting(Parts {
                payloads: vec![None; width],
                metadata,
                remaining: width,
                bytes: 0,
            })),
            Entry::Occupied(entry) => {
                if let Group::Waiting(parts) = entry.get()
                    && parts.metadata != metadata
                {
                    return Err(Error::new(
                        ErrorCode::Join,
                        "join inputs have different metadata",
                    ));
                }
                entry.into_mut()
            }
        };
        group.add(slot, payload, bytes)
    }

    pub(super) fn finish(self, plan: &Plan) -> Result<(), Error> {
        for (target, group) in self.0 {
            if let Group::Waiting(parts) = group {
                let missing = parts.missing(plan, target);
                return Err(Error::new(
                    ErrorCode::Join,
                    format!("join missing inputs from {missing}"),
                )
                .at_node(&plan.nodes[target].id));
            }
        }
        Ok(())
    }
}

impl Group {
    fn add(
        &mut self,
        slot: usize,
        payload: Value,
        bytes: usize,
    ) -> Result<Option<(Message, usize)>, Error> {
        let Self::Waiting(parts) = self else {
            return Err(duplicate());
        };
        if parts.payloads[slot].is_some() {
            return Err(duplicate());
        }
        parts.payloads[slot] = Some(payload);
        // Each part is already reserved against the run's checked buffer budget.
        parts.bytes += bytes;
        parts.remaining -= 1;
        if parts.remaining != 0 {
            return Ok(None);
        }
        let payloads = std::mem::take(&mut parts.payloads)
            .into_iter()
            .flatten()
            .collect();
        let message =
            Message::with_metadata(Value::Array(payloads), std::mem::take(&mut parts.metadata));
        let held = parts.bytes;
        *self = Self::Done;
        Ok(Some((message, held)))
    }
}

impl Parts {
    fn missing(&self, plan: &Plan, target: usize) -> String {
        let mut names = vec![None; self.payloads.len()];
        for (&source, &slot) in &plan.joins[&target] {
            if self.payloads[slot].is_none() {
                names[slot] = Some(plan.nodes[source].id.as_str());
            }
        }
        names.into_iter().flatten().collect::<Vec<_>>().join(", ")
    }
}

fn duplicate() -> Error {
    Error::new(
        ErrorCode::Join,
        "join received more than one message from a source",
    )
}
