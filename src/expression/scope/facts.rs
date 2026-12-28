use std::collections::HashMap;

use crate::Fact;

/// The current candidate can be replaced without rebuilding the prefix.
#[derive(Debug, Default)]
pub(super) enum Facts<'a> {
    #[default]
    Empty,
    One(&'a str, &'a Fact),
    Pair([(&'a str, &'a Fact); 2]),
    Many(HashMap<&'a str, &'a Fact>),
}

impl<'a> Facts<'a> {
    pub(super) fn new(width: usize) -> Self {
        match width {
            0 | 1 => Self::Empty,
            _ => Self::Many(HashMap::with_capacity(width)),
        }
    }

    pub(super) fn insert(&mut self, name: &'a str, fact: &'a Fact) {
        match self {
            Self::Empty => *self = Self::One(name, fact),
            Self::One(key, current) if *key == name => *current = fact,
            Self::One(key, current) => {
                *self = Self::Pair([(*key, *current), (name, fact)]);
            }
            Self::Pair(entries) => {
                if let Some((_, current)) = entries.iter_mut().find(|(key, _)| *key == name) {
                    *current = fact;
                } else {
                    *self = Self::Many(HashMap::from([entries[0], entries[1], (name, fact)]));
                }
            }
            Self::Many(map) => {
                map.insert(name, fact);
            }
        }
    }

    pub(super) fn get(&self, name: &str) -> Option<&'a Fact> {
        match self {
            Self::Empty => None,
            Self::One(key, fact) => (*key == name).then_some(*fact),
            Self::Pair(entries) => entries
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, fact)| *fact),
            Self::Many(map) => map.get(name).copied(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Facts;
    use crate::Fact;
    use serde_json::json;

    #[test]
    fn replacing_a_candidate_keeps_the_prefix_intact() {
        let [user, first, next] =
            ["user", "first", "next"].map(|id| Fact::new("item", id, json!({})));
        let mut facts = Facts::default();
        assert_eq!(facts.get("u"), None);
        facts.insert("u", &first);
        facts.insert("u", &user);
        assert!(matches!(facts, Facts::One("u", _)));
        facts.insert("o", &first);
        facts.insert("o", &next);
        assert_eq!(facts.get("u"), Some(&user));
        assert_eq!(facts.get("o"), Some(&next));
        assert!(matches!(facts, Facts::Pair(_)));
        facts.insert("u", &first);
        facts.insert("third", &user);
        assert!(matches!(facts, Facts::Many(_)));
        assert_eq!(facts.get("u"), Some(&first));
        assert_eq!(facts.get("o"), Some(&next));
        assert_eq!(facts.get("third"), Some(&user));
    }
}
