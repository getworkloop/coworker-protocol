//! One warm scheduled evaluator. Hyper owns every socket, including slow peers.
use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn,
    Method, Request, Response,
};
use hyper_util::rt::TokioIo;
use rbel_host::{Event, HostScheduler, RbelHost, Request as Job};
use std::{convert::Infallible, num::NonZeroUsize, path::Path, sync::Arc, time::Duration};
use tokio::{
    net::TcpListener,
    sync::{mpsc, oneshot, Semaphore},
    time::timeout,
};

struct Call {
    line: String,
    reply: oneshot::Sender<String>,
}

async fn handle(
    req: Request<Incoming>,
    tx: mpsc::Sender<Call>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let mut response = Response::builder()
        .header("cache-control", "no-store")
        .header("content-type", "text/plain; charset=utf-8");
    let mut body = String::new();
    if !matches!(*req.method(), Method::GET | Method::HEAD) {
        response = response.status(405).header("allow", "GET, HEAD");
    } else {
        let (reply, rx) = oneshot::channel();
        let line = format!("{} {}", req.method(), req.uri());
        if tx.try_send(Call { line, reply }).is_err() {
            response = response.status(503);
        } else if let Ok(text) = rx.await {
            response = response.header("content-length", text.len());
            if req.method() == Method::GET {
                body = text;
            }
        } else {
            response = response.status(500);
        }
    }
    Ok(response.body(Full::new(Bytes::from(body))).unwrap())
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

fn load(path: &Path) -> Result<RbelHost, String> {
    let mut host = RbelHost::new()?;
    host.bind_request("http/receive");
    host.load_document(path)?;
    Ok(host)
}

async fn serve(port: u16, path: &Path) -> Result<(), String> {
    let mut host = load(path)?;
    let mut symbols = RbelHost::new()?;
    let mut scheduler = HostScheduler::new(NonZeroUsize::MIN, NonZeroUsize::new(8192).unwrap());
    let listener = TcpListener::bind(("127.0.0.1", port))
        .await
        .map_err(|e| e.to_string())?;
    println!("listening {}", listener.local_addr().unwrap());
    let (tx, mut rx) = mpsc::channel(16);
    let driver = tokio::spawn(listen(listener, tx));
    let mut count = 0u64;
    loop {
        let job =
            host.start_evaluation(r#"(server/handle (rbel/capability "http/receive" "next"))"#)?;
        scheduler
            .submit(Job::Expression(job))
            .map_err(|_| "scheduler full")?;
        let mut reply = None;
        loop {
            match scheduler
                .run_one(&mut symbols)
                .ok_or("scheduler stalled")?
                .1
            {
                Event::Waiting {
                    token, capability, ..
                } if capability == "http/receive" && reply.is_none() => {
                    let call = loop {
                        match rx.recv().await {
                            Some(call) if call.reply.is_closed() => continue,
                            Some(call) => break call,
                            None => return Err(format!("listener stopped: {:?}", driver.await)),
                        }
                    };
                    reply = Some(call.reply);
                    assert!(scheduler.reply(token, Ok(call.line)));
                }
                Event::ExpressionComplete(next, value) => {
                    host = *next;
                    let sink = reply.ok_or("missing request")?;
                    match value.as_text() {
                        Ok(text) => {
                            count += 1;
                            eprintln!("RBel completed {count} bytes={}", text.len());
                            let _ = sink.send(text);
                        }
                        Err(e) => eprintln!("invalid response: {e}"),
                    }
                    break;
                }
                Event::Failed(e) => {
                    drop(reply);
                    eprintln!("handler failed: {e}");
                    host = load(path)?;
                    break;
                }
                Event::Suspended | Event::Cleaning => tokio::task::yield_now().await,
                _ => return Err("unexpected scheduler event".into()),
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let [_, port, program] = &args[..] else {
        return Err("usage: rbel-http PORT PROGRAM".into());
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(serve(port.parse()?, Path::new(program)))?;
    Ok(())
}
