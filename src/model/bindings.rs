use std::collections::HashMap;

/// Borrow names from the plan. Only distinct bindings need a hash table.
#[derive(Debug, Clone)]
pub(crate) enum Bindings<'a, T> {
    Empty,
    One(&'a str, T),
    Many(HashMap<&'a str, T>),
}

impl<'a, T: Copy> Bindings<'a, T> {
    pub(crate) fn insert(&mut self, name: &'a str, value: T) {
        match self {
            Self::Empty => *self = Self::One(name, value),
            Self::One(key, current) if *key == name => *current = value,
            Self::One(key, current) => {
                *self = Self::Many(HashMap::from([(*key, *current), (name, value)]));
            }
            Self::Many(map) => {
                map.insert(name, value);
            }
        }
    }

    pub(crate) fn get(&self, name: &str) -> Option<T> {
        match self {
            Self::Empty => None,
            Self::One(key, value) => (*key == name).then_some(*value),
            Self::Many(map) => map.get(name).copied(),
        }
    }

    pub(crate) fn visit<E>(&self, mut f: impl FnMut(&'a str, T) -> Result<(), E>) -> Result<(), E> {
        match self {
            Self::Empty => Ok(()),
            Self::One(key, value) => f(key, *value),
            Self::Many(map) => map.iter().try_for_each(|(&key, &value)| f(key, value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Bindings;
    use std::collections::BTreeMap;

    #[test]
    fn replacing_a_candidate_keeps_the_prefix_intact() {
        let mut prefix = Bindings::Empty;
        assert_eq!(prefix.get("user"), None);
        prefix.insert("user", 1);
        prefix.insert("user", 2);
        assert!(matches!(prefix, Bindings::One("user", 2)));

        let mut joined = prefix.clone();
        joined.insert("order", 3);
        joined.insert("order", 4);
        assert_eq!(prefix.get("order"), None);
        assert_eq!(joined.get("user"), Some(2));

        let mut seen = BTreeMap::new();
        joined
            .visit(|name, value| {
                assert!(seen.insert(name, value).is_none());
                Ok::<_, ()>(())
            })
            .unwrap();
        assert_eq!(seen, BTreeMap::from([("order", 4), ("user", 2)]));
    }
}
