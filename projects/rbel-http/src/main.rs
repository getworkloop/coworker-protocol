//! A scheduled RBel program with a single loopback HTTP grant.
mod timing;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn,
    Request, Response,
};
use hyper_util::rt::TokioIo;
use rbel_host::{Event, HostScheduler, RbelHost, RbelValue, Request as Job};
use std::time::Instant;
use std::{
    cell::RefCell, convert::Infallible, num::NonZeroUsize, rc::Rc, sync::Arc, time::Duration,
};
use timing::Timing;
use tokio::{
    net::TcpListener,
    sync::{mpsc, oneshot, Semaphore},
    time::timeout,
};

type Reply = Response<Full<Bytes>>;
struct Call {
    queued: Instant,
    data: [String; 4],
    reply: oneshot::Sender<Reply>,
}

fn empty(status: u16) -> Reply {
    Response::builder()
        .status(status)
        .body(Full::default())
        .unwrap()
}

async fn handle(req: Request<Incoming>, tx: mpsc::Sender<Call>) -> Result<Reply, Infallible> {
    let (head, body) = req.into_parts();
    let Ok(bytes) = Limited::new(body, 16384).collect().await else {
        return Ok(empty(413));
    };
    let bytes = bytes.to_bytes();
    let Ok(body) = std::str::from_utf8(&bytes) else {
        return Ok(empty(400));
    };
    let data = [
        head.method.as_str(),
        head.uri.path(),
        head.uri.query().unwrap_or_default(),
        body,
    ]
    .map(str::to_owned);
    let (reply, rx) = oneshot::channel();
    if tx
        .try_send(Call {
            data,
            reply,
            queued: Instant::now(),
        })
        .is_err()
    {
        return Ok(empty(503));
    }
    Ok(rx.await.unwrap_or_else(|_| empty(500)))
}

fn response_fields(data: &RbelValue) -> Result<Vec<String>, String> {
    data.items()?.iter().map(RbelValue::as_text).collect()
}

fn response(mut fields: Vec<String>) -> Result<Reply, String> {
    let [code, body, headers @ ..] = fields.as_mut_slice() else {
        return Err("missing status or body".into());
    };
    let mut builder = Response::builder().status(code.as_str());
    for pair in headers.chunks(2) {
        let [name, value] = pair else {
            return Err("missing header value".into());
        };
        if ["content-length", "transfer-encoding", "connection"]
            .iter()
            .any(|h| name.eq_ignore_ascii_case(h))
        {
            return Err("framing header reserved".into());
        }
        builder = builder.header(name, value);
    }
    builder
        .body(Full::new(Bytes::from(std::mem::take(body))))
        .map_err(|e| e.to_string())
}

async fn listen(listener: TcpListener, tx: mpsc::Sender<Call>) -> std::io::Result<()> {
    let slots = Arc::new(Semaphore::new(32));
    loop {
        let permit = slots.clone().acquire_owned().await.unwrap();
        let (socket, _) = listener.accept().await?;
        let tx = tx.clone();
        tokio::spawn(async move {
            let _permit = permit;
            let service = service_fn(move |req| handle(req, tx.clone()));
            let conn = http1::Builder::new()
                .keep_alive(false)
                .max_buf_size(16384)
                .serve_connection(TokioIo::new(socket), service);
            let _ = timeout(Duration::from_secs(5), conn).await;
        });
    }
}

// Only trusted startup documents can register the scheduled entry point.
fn load(documents: &[String], timing: &Timing) -> Result<Job, String> {
    let mut host = RbelHost::new()?;
    timing.bind(&mut host);
    host.bind_request("http/listen");
    for grant in ["http/receive", "http/respond"] {
        host.bind_value_request(grant);
    }
    let entry = Rc::new(RefCell::new(None));
    let slot = entry.clone();
    host.bind_value("schedule", move |form| {
        if slot.borrow().is_some() {
            return Err("already scheduled".into());
        }
        *slot.borrow_mut() = Some(form.as_text()?);
        Ok(RbelValue::symbol("t"))
    });
    host.load_local_documents(documents)?;
    let source = entry.borrow_mut().take().ok_or("no scheduled program")?;
    host.bind_value("schedule", |_| Err("startup only".into()));
    Ok(Job::Expression(host.start_evaluation(&source)?))
}

