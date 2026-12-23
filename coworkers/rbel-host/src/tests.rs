use super::*;
use reqwest::{
    header::{HeaderMap, CONTENT_TYPE},
    StatusCode,
};
use serde_json::{json, Value};

fn example(mode: &'static str, reply: &'static str) -> Result<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    run(&root, mode, move |request| {
        assert_eq!(request.method, Method::POST);
        assert_eq!(request.headers[CONTENT_TYPE], "application/json");
        let body = request.body.unwrap();
        let endpoint = request.url.as_str();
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
        Ok(Reply {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: reply.to_owned(),
        })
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
        .contains("invalid JSON"));
    assert!(example("responses", r#"{"output":false}"#)
        .unwrap_err()
        .contains("response did not match schema"));
    assert_eq!(
        example("responses", r#"{"output":[]}"#).unwrap_err(),
        "empty response output"
    );
    assert_eq!(
        example("responses", "{}").unwrap_err(),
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

fn with_http(send: impl Fn(Request) -> Result<Reply, String> + 'static) -> RbelHost {
    let mut host = RbelHost::new().unwrap();
    http::bind(&mut host, send);
    host.load_document(&Path::new(env!("CARGO_MANIFEST_DIR")).join("http.rbel.md"))
        .unwrap();
    host
}

#[test]
fn get_text_json_and_rate_limit() {
    let mut host = with_http(|request| {
        assert_eq!(request.method, Method::GET);
        assert!(request.body.is_none());
        let mut headers = HeaderMap::new();
        let (status, body) = match request.url.as_str() {
            "https://example.test/status" => {
                assert_eq!(request.headers["accept"], "text/plain");
                (StatusCode::OK, "ready")
            }
            "https://example.test/names" => (StatusCode::OK, r#"["Ada","Lin"]"#),
            "https://example.test/limit" => {
                headers.insert("retry-after", "60".parse().unwrap());
                (StatusCode::TOO_MANY_REQUESTS, "try later")
            }
            _ => panic!("unexpected URL"),
        };
        Ok(Reply {
            status,
            headers,
            body: body.into(),
        })
    });
    assert_eq!(
        host.eval_value(
            r#"(record/get (http/get "https://example.test/status"
        (list 'headers '(("Accept" "text/plain")))) 'body)"#
        )
        .unwrap()
        .as_text()
        .unwrap(),
        "ready"
    );
    assert_eq!(
        host.eval_printed(
            r#"(record/get (http/get "https://example.test/names"
        (list 'response-schema (list (json/schema/types/array)
          (json/schema/items (json/schema/types/string))))) 'body)"#
        )
        .unwrap(),
        r#"("Ada" "Lin")"#
    );
    let reply = host
        .eval_value(
            r#"(http/get "https://example.test/limit"
        (list 'response-schema (list (json/schema/types/array))))"#,
        )
        .unwrap();
    let reply = fields(&reply).unwrap();
    assert_eq!(reply["status"].integer_text().unwrap(), "429");
    assert_eq!(reply["body"].as_text().unwrap(), "try later");
    assert_eq!(
        fields(&reply["headers"]).unwrap()["retry-after"]
            .as_text()
            .unwrap(),
        "60"
    );
}

#[test]
fn post_text_and_empty_json_values() {
    let mut host = with_http(|request| {
        assert_eq!(request.method, Method::POST);
        let body = request.body.unwrap();
        if request.headers.contains_key(CONTENT_TYPE) {
            assert_eq!(
                serde_json::from_str::<Value>(&body).unwrap(),
                json!({"name":"","tags":[],"metadata":{},"enabled":false,"note":null})
            );
        } else {
            assert_eq!(body, "plain text");
        }
        Ok(Reply {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: "saved".into(),
        })
    });
    host.eval_value(r#"(http/post "https://example.test" "plain text")"#)
        .unwrap();
    host.eval_value(
        r#"(http/post "https://example.test"
        '(("name" nil) ("tags" nil) ("metadata" nil) ("enabled" nil) ("note" nil))
        (list 'request-schema
          '(("type" "object") ("properties"
             (("name" (("type" "string")))
              ("tags" (("type" "array")))
              ("metadata" (("type" "object")))
              ("enabled" (("type" "boolean")))
              ("note" (("type" "null"))))))))"#,
    )
    .unwrap();
}

#[test]
fn reject_bad_requests_before_sending() {
    let mut host = with_http(|_| panic!("invalid request reached transport"));
    let error = host
        .eval_value(
            r#"(http/post "https://example.test" nil
        (list 'request-schema '(("type" "object") ("required" ("name")))))"#,
        )
        .err()
        .unwrap();
    assert!(error.contains("missing required property"), "{error}");
}

