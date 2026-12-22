mod http;
mod schema;
#[cfg(test)]
mod tests;

use http::{fields, Reply, Request};
use rbel_host::RbelHost;
use reqwest::{blocking::Client, Method, StatusCode};
use std::{path::Path, time::Duration};

const RESPONSES: &str = "https://openrouter.ai/api/v1/responses";
const DECISIONS: &str = "https://openrouter.ai/api/alpha/decisions";

fn run(
    root: &Path,
    mode: &str,
    send: impl Fn(Request) -> Result<Reply, String> + 'static,
) -> Result<String, String> {
    let expression = match mode {
        "responses" => "(ask-for-ok)",
        "decisions" => "(decide-delivery)",
        _ => return Err("expected responses or decisions".into()),
    };
    let mut host = RbelHost::new()?;
    http::bind(&mut host, send);
    host.load_document(&root.join("coworkers/rbel-host/http.rbel.md"))?;
    host.load_document(&root.join("coworkers/rbel-host/decisions.rbel.md"))?;
    let response = fields(&host.eval_value(expression)?)?;
    let status = response
        .get("status")
        .and_then(|value| value.integer_text())
        .and_then(|text| text.parse::<StatusCode>().ok())
        .ok_or("missing HTTP status")?;
    if !status.is_success() {
        return Err(format!("HTTP request returned {status}"));
    }
    let body = fields(response.get("body").ok_or("missing HTTP body")?)?;
    if mode == "responses" {
        let output = body
            .get("output")
            .ok_or("missing response output")?
            .items()?;
        if output.is_empty() {
            return Err("empty response output".into());
        }
        Ok(format!("RESPONSES_OK items={}", output.len()))
    } else {
        let answers = fields(body.get("answers").ok_or("missing decision")?)?;
        let ready = fields(answers.get("ready").ok_or("missing decision")?)?;
        let choice = ready.get("choice").ok_or("missing decision")?.as_text()?;
        if !matches!(choice.as_str(), "yes" | "no") {
            return Err("invalid decision".into());
        }
        Ok(format!("DECISIONS_OK {choice}"))
    }
}

fn main() -> Result<(), String> {
    let key = std::env::var("OPENROUTER_API_KEY").map_err(|_| "OPENROUTER_API_KEY is required")?;
    let mode = std::env::args()
        .nth(1)
        .ok_or("expected responses or decisions")?;
    let client = Client::builder()
        .timeout(Duration::from_secs(120))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())?;
    let result = run(Path::new("."), &mode, move |request| {
        if request.method != Method::POST || !matches!(request.url.as_str(), RESPONSES | DECISIONS)
        {
            return Err("unsupported endpoint".into());
        }
        if request
            .headers
            .keys()
            .any(|key| key != reqwest::header::CONTENT_TYPE)
        {
            return Err("unsupported OpenRouter header".into());
        }
        http::send(request.build(&client).bearer_auth(&key))
    })?;
    println!("{result}");
    Ok(())
}
