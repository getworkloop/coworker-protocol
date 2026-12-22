use rbel_host::{RbelHost, RbelValue};
use reqwest::{blocking::Client, header::CONTENT_TYPE};
use std::{path::Path, time::Duration};

const RESPONSES: &str = "https://openrouter.ai/api/v1/responses";
const DECISIONS: &str = "https://openrouter.ai/api/alpha/decisions";

// The shared CWR adapters use tagged objects for HTTP requests and replies.
fn members(value: &RbelValue, kind: &str) -> Option<impl ExactSizeIterator<Item = RbelValue>> {
    let mut items = value.items().ok()?.into_iter();
    (items.next()?.as_symbol()? == kind).then_some(items)
}

fn field(value: &RbelValue, name: &str) -> Option<RbelValue> {
    let entries = members(value, "object")?;
    for entry in entries {
        let pair = entry.items().ok()?;
        let [key, value] = pair.as_slice() else {
            return None;
        };
        if key.as_text().ok()? == name {
            return Some(value.clone());
        }
    }
    None
}

fn run(
    root: &Path,
    mode: &str,
    post: impl Fn(&str, String) -> Result<String, String> + 'static,
) -> Result<String, String> {
    let mut host = RbelHost::new()?;
    host.bind_value("http", move |request| {
        let endpoint = field(&request, "endpoint")
            .ok_or("missing endpoint")?
            .as_text()?;
        if !matches!(endpoint.as_str(), RESPONSES | DECISIONS) {
            return Err("unsupported endpoint".into());
        }
        let body = field(&request, "body").ok_or("missing body")?;
        let reply = post(&endpoint, body.to_json()?)?;
        RbelValue::from_json(&reply).map_err(|error| format!("invalid JSON response: {error}"))
    });

    match mode {
        "responses" => {
            host.load_document(&root.join("areas/cwr/adapters/openresponses.rbel.md"))?;
            let response = host.eval_value(
                r#"(cwr/adapters/openresponses/create
                     "https://openrouter.ai/api/v1/responses"
                     "openai/gpt-6-luna" "Reply with exactly OK.")"#,
            )?;
            let items = field(&response, "output")
                .and_then(|output| members(&output, "array"))
                .ok_or("missing response output")?;
            if items.len() == 0 {
                return Err("empty response output".into());
            }
            Ok(format!("RESPONSES_OK items={}", items.len()))
        }
        "decisions" => {
            host.load_document(&root.join("areas/cwr/adapters/openrouter-decisions.rbel.md"))?;
            host.load_document(&root.join("coworkers/rbel-host/decisions.rbel.md"))?;
            let response = host.eval_value("(decide-delivery)")?;
            let choice = field(&response, "answers")
                .and_then(|answers| field(&answers, "ready"))
                .and_then(|ready| field(&ready, "choice"))
                .and_then(|choice| choice.as_text().ok())
                .ok_or("missing decision")?;
            if !matches!(choice.as_str(), "yes" | "no") {
                return Err("invalid decision".into());
            }
            Ok(format!("DECISIONS_OK {choice}"))
        }
        _ => Err("expected responses or decisions".into()),
    }
}

fn main() -> Result<(), String> {
    let key = std::env::var("OPENROUTER_API_KEY").map_err(|_| "OPENROUTER_API_KEY is required")?;
    let mode = std::env::args()
        .nth(1)
        .ok_or("expected responses or decisions")?;
    let client = Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;
    let result = run(Path::new("."), &mode, move |url, body| {
        let response = client
            .post(url)
            .bearer_auth(&key)
            .header(CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .map_err(|error| format!("HTTP request failed: {error}"))?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("HTTP request returned {status}"));
        }
        let bytes = response.bytes().map_err(|e| e.to_string())?;
        String::from_utf8(bytes.to_vec()).map_err(|e| format!("invalid JSON response: {e}"))
    })?;
    println!("{result}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn example(mode: &'static str, reply: &'static str) -> Result<String, String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        run(&root, mode, move |endpoint, body| {
            let expected = match (mode, endpoint) {
                ("responses", RESPONSES) => json!({
                    "model": "openai/gpt-6-luna",
                    "input": "Reply with exactly OK."
                }),
                ("decisions", DECISIONS) => json!({
                    "model": "typesafe/jev-1.14-20261014",
                    "state": {"text": "The package is ready for delivery."},
                    "questions": {"ready": {
                        "type": "choice",
                        "instructions": "Is the package ready for delivery?",
                        "criteria": {"yes": "The package is ready.", "no": "The package is not ready."}
                    }}
                }),
                _ => panic!("unexpected endpoint"),
            };
            assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), expected);
            Ok(reply.to_owned())
        })
    }

    #[test]
    fn responses() {
        assert_eq!(
            example("responses", r#"{"output":[{"id":"1"},{"id":"2"}]}"#).unwrap(),
            "RESPONSES_OK items=2"
        );
        assert!(example("responses", "not JSON")
            .unwrap_err()
            .contains("invalid JSON response"));
        assert_eq!(
            example("responses", r#"{"output":false}"#).unwrap_err(),
            "missing response output"
        );
        assert_eq!(
            example("responses", r#"{"output":[]}"#).unwrap_err(),
            "empty response output"
        );
        assert_eq!(
            example("responses", r#"{"output":{}}"#).unwrap_err(),
            "missing response output"
        );
    }

    #[test]
    fn decisions() {
        assert_eq!(
            example("decisions", r#"{"answers":{"ready":{"choice":"yes"}}}"#).unwrap(),
            "DECISIONS_OK yes"
        );
        assert_eq!(
            example("decisions", r#"{"answers":{"ready":{"choice":"no"}}}"#).unwrap(),
            "DECISIONS_OK no"
        );
        assert_eq!(
            example("decisions", r#"{"answers":{"ready":{"choice":"maybe"}}}"#).unwrap_err(),
            "invalid decision"
        );
        assert_eq!(example("decisions", "{}").unwrap_err(), "missing decision");
    }
}
