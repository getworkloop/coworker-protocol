//! Build one index for all keys in a pinned, newest-first relation.
//! No row or lookup result survives the synchronous projection.
use super::RbelValue as V;
use std::collections::HashMap;

pub struct VersionedRows<'a> {
    rows: HashMap<(&'a str, u64), V>,
}

impl<'a> VersionedRows<'a> {
    /// Select the first eligible version of each (namespace, kind, ordinal)
    /// before the caller checks visibility. Never search past a denied row.
    pub fn build(rows: &V, space: &str, kinds: &[&'a str], checkpoint: u64) -> Option<Self> {
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if !crate::eval::planner::enabled() {
            return None;
        }
        let mut index = HashMap::new();
        for row in rows.bounded_items(65536)? {
            let fields = row.bounded_items(4)?;
            let [key, version, _, _] = fields.as_slice() else {
                return None;
            };
            // Symbols, dotted keys and other arities cannot match a triple.
            let Some(parts) = key.bounded_items(3) else {
                continue;
            };
            let [ns, kind, id] = parts.as_slice() else {
                continue;
            };
            if ns.as_symbol() != Some(space) {
                continue;
            }
            let Some(&kind) = kinds.iter().find(|&&k| kind.as_symbol() == Some(k)) else {
                continue;
            };
            let slot = (kind, id.ordinal()?);
            if !index.contains_key(&slot) && version.ordinal()? <= checkpoint {
                index.insert(slot, row);
            }
        }
        Some(Self { rows: index })
    }

    pub fn get(&self, kind: &'a str, id: u64) -> Option<&V> {
        self.rows.get(&(kind, id))
    }
}

impl V {
    pub fn bounded_items(&self, limit: usize) -> Option<Vec<Self>> {
        let mut v = self.0.clone();
        let mut out = Vec::new();
        while let crate::Value::Pair(cell) = v {
            if out.len() == limit {
                return None;
            }
            let (item, next) = cell.borrow().clone();
            out.push(Self(item));
            v = next;
        }
        matches!(v, crate::Value::Nil).then_some(out)
    }

    pub fn ordinal(&self) -> Option<u64> {
        let parts = self.bounded_items(5)?;
        if parts.len() == 5 {
            return self.integer_text()?.parse().ok();
        }
        let [lit, num, real, imag] = parts.as_slice() else {
            return None;
        };
        if lit.as_symbol()? != "lit" || num.as_symbol()? != "num" {
            return None;
        }
        let magnitude = |value: &V| {
            let fields = value.bounded_items(3)?;
            let [sign, digits, unit] = fields.as_slice() else {
                return None;
            };
            if sign.as_symbol()? != "+"
                || !matches!(unit.bounded_items(1)?.as_slice(), [one] if one.as_symbol()==Some("t"))
            {
                return None;
            }
            let mut cursor = digits.0.clone();
            let mut n = 0;
            while let crate::Value::Pair(cell) = cursor {
                let pair = cell.borrow();
                if n == 65535 || !matches!(&pair.0,crate::Value::Symbol(s) if s.as_ref()=="t") {
                    return None;
                }
                cursor = pair.1.clone();
                n += 1;
            }
            matches!(cursor, crate::Value::Nil).then_some(n)
        };
        if magnitude(imag)? != 0 {
            return None;
        }
        magnitude(real)
    }
}
