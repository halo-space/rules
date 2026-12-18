use std::collections::HashMap;

use super::FactHandle;

#[derive(Debug, Default)]
pub(super) struct Types(HashMap<String, Vec<FactHandle>>);

impl Types {
    pub(super) fn push(&mut self, kind: &str, handle: FactHandle) {
        if let Some(handles) = self.0.get_mut(kind) {
            handles.push(handle);
        } else {
            self.0.insert(kind.to_owned(), vec![handle]);
        }
    }

    pub(super) fn get(&self, kind: &str) -> &[FactHandle] {
        self.0.get(kind).map_or(&[], Vec::as_slice)
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(super) fn remove(&mut self, kind: &str, handle: FactHandle) -> Option<()> {
        let handles = self.0.get_mut(kind)?;
        let index = handles.binary_search(&handle).ok()?;
        handles.remove(index);
        if handles.is_empty() {
            self.0.remove(kind);
        }
        Some(())
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(super) fn restore(&mut self, kind: &str, handle: FactHandle) -> bool {
        let handles = self.0.entry(kind.to_owned()).or_default();
        let Err(index) = handles.binary_search(&handle) else {
            return false;
        };
        handles.insert(index, handle);
        true
    }
}
