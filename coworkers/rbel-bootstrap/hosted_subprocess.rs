// Keep process and pipe identities in the VM. Only the host sees OS resources.
// The wire format uses strings, including for handles and remaining milliseconds.
use super::*;
use crate::streams::Streams;

pub(crate) fn call(op: &str, args: &[&str]) -> Result<Value, String> {
    let request = list(std::iter::once(op).chain(args.iter().copied()).map(text_value));
    crate::wasm_host::call("subprocess", request)
}

fn launch(streams: &mut Streams, args: &[Value]) -> Result<Value, String> {
    let mut words = Vec::new();
    for mode in &args[..3] {
        words.push(match mode {
            Value::Nil => "pipe".to_owned(),
            Value::Symbol(s) if s.as_ref() == "inherit" => "inherit".to_owned(),
            _ => return Err("hosted subprocess expects nil or inherit".into()),
        });
    }
    for word in &args[3..] {
        words.push(bel_text(word.clone())?);
    }
    let args = words.iter().map(String::as_str).collect::<Vec<_>>();
    let response = proper_list(call("start", &args)?)?;
    let [process, out, input, err] = response.as_slice() else {
        return Err("invalid subprocess handles".into());
    };
    Ok(list([
        Value::Process(Rc::new(Process {
            host_id: bel_text(process.clone())?,
        })),
        streams.host_pipe(bel_text(out.clone())?, true)?,
        streams.host_pipe(bel_text(input.clone())?, false)?,
        streams.host_pipe(bel_text(err.clone())?, true)?,
    ]))
}

fn read(key: &str, deadline: &Value) -> Result<Value, String> {
    let ms = match deadline {
        Value::Nil => String::new(),
        Value::Deadline(end) => end
            .saturating_duration_since(Instant::now())
            .as_millis()
            .to_string(),
        _ => return Err("expected deadline or nil".into()),
    };
    let result = call("read-line", &[key, &ms])?;
    // A completed line is a one-item list, even if its text is "eof".
    // Status strings are bare character lists.
    if let [line @ (Value::Pair(_) | Value::Nil)] = proper_list(result.clone())?.as_slice() {
        return Ok(line.clone());
    }
    match bel_text(result)?.as_str() {
        "pending" => Ok(symbol("pending")),
        "timeout" => Ok(symbol("timeout")),
        "eof" => Ok(Value::Nil),
        _ => Err("invalid pipe response".into()),
    }
}

pub(super) fn dispatch(streams: &mut Streams, fields: &[Value]) -> Option<Result<Value, String>> {
    let [Value::Symbol(op), args @ ..] = fields else {
        return None;
    };
    Some(match (op.as_ref(), args) {
        ("start", args) if args.len() >= 4 => launch(streams, args),
        ("read-line", [Value::Stream(id), deadline]) => {
            let (key, input) = streams.hosted.get(id)?;
            if !input {
                return Some(Err("expected an input stream".into()));
            }
            read(key, deadline)
        }
        ("status", [Value::Process(p)]) => call("status", &[&p.host_id]).and_then(|v| {
            let status = bel_text(v)?;
            if status == "running" {
                return Ok(Value::Nil);
            }
            let code = status.parse::<u32>().map_err(|_| "invalid exit code")?;
            Ok(list([symbol("exit"), unsigned_value(code)]))
        }),
        ("kill", [Value::Process(p), force]) => {
            let signal = if matches!(force, Value::Nil) {
                "SIGINT"
            } else {
                "SIGKILL"
            };
            call("kill", &[&p.host_id, signal]).map(|_| Value::Nil)
        }
        ("wait", [Value::Process(p)]) => call("wait", &[&p.host_id]).and_then(|v| {
            Ok(if bel_text(v)? == "pending" {
                symbol("pending")
            } else {
                Value::Nil
            })
        }),
        _ => return None,
    })
}
