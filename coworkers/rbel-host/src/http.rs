//! An HTTP capability with a host-supplied transport and destination policy.
use super::schema::Schema;
use rbel_host::{RbelHost, RbelValue as Value};
use reqwest::{
    blocking::{Client, RequestBuilder},
    header::{HeaderMap, HeaderName, CONTENT_TYPE},
    Method, StatusCode,
};
use std::collections::BTreeMap;

pub struct Request {
    pub method: Method,
    pub url: String,
    pub headers: HeaderMap,
    pub body: Option<String>,
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Request {
    pub fn build(self, client: &Client) -> RequestBuilder {
        let request = client.request(self.method, self.url).headers(self.headers);
        match self.body {
            Some(body) => request.body(body),
            None => request,
        }
    }
}

pub fn send(request: RequestBuilder) -> Result<Reply, String> {
    let response = request
        .send()
        .map_err(|error| format!("HTTP request failed: {error}"))?;
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.bytes().map_err(|e| e.to_string())?;
    let body = String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())?;
    Ok(Reply {
        status,
        headers,
        body,
    })
}

pub fn fields(record: &Value) -> Result<BTreeMap<String, Value>, String> {
    let mut fields = BTreeMap::new();
    for entry in record.items()? {
        let pair = entry.items()?;
        let [key, value] = pair.as_slice() else {
            return Err("expected a field".into());
        };
        let name = match key.as_symbol() {
            Some(name) => name.to_owned(),
            None => key.as_text()?,
        };
        if fields.insert(name, value.clone()).is_some() {
            return Err("duplicate field".into());
        }
    }
    Ok(fields)
}

fn request_headers(entries: Option<Value>) -> Result<HeaderMap, String> {
    let mut headers = HeaderMap::new();
    if let Some(entries) = entries {
        for entry in entries.items()? {
            let pair = entry.items()?;
            let [name, value] = pair.as_slice() else {
                return Err("invalid header".into());
            };
            let name = HeaderName::from_bytes(name.as_text()?.as_bytes())
                .map_err(|_| "invalid header name")?;
            headers.append(
                name,
                value
                    .as_text()?
                    .parse()
                    .map_err(|_| "invalid header value")?,
            );
        }
    }
    Ok(headers)
}

pub fn bind(host: &mut RbelHost, send: impl Fn(Request) -> Result<Reply, String> + 'static) {
    host.bind_value("http", move |request| {
        let mut args = fields(&request)?;
        let url = args.remove("url").ok_or("missing URL")?.as_text()?;
        let method = args.remove("method").ok_or("missing method")?.as_text()?;
        let mut headers = request_headers(args.remove("headers"))?;
        let response_schema = args
            .remove("response-schema")
            .as_ref()
            .map(Schema::read)
            .transpose()?;
        let (method, body) = match method.as_str() {
            "GET" => (Method::GET, None),
            "POST" => {
                let value = args.remove("body").ok_or("missing POST body")?;
                let body = if let Some(schema) = args.remove("request-schema") {
                    headers.insert(CONTENT_TYPE, "application/json".parse().unwrap());
                    Schema::read(&schema)?.encode(&value)?.to_string()
                } else {
                    value.as_text()?
                };
                (Method::POST, Some(body))
            }
            _ => return Err("unsupported HTTP method".into()),
        };
        if !args.is_empty() {
            return Err("unexpected HTTP option".into());
        }
        let reply = send(Request {
            method,
            url,
            headers,
            body,
        })?;
        let body = match response_schema {
            Some(schema) if reply.status.is_success() => {
                let json = serde_json::from_str(&reply.body)
                    .map_err(|e| format!("invalid JSON response: {e}"))?;
                schema.decode(&json)?
            }
            _ => Value::text(&reply.body),
        };
        let mut headers = Vec::new();
        for (name, value) in &reply.headers {
            let text = std::str::from_utf8(value.as_bytes()).map_err(|_| "non-text HTTP header")?;
            headers.push(Value::list(vec![
                Value::text(name.as_str()),
                Value::text(text),
            ]));
        }
        let status = Value::small_integer(reply.status.as_u16().into()).unwrap();
        Ok(Value::list(vec![
            Value::list(vec![Value::symbol("status"), status]),
            Value::list(vec![Value::symbol("headers"), Value::list(headers)]),
            Value::list(vec![Value::symbol("body"), body]),
        ]))
    });
}
