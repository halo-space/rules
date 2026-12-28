use std::collections::HashSet;

use super::{Hint, Kind, Scope, Shape};
use crate::Error;
use crate::expression::Expr;

impl<'a> Scope<'a> {
    pub(super) fn assignment(
        &mut self,
        target: Hint<'a>,
        expr: &Expr,
    ) -> Result<Option<(Kind, Kind)>, Error> {
        if target.item().kind() != Kind::Array {
            return Ok(target.mismatch(self.expr(expr)?));
        }

        // Check the expression before comparing types. Only declarations
        // can still be referenced by subsequent actions.
        let start = self.lists.len();
        let mismatch = self.capture(expr).map(|value| self.rows(target, value));
        self.lists.truncate(start);
        mismatch
    }

    fn rows(&self, mut target: Hint<'a>, value: Hint<'a>) -> Option<(Kind, Kind)> {
        let mut parents = Vec::new();
        let mut seen = HashSet::new();
        let mut items = std::slice::from_ref(&value).iter();
        loop {
            let Some(&item) = items.next() else {
                (target, items) = parents.pop()?;
                continue;
            };
            if let Shape::List {
                slot: Some(slot), ..
            } = item.shape
                && target.item().kind() == Kind::Array
            {
                // The same alias can appear at different target depths.
                if !seen.insert((slot, parents.len())) {
                    continue;
                }
                // Unknown rows provide no evidence. Keep mixed collections
                // dynamic and check independently typed rows in source order.
                let rows = &self.lists[slot];
                if rows
                    .iter()
                    .all(|row| matches!(row.kind(), Kind::Array | Kind::Unknown))
                {
                    parents.push((target, items));
                    target = target.item();
                    items = rows.iter();
                    continue;
                }
            }
            if let Some(conflict) = target.mismatch(item) {
                return Some(conflict);
            }
        }
    }
}
