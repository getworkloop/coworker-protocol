use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::time::Duration;

fn send(client: &Client, url: &str, key: &str, body: &Value) -> Result<Value, String> {
    let response = client.post(url).bearer_auth(key).json(body).send()
        .map_err(|error| format!("HTTP request failed: {error}"))?;
    let status = response.status();
    if !status.is_success() { return Err(format!("HTTP request returned {status}")); }
    response.json().map_err(|error| format!("invalid JSON response: {error}"))
}

fn main() -> Result<(), String> {
    let key = std::env::var("OPENROUTER_API_KEY").map_err(|_| "OPENROUTER_API_KEY is required")?;
    let client = Client::builder().timeout(Duration::from_secs(120)).build().map_err(|e| e.to_string())?;
    let mut host = rbel_host::RbelHost::new()?;
    let model_key = key.clone();
    let model_client = client.clone();
    host.bind("http", move |request| {
        let v: Value = serde_json::from_str(request).map_err(|e| e.to_string())?;
        let endpoint = v.get("endpoint").and_then(Value::as_str).ok_or("missing endpoint")?;
        if !["https://openrouter.ai/api/v1/responses", "https://openrouter.ai/api/alpha/decisions"].contains(&endpoint) {
            return Err("unsupported endpoint".into());
        }
        let body = v.get("body").ok_or("missing body")?;
        send(&model_client, endpoint, &model_key, body).and_then(|r| serde_json::to_string(&r).map_err(|e| e.to_string()))
    });
    let mode = std::env::args().nth(1).ok_or("expected responses or decisions")?;
    if mode != "responses" && mode != "decisions" { return Err("expected responses or decisions".into()); }
    let expression = if mode == "responses" {
        host.load_document(std::path::Path::new("areas/cwr/adapters/openresponses.rbel.md"))?;
        "(cwr/adapters/openresponses/create \"https://openrouter.ai/api/v1/responses\" \"openai/gpt-6-luna\" \"Reply with exactly OK.\")".to_string()
    } else {
        host.load_document(std::path::Path::new("areas/cwr/adapters/openrouter-decisions.rbel.md"))?;
        let request = json!({
            "model": "typesafe/jev-1.14-20261014",
            "state": {"text": "The package is ready for delivery."},
            "questions": {"ready": {"type": "choice", "instructions": "Is the package ready for delivery?",
                "criteria": {"yes": "The package is ready.", "no": "The package is not ready."}}}
        });
        let encoded = serde_json::to_string(&request.to_string()).map_err(|e| e.to_string())?;
        format!("(cwr/adapters/openrouter/request--decisions \"https://openrouter.ai/api/alpha/decisions\" (deprecated/json/decode {encoded}))")
    };
    let response = host.eval_json(&expression)?;
    let response: Value = serde_json::from_str(&response).map_err(|e| e.to_string())?;
    if mode == "decisions" {
        let choice = response.pointer("/answers/ready/choice").and_then(Value::as_str).ok_or("missing decision")?;
        if !["yes", "no"].contains(&choice) { return Err("invalid decision".into()); }
        println!("DECISIONS_OK {choice}");
    } else {
        let output = response.get("output").and_then(Value::as_array).ok_or("missing response output")?;
        if output.is_empty() { return Err("empty response output".into()); }
        println!("RESPONSES_OK items={}", output.len());
    }
    Ok(())
}