async fn serve(port: u16, documents: &[String]) -> Result<(), String> {
    let timing = Timing::default();
    let mut symbols = RbelHost::new()?;
    let mut scheduler = HostScheduler::new(NonZeroUsize::MIN, NonZeroUsize::new(8192).unwrap());
    let mut incoming: Option<mpsc::Receiver<Call>> = None;
    let mut pending: Option<oneshot::Sender<Reply>> = None;
    let mut count = 0u64;
    loop {
        scheduler
            .submit(load(documents, &timing)?)
            .map_err(|_| "scheduler full")?;
        loop {
            match scheduler
                .run_one(&mut symbols)
                .ok_or("scheduler stalled")?
                .1
            {
                Event::Waiting {
                    token,
                    capability,
                    input,
                } => {
                    if capability != "http/listen" || input != port.to_string() {
                        return Err(format!("invalid or denied operation: {capability}"));
                    }
                    if incoming.is_none() {
                        let socket = TcpListener::bind(("127.0.0.1", port))
                            .await
                            .map_err(|e| e.to_string())?;
                        println!("listening {}", socket.local_addr().unwrap());
                        let (tx, rx) = mpsc::channel(16);
                        tokio::spawn(listen(socket, tx));
                        incoming = Some(rx);
                    }
                    assert!(scheduler.reply(token, Ok(String::new())));
                }
                Event::ValueWaiting {
                    token,
                    capability,
                    input,
                } => {
                    let result = match capability.as_str() {
                        "http/receive" if pending.is_none() && input.as_text().is_ok() => {
                            let rx = incoming.as_mut().ok_or("not listening")?;
                            loop {
                                let call = rx.recv().await.ok_or("listener stopped")?;
                                if !call.reply.is_closed() {
                                    timing.begin(call.queued);
                                    pending = Some(call.reply);
                                    break RbelValue::list(
                                        call.data.iter().map(|s| RbelValue::text(s)).collect(),
                                    );
                                }
                            }
                        }
                        "http/respond" => {
                            let start = Instant::now();
                            let fields = match response_fields(&input) {
                                Ok(validated) => validated,
                                Err(reason) => {
                                    // A malformed string array previously failed in json/encode.
                                    // Return an error to the same suspended handler. Keep the
                                    // pending response for its existing failure/restart path.
                                    assert!(scheduler.reply_value(token, Err(reason)));
                                    continue;
                                }
                            };
                            let sink = pending.take().ok_or("no request")?;
                            match response(fields) {
                                Ok(mut reply) => {
                                    timing.publish(reply.headers_mut(), start.elapsed());
                                    count += 1;
                                    eprintln!("RBel response {count} status={}", reply.status());
                                    let _ = sink.send(reply);
                                }
                                Err(e) => eprintln!("invalid response: {e}"),
                            }
                            RbelValue::text("")
                        }
                        _ => return Err(format!("invalid or denied operation: {capability}")),
                    };
                    assert!(scheduler.reply_value(token, Ok(result)));
                }
                Event::Failed(e) if pending.is_some() => {
                    drop(pending.take());
                    eprintln!("handler failed: {e}");
                    break;
                }
                Event::Failed(e) => return Err(e),
                Event::ExpressionComplete(..) => return Ok(()),
                Event::Suspended | Event::Cleaning => tokio::task::yield_now().await,
                _ => return Err("unexpected scheduler event".into()),
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let [_, port, documents @ ..] = &args[..] else {
        return Err("usage: rbel-http ALLOWED_PORT [--resource ID FILE] DOCUMENT...".into());
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(serve(port.parse()?, documents))?;
    Ok(())
}

#[test]
fn native_http_response_contract() {
    let values = |a: &[&str]| RbelValue::list(a.iter().map(|s| RbelValue::text(s)).collect());
    let ok =
        response(response_fields(&values(&["200", "🌐", "X-Example", "yes"])).unwrap()).unwrap();
    assert_eq!(ok.status().as_u16(), 200);
    assert_eq!(ok.headers()["x-example"], "yes");
    for fields in [
        vec![],
        vec!["200"],
        vec!["bad", ""],
        vec!["200", "", "X"],
        vec!["200", "", "X", "bad\r\nheader"],
        vec!["200", "", "Content-Length", "0"],
        vec!["200", "", "TRANSFER-ENCODING", "chunked"],
        vec!["200", "", "connection", "close"],
    ] {
        assert!(response(response_fields(&values(&fields)).unwrap()).is_err());
    }
    assert!(response_fields(&RbelValue::list(vec![
        RbelValue::text("200"),
        RbelValue::symbol("bad")
    ]))
    .is_err());
}