#[test]
fn direct_and_http_use_the_same_schema() {
    let mut host = with_http(|request| {
        let body = request.body.unwrap();
        assert_eq!(body, "[9007199254740993,70000,0.125]");
        Ok(Reply {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body,
        })
    });
    let result = host
        .eval_printed(
            r#"(with
        (schema (list (json/schema/types/array) (json/schema/items (json/schema/types/number)))
         text "[9007199254740993,70000,0.125]")
        (let numbers (json/decode text schema)
          (let reply (http/post "https://example.test" numbers
                       (list 'request-schema schema) (list 'response-schema schema))
            (list (= numbers (record/get reply 'body))
                  (= text (json/encode (record/get reply 'body) schema))))))"#,
        )
        .unwrap();
    assert_eq!(result, "(t t)");
}

#[test]
fn shared_json_contract() {
    let mut host = RbelHost::new().unwrap();
    for implementation in ["native", "slow-json"] {
        if implementation == "slow-json" {
            host.bind_value("json/encode", |_| panic!("fallback called native writer"));
            host.bind_value("json/decode", |_| panic!("fallback called native reader"));
            host.eval_value(
                r#"(do (slow-json/install)
                (set std/json/encode-tagged (function args (error 'native-writer))
                     std/json/decode-tagged (function args (error 'native-reader))))"#,
            )
            .unwrap();
        }
        for (expression, expected) in [
            (
                r#"(let schema '(("type" "array") ("items" (("type" ("null" "string")))))
                   (json/encode (json/decode "[null,\"hi\"]" schema) schema))"#,
                r#""[null,\"hi\"]""#,
            ),
            (
                r#"(map '("string" "array" "object" "boolean" "null")
                (function (kind) (json/encode nil (list (json/schema/type kind)))))"#,
                r#"("\"\"" "[]" "{}" "false" "null")"#,
            ),
            (
                r#"(json/decode "{\"z\":1,\"a\":true,\"z\":false}")"#,
                r#"(("z" nil) ("a" t))"#,
            ),
            (r#"(json/decode "\"\\u0041\\ud83d\\ude00\"")"#, "\"A😀\""),
            (
                r#"(json/encode (list \lf \tab \😀) (list (json/schema/types/string)))"#,
                r#""\"\\n\\t😀\"""#,
            ),
            (
                r#"(let schema (list (json/schema/types/array)
                                    (json/schema/items (json/schema/types/number)))
                  (json/encode (json/decode "[9007199254740993,-1.25e2,0.5]" schema) schema))"#,
                r#""[9007199254740993,-125,0.5]""#,
            ),
            (
                r#"(let schema '(("type" "object") ("required" ("active"))
                       ("properties" (("active" (("type" "boolean"))))))
                 (json/encode (json/decode "{\"active\":false}" schema) schema))"#,
                r#""{\"active\":false}""#,
            ),
        ] {
            assert_eq!(
                host.eval_printed(expression).unwrap(),
                expected,
                "{implementation}: {expression}"
            );
        }
        for expression in [
            r#"(json/decode "false" '(("type" ("string" "null"))))"#,
            r#"(json/encode t '(("type" ("string" "null"))))"#,
            r#"(json/encode nil '(("type" ("string" "boolean"))))"#,
            r#"(json/decode "[] true")"#,
            r#"(json/decode "false" '(("type" "null")))"#,
            r#"(json/decode "{}" '(("required" ("name"))))"#,
            r#"(json/decode "[]" '(("items" (("unexpected" "keyword")))))"#,
            r#"(json/encode '(("a" nil) ("a" nil))
                 '(("type" "object") ("properties" (("a" (("type" "null")))))))"#,
            r#"(json/encode 1/3 '(("type" "number")))"#,
        ] {
            assert!(
                host.eval_value(expression).is_err(),
                "{implementation}: {expression}"
            );
        }
    }
}
