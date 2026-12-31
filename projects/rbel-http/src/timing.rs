//! Single-owner state reset on each scheduler delivery, including after errors.
use hyper::HeaderMap;
use rbel_host::{RbelHost, RbelValue};
use std::{cell::RefCell, rc::Rc, time::Instant};

#[derive(Clone, Default)]
pub struct Timing(Rc<RefCell<Vec<(&'static str, u128)>>>);

impl Timing {
    pub fn bind(&self, host: &mut RbelHost, enabled: bool) {
        let state = self.clone();
        host.bind_value("http/timing", move |input| {
            if !enabled {
                return Ok(RbelValue::text(""));
            }
            let fields = input.items()?;
            if fields.is_empty() {
                return Ok(RbelValue::symbol("t"));
            }
            let [phase, start, end] = fields.as_slice() else {
                return Err("expected phase and stamps".into());
            };
            // Only fixed public labels can cross the response boundary.
            let name = match phase.as_symbol() {
                Some("decode") => "decode",
                Some("dispatch") => "dispatch",
                Some("handler") => "handler",
                Some("encode") => "encode",
                _ => return Err("unknown timing phase".into()),
            };
            let stamp = |v: &RbelValue| v.as_text()?.parse::<u128>().map_err(|e| e.to_string());
            let duration = stamp(end)?
                .checked_sub(stamp(start)?)
                .ok_or("reversed stamps")?;
            let mut samples = state.0.borrow_mut();
            if let Some((_, us)) = samples.iter_mut().find(|(key, _)| *key == name) {
                *us = us.checked_add(duration).ok_or("timing overflow")?;
            } else {
                samples.push((name, duration));
            }
            Ok(RbelValue::text(""))
        });
    }

    pub fn begin(&self, queued: Instant) {
        let wait = queued.elapsed();
        let mut samples = self.0.borrow_mut();
        samples.clear();
        samples.push(("queue", wait.as_micros()));
    }

    pub fn publish(&self, headers: &mut HeaderMap) {
        for (name, us) in self.0.borrow_mut().drain(..) {
            let metric = format!("{name};dur={}.{:03}", us / 1000, us % 1000);
            headers.append("server-timing", metric.parse().unwrap());
        }
    }
}
