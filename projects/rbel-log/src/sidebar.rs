//! Fuse the two ordinal joins for the pinned reader. Unsupported shapes
//! decline the whole projection so the RBEL plan can replay it unchanged.
use super::{RbelHost, Value as V};
use rbel_host::VersionedRows;

pub fn bind(host: &mut RbelHost) {
    host.bind_value("room/sidebar-join", |args| {
        Ok(project(args).unwrap_or_else(|| V::list(vec![])))
    });
}

fn field(data: &V, key: &str) -> Option<V> {
    for pair in data.bounded_items(128)? {
        let pair = pair.bounded_items(2)?;
        let [name, value] = pair.as_slice() else {
            return None;
        };
        if name.as_symbol()? == key {
            return Some(value.clone());
        }
    }
    Some(V::list(vec![]))
}

fn empty(v: &V) -> bool {
    v.bounded_items(0).is_some()
}

fn project(args: V) -> Option<V> {
    let args = args.bounded_items(7)?;
    let [rows, space, actor, at, directory, member, cutoff] = args.as_slice() else {
        return None;
    };
    let space = space.as_symbol()?;
    let actor = actor.as_symbol()?;
    let member = member.as_text().ok()?;
    let index = VersionedRows::build(rows, space, &["conversation", "message"], at.ordinal()?)?;
    // Only these two record kinds use plain reader membership. Outcomes
    // and coworker versions must stay on the general CWR path.
    let read = |kind, id| -> Option<Option<V>> {
        let Some(row) = index.get(kind, id) else {
            return Some(None);
        };
        let row = row.bounded_items(4)?;
        for name in row[2].bounded_items(256)? {
            if name.as_symbol()? == actor {
                return Some(Some(row[3].clone()));
            }
        }
        Some(None)
    };
    let mut result = vec![];
    for entry in directory.bounded_items(4096)? {
        let columns = entry.bounded_items(16)?;
        let [room, _, parent, source, ..] = columns.as_slice() else {
            return None;
        };
        let Some(thread) = read("conversation", room.ordinal()?)? else {
            continue;
        };
        let mut visible = V::list(vec![]);
        let mut origin = V::list(vec![]);
        if source.ordinal()? > 0 && parent.ordinal()? > 0 {
            if let Some(data) = read("conversation", parent.ordinal()?)? {
                if !empty(&data) {
                    visible = V::symbol("t");
                    if let Some(message) = read("message", source.ordinal()?)? {
                        origin = field(&message, "conversation_ref")?;
                    }
                }
            }
        }
        let mut since = None;
        if !empty(cutoff) {
            let value = field(&thread, cutoff.as_symbol()?)?;
            if !empty(&value) {
                since = Some(value.ordinal()?);
            }
        }
        let mut count = 0;
        let mut newest = None;
        let mut other = None;
        for key in field(&thread, "message_refs")?
            .bounded_items(65535)?
            .into_iter()
            .rev()
        {
            let key = key.bounded_items(3)?;
            let [ns, kind, id] = key.as_slice() else {
                return None;
            };
            if ns.as_symbol()? != space || kind.as_symbol()? != "message" {
                return None;
            }
            let n = id.ordinal()?;
            if n == 0 {
                return None;
            }
            if since.is_some_and(|limit| n <= limit) {
                continue;
            }
            count += 1;
            if other.is_none() {
                let message = read("message", n)??;
                if field(&message, "author_ref")?.as_symbol()? != member {
                    other = Some(id.clone());
                }
                if newest.is_none() {
                    newest = Some((id.clone(), message));
                }
            }
        }
        let zero = V::small_integer(0)?;
        let (latest, message) = newest.unwrap_or_else(|| (zero.clone(), V::list(vec![])));
        result.push(V::list(vec![
            entry,
            visible,
            origin,
            V::small_integer(count)?,
            latest,
            other.unwrap_or(zero),
            message,
        ]));
    }
    Some(V::list(vec![V::list(result)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(i: i64) -> V {
        V::small_integer(i).unwrap()
    }
    fn key(kind: &str, id: i64) -> V {
        V::list(vec![V::symbol("space"), V::symbol(kind), n(id)])
    }
    fn record(k: V, version: i64, reader: &str, field: &str, value: V) -> V {
        V::list(vec![
            k,
            n(version),
            V::list(vec![V::symbol(reader)]),
            V::list(vec![V::list(vec![V::symbol(field), value])]),
        ])
    }

    #[test]
    fn select_version_before_audience_and_keep_directory_order() {
        let thread = |id, at, reader| {
            record(
                key("conversation", id),
                at,
                reader,
                "message_refs",
                V::list(vec![key("message", 3), key("message", 4)]),
            )
        };
        let rows = V::list(vec![
            thread(1, 6, "me"),
            thread(1, 5, "other"),
            thread(1, 1, "me"),
            thread(2, 2, "me"),
            record(key("message", 3), 3, "me", "author_ref", V::symbol("other")),
            record(key("message", 4), 4, "me", "author_ref", V::symbol("me")),
        ]);
        let entry = |id| V::list(vec![n(id), V::text("room"), n(0), n(0)]);
        let run = |at| {
            project(V::list(vec![
                rows.clone(),
                V::symbol("space"),
                V::symbol("me"),
                n(at),
                V::list(vec![entry(2), entry(1), entry(2)]),
                V::text("me"),
                V::list(vec![]),
            ]))
            .unwrap()
            .items()
            .unwrap()[0]
                .items()
                .unwrap()
        };
        let at_five = run(5);
        assert_eq!(at_five.len(), 2);
        for row in at_five {
            let row = row.items().unwrap();
            assert_eq!(row[0].items().unwrap()[0].ordinal(), Some(2));
            assert_eq!(row[3].ordinal(), Some(2));
            assert_eq!(row[4].ordinal(), Some(4));
            assert_eq!(row[5].ordinal(), Some(3));
        }
        assert_eq!(run(4).len(), 3);
        assert_eq!(run(6).len(), 3);
    }

    #[test]
    fn honor_join_cutoff_and_decline_unreadable_required_messages() {
        let run = |cutoff| {
            let fields = V::list(vec![
                V::list(vec![
                    V::symbol("message_refs"),
                    V::list(vec![key("message", 3), key("message", 4)]),
                ]),
                V::list(vec![V::symbol("joined"), n(cutoff)]),
            ]);
            let rows = V::list(vec![
                V::list(vec![
                    key("conversation", 2),
                    n(4),
                    V::list(vec![V::symbol("me")]),
                    fields,
                ]),
                record(
                    key("conversation", 1),
                    1,
                    "other",
                    "message_refs",
                    V::list(vec![]),
                ),
                record(
                    key("message", 3),
                    3,
                    "other",
                    "author_ref",
                    V::symbol("other"),
                ),
                record(key("message", 4), 4, "me", "author_ref", V::symbol("me")),
            ]);
            project(V::list(vec![
                rows,
                V::symbol("space"),
                V::symbol("me"),
                n(4),
                V::list(vec![V::list(vec![n(2), V::text("room"), n(1), n(3)])]),
                V::text("me"),
                V::symbol("joined"),
            ]))
        };
        assert!(run(2).is_none());
        let joined = run(3).unwrap().items().unwrap();
        let row = joined[0].items().unwrap()[0].items().unwrap();
        assert!(empty(&row[1]) && empty(&row[2]));
        assert_eq!(row[3].ordinal(), Some(1));
        assert_eq!(row[4].ordinal(), Some(4));
        assert_eq!(row[5].ordinal(), Some(0));
    }
}
