//! Compatibility with saved TeamWorkloop fields. Only callers that know the
//! field's meaning request these conversions. Arbitrary log entries, including
//! user lists starting with the same symbols, must always round trip unchanged.
use super::{RbelHost, Value};

pub fn bind(host: &mut RbelHost) {
    host.bind_value("room/saved-time", |value| saved_time(value, false));
    host.bind_value("room/saved-interval", |value| saved_time(value, true));
    host.bind_value("room/time-digits", time_digits);
    host.bind_value("room/message-files", message_files);
    host.bind_value("room/work-updates", |value| unmark(value, false));
}

// Old readers expect all intervals and times outside the unary range
// as decimal text with a number marker.
fn saved_time(value: Value, interval: bool) -> Result<Value, String> {
    let digits = value.integer_text().ok_or("expected a whole time")?;
    if !interval
        && digits
            .parse::<i64>()
            .is_ok_and(|n| n.unsigned_abs() <= 65535)
    {
        return Ok(value);
    }
    Ok(Value::list(vec![
        Value::symbol("number"),
        Value::text(&digits),
    ]))
}

fn time_digits(value: Value) -> Result<Value, String> {
    match value.items()?.as_slice() {
        [tag, digits] if tag.as_symbol() == Some("number") && digits.is_text() => {
            Ok(digits.clone())
        }
        _ => Err("invalid saved time".into()),
    }
}

fn unmark(value: Value, rows: bool) -> Result<Value, String> {
    let items = value.items()?;
    if items.first().and_then(Value::as_symbol) != Some("array") {
        return Ok(value);
    }
    let fields = items.into_iter().skip(1);
    if rows {
        return fields
            .map(|row| unmark(row, false))
            .collect::<Result<_, _>>()
            .map(Value::list);
    }
    Ok(Value::list(fields.collect()))
}

fn message_files(value: Value) -> Result<Value, String> {
    unmark(value, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_old_collection_markers_are_removed() {
        let row = Value::list(vec![Value::symbol("array"), Value::text("file")]);
        let files = message_files(Value::list(vec![Value::symbol("array"), row])).unwrap();
        assert_eq!(
            files.items().unwrap()[0].items().unwrap()[0]
                .as_text()
                .unwrap(),
            "file"
        );
        let work = Value::list(vec![Value::symbol("array"), Value::text("work-v1")]);
        let plain = unmark(work, false).unwrap();
        assert_eq!(
            unmark(plain, false).unwrap().items().unwrap()[0]
                .as_text()
                .unwrap(),
            "work-v1"
        );
    }

    #[test]
    fn short_intervals_keep_the_old_spelling() {
        let short = Value::small_integer(10).unwrap();
        assert_eq!(
            saved_time(short.clone(), false)
                .unwrap()
                .integer_text()
                .unwrap(),
            "10"
        );
        let saved = saved_time(short, true).unwrap();
        assert_eq!(time_digits(saved).unwrap().as_text().unwrap(), "10");
        assert!(time_digits(Value::list(vec![Value::symbol("number")])).is_err());
    }
}
