use std::fmt;
use std::rc::Rc;

use super::FactHandle;

/// Keep the newest binding inline. Only siblings need a shared predecessor.
#[derive(Clone, Default)]
pub(in crate::runtime) struct Row<'a>(Option<Link<'a>>);

#[derive(Clone)]
struct Link<'a> {
    name: &'a str,
    handle: FactHandle,
    parent: Option<Rc<Link<'a>>>,
    len: usize,
}

impl<'a> Row<'a> {
    /// Reuse one parent for all accepted candidates. A miss allocates nothing.
    pub(in crate::runtime) fn extend(&self, name: &'a str) -> impl FnMut(FactHandle) -> Self + '_ {
        let mut parent = None;
        let len = self.len() + 1;
        move |handle| {
            if parent.is_none() {
                parent = self.0.clone().map(Rc::new);
            }
            Self(Some(Link {
                name,
                handle,
                parent: parent.clone(),
                len,
            }))
        }
    }

    pub(in crate::runtime) fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |link| link.len)
    }

    pub(in crate::runtime) fn get(&self, name: &str) -> Option<FactHandle> {
        self.iter()
            .find_map(|(key, handle)| (key == name).then_some(handle))
    }

    pub(in crate::runtime) fn iter(&self) -> impl Iterator<Item = (&'a str, FactHandle)> + '_ {
        std::iter::successors(self.0.as_ref(), |link| link.parent.as_deref())
            .map(|link| (link.name, link.handle))
    }
}

impl fmt::Debug for Row<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl Drop for Link<'_> {
    fn drop(&mut self) {
        // Stop at the first shared ancestor. Never recurse through a wide rule.
        let mut parent = self.parent.take();
        while let Some(mut link) = parent.and_then(Rc::into_inner) {
            parent = link.parent.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Rc, Row};
    use crate::Fact;
    use crate::runtime::memory::Memory;
    use serde_json::json;

    #[test]
    fn siblings_share_only_the_prefix() {
        let memory = Memory::new(
            ["root", "a", "b"]
                .map(|id| Fact::new("item", id, json!({})))
                .into(),
        );
        let handles = memory.candidate_handles("item");
        let prefix = Row::default().extend("root")(handles[0]);
        let [a, b] = [handles[1], handles[2]].map(prefix.extend("child"));
        assert_eq!(prefix.get("child"), None);
        let left = a.0.as_ref().unwrap().parent.as_ref().unwrap();
        let right = b.0.as_ref().unwrap().parent.as_ref().unwrap();
        assert!(Rc::ptr_eq(left, right));
        assert_eq!(a.get("child"), Some(handles[1]));
        drop(a);
        drop(prefix);
        assert_eq!(b.get("root"), Some(handles[0]));
        assert_eq!(b.get("child"), Some(handles[2]));
    }

    #[test]
    fn long_prefixes_release_on_a_small_stack() {
        std::thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(|| {
                let memory = Memory::new(vec![Fact::new("item", "one", json!({}))]);
                let handle = memory.candidate_handles("item")[0];
                let names = (0..32_768).map(|i| format!("p{i}")).collect::<Vec<_>>();
                let prefix = names
                    .iter()
                    .fold(Row::default(), |row, name| row.extend(name)(handle));
                let [first, second] = [handle; 2].map(prefix.extend("last"));
                drop(prefix);
                drop(first);
                assert_eq!(second.get("p0"), Some(handle));
                assert_eq!(second.iter().count(), names.len() + 1);
                drop(second);
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
