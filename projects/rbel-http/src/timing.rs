//! Frame only metrics requested by the current RBel evaluation.
use hyper::HeaderMap;
use rbel_host::{RbelHost, RbelValue};
use std::{cell::RefCell, rc::Rc, time::Instant};

#[derive(Default)]
struct Samples {
    wait_us: u128,
    metrics: Vec<(String, u128)>,
}

#[derive(Clone, Default)]
pub struct Timing(Rc<RefCell<Samples>>);

impl Timing {
    pub fn bind(&self, host: &mut RbelHost) {
        let state = self.clone();
        host.bind_value("http/timing", move |input| {
            let fields = input.items()?;
            let mut samples = state.0.borrow_mut();
            let stamp = |v: &RbelValue| v.as_text()?.parse::<u128>().map_err(|e| e.to_string());
            let (key, us) = match fields.as_slice() {
                [key] => (key, samples.wait_us),
                [key, start, end] => (
                    key,
                    stamp(end)?
                        .checked_sub(stamp(start)?)
                        .ok_or("reversed stamps")?,
                ),
                _ => return Err("expected a metric name and optional pair of stamps".into()),
            };
            // Bound the header and retain the enclosing spans that finish last.
            if let Ok(name) = key.as_text() {
                if valid(&name) {
                    if samples.metrics.len() == 32 {
                        samples.metrics.remove(0);
                    }
                    samples.metrics.push((name, us));
                }
            }
            Ok(RbelValue::text(""))
        });
    }

    pub fn begin(&self, queued: Instant) {
        let mut samples = self.0.borrow_mut();
        samples.wait_us = queued.elapsed().as_micros();
        samples.metrics.clear();
    }

    pub fn publish(&self, headers: &mut HeaderMap, encode: std::time::Duration) {
        for (name, us) in self.0.borrow_mut().metrics.drain(..) {
            let us = if name == "encode" {
                encode.as_micros()
            } else {
                us
            };
            let metric = format!("{name};dur={}.{:03}", us / 1000, us % 1000);
            headers.append("server-timing", metric.parse().unwrap());
        }
    }
}

fn valid(name: &str) -> bool {
    name.len() <= 32
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

impl Timing {
    pub fn swap(&self, other: &Self) {
        self.0.swap(&other.0);
    }
}
