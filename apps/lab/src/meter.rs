//! Frame and process measurement.

use std::time::{Duration, Instant};

use prism_ui::platform::ProcessSample;
use serde_json::{Value, json};

/// Collects per-frame timings after a warm-up and summarises them.
pub struct Meter {
    pub started: Instant,
    pub warmup: usize,
    pub target: usize,
    pub first_frame: Option<Duration>,
    frames_seen: usize,
    last_present: Option<Instant>,
    render_start: Option<Instant>,
    /// Interval between consecutive frames (presentation cadence).
    intervals: Vec<f64>,
    /// CPU time from `render` to the end of `paint` (work per frame).
    work: Vec<f64>,
    steady_start: Option<(Instant, ProcessSample)>,
    pub result: Option<Value>,
}

impl Meter {
    pub fn new(started: Instant, warmup: usize, target: usize) -> Self {
        Self {
            started,
            warmup,
            target,
            first_frame: None,
            frames_seen: 0,
            last_present: None,
            render_start: None,
            intervals: Vec::with_capacity(target),
            work: Vec::with_capacity(target),
            steady_start: None,
            result: None,
        }
    }

    pub fn frame_started(&mut self) {
        self.render_start = Some(Instant::now());
    }

    /// Called from the last paint callback of the frame. Returns true when
    /// the measurement is complete.
    pub fn frame_painted(&mut self) -> bool {
        let now = Instant::now();
        if self.first_frame.is_none() {
            self.first_frame = Some(now - self.started);
        }
        self.frames_seen += 1;
        if self.frames_seen == self.warmup + 1 {
            self.steady_start = Some((now, ProcessSample::now()));
        }
        if self.frames_seen > self.warmup + 1 {
            if let Some(last) = self.last_present {
                self.intervals.push(ms(now - last));
            }
            if let Some(start) = self.render_start {
                self.work.push(ms(now - start));
            }
        }
        self.last_present = Some(now);
        self.intervals.len() >= self.target
    }

    pub fn finish(&mut self) -> Value {
        let end = (Instant::now(), ProcessSample::now());
        let (t0, s0) = self.steady_start.unwrap_or(end);
        let process = process_delta(&s0, &end.1, end.0 - t0);
        let v = json!({
            "first_frame_ms": self.first_frame.map(|d| round(ms(d))),
            "warmup_frames": self.warmup,
            "frames": self.intervals.len(),
            "interval_ms": stats(&self.intervals),
            "work_ms": stats(&self.work),
            "dropped_60hz": dropped(&self.intervals, 1000.0 / 60.0),
            "dropped_120hz": dropped(&self.intervals, 1000.0 / 120.0),
            "process": process,
        });
        self.result = Some(v.clone());
        v
    }
}

pub fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// p50/p95/p99/max/mean of a sample set, in milliseconds.
pub fn stats(v: &[f64]) -> Value {
    if v.is_empty() {
        return Value::Null;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f64| s[((s.len() as f64 - 1.0) * p).round() as usize];
    let mean = s.iter().sum::<f64>() / s.len() as f64;
    json!({
        "mean": round(mean), "p50": round(pct(0.50)), "p95": round(pct(0.95)),
        "p99": round(pct(0.99)), "max": round(*s.last().unwrap()),
    })
}

/// Frames whose interval exceeded 1.5 refresh periods, i.e. at least one
/// vsync was missed at that refresh rate.
pub fn dropped(intervals: &[f64], period_ms: f64) -> usize {
    intervals.iter().filter(|i| **i > period_ms * 1.5).count()
}

pub fn process_delta(a: &ProcessSample, b: &ProcessSample, wall: Duration) -> Value {
    let wall_s = wall.as_secs_f64().max(1e-9);
    let cpu = match (a.cpu_time, b.cpu_time) {
        (Some(x), Some(y)) => Some(round(y.saturating_sub(x).as_secs_f64() / wall_s * 100.0)),
        _ => None,
    };
    let power_mw = match (a.energy_nj, b.energy_nj) {
        (Some(x), Some(y)) => Some(round(y.saturating_sub(x) as f64 / 1e6 / wall_s)),
        _ => None,
    };
    json!({
        "wall_s": round(wall_s),
        "cpu_percent": cpu,
        "billed_power_mw": power_mw,
        "resident_mb": b.resident_bytes.map(|x| round(x as f64 / 1048576.0)),
        "footprint_mb": b.footprint_bytes.map(|x| round(x as f64 / 1048576.0)),
    })
}

fn round(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_and_drops() {
        let v: Vec<f64> = (1..=100).map(|x| x as f64).collect();
        let s = stats(&v);
        assert_eq!(s["p50"], 51.0);
        assert_eq!(s["max"], 100.0);
        assert_eq!(dropped(&[8.0, 16.7, 30.0], 1000.0 / 60.0), 1);
        assert_eq!(dropped(&[8.0, 16.7, 30.0], 1000.0 / 120.0), 2);
    }
}
