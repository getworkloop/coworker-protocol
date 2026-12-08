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
        if endpoint != "https://openrouter.ai/api/v1/responses" {
            return Err("unsupported endpoint".into());
        }
        let body = v.get("body").ok_or("missing body")?;
        send(&model_client, endpoint, &model_key, body).and_then(|r| serde_json::to_string(&r).map_err(|e| e.to_string()))
    });
    let decision_key = key;
    host.bind("openrouter.decisions", move |request| {
        let body: Value = serde_json::from_str(request).map_err(|e| e.to_string())?;
        send(&client, "https://openrouter.ai/api/alpha/decisions", &decision_key, &body)
            .and_then(|r| serde_json::to_string(&r).map_err(|e| e.to_string()))
    });
    let mode = std::env::args().nth(1).ok_or("expected responses or decisions")?;
    let (_name, request) = if mode == "responses" {
        ("http", json!({"endpoint":"https://openrouter.ai/api/v1/responses",
            "body":{"model":"openai/gpt-6-luna","input":"Reply with exactly OK."}}))
    } else if mode == "decisions" {
        ("openrouter.decisions", json!({"model":"typesafe/jev-1.14-20261014",
            "state":{"passage":"The team shipped the release."},
            "questions":{"voice":{"type":"choice","instructions":"Classify the grammatical voice.",
            "criteria":{"active":"The sentence is active.","passive":"The sentence is passive."}}}}))
    } else { return Err("expected responses or decisions".into()); };
    let request_json = serde_json::to_string(&request).map_err(|e| e.to_string())?;
    let _rbel_string = serde_json::to_string(&request_json).map_err(|e| e.to_string())?;
    let expression = if mode == "responses" {
        host.load_document(std::path::Path::new("areas/cwr/adapters/openresponses.rbel.md"))?;
        "(cwr/adapters/openresponses/create \"https://openrouter.ai/api/v1/responses\" \"openai/gpt-6-luna\" \"Reply with exactly OK.\")".to_string()
    } else {
        host.load_document(std::path::Path::new("projects/writing-graders/jev-grader.rbel.md"))?;
        "(writing/jev-call \"A coworker needs the result.\" \"The team shipped the release.\")".to_string()
    };
    let response = host.eval_json(&expression)?;
    let response: Value = serde_json::from_str(&response).map_err(|e| e.to_string())?;
    if mode == "decisions" {
        let choice = response.pointer("/answers/lead_with_purpose/choice").and_then(Value::as_str).ok_or("missing decision")?;
        if !["minus_one", "plus_one"].contains(&choice) { return Err("invalid decision".into()); }
        println!("DECISIONS_OK {choice}");
    } else {
        let output = response.get("output").and_then(Value::as_array).ok_or("missing response output")?;
        if output.is_empty() { return Err("empty response output".into()); }
        println!("RESPONSES_OK items={}", output.len());
    }
    Ok(())
}
