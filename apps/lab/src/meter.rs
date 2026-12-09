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
    /// Interval between the ends of consecutive frames' paint (paint
    /// cadence on the main thread; not on-glass presentation).
    intervals: Vec<f64>,
    /// Main-thread wall time from the lab view's `render` to the end of its
    /// `paint` (excludes scene encoding, presentation, GPU and WindowServer).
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
            // The runner averages system-wide GPU samples between these.
            announce("STEADY");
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
        let mut process = process_delta(&s0, &end.1, end.0 - t0);
        // Exact: CPU time of all threads over the measured frames.
        if let (Some(a), Some(b)) = (s0.cpu_time, end.1.cpu_time)
            && !self.intervals.is_empty()
        {
            process["cpu_ms_per_frame"] =
                round(ms(b.saturating_sub(a)) / self.intervals.len() as f64).into();
        }
        let v = json!({
            "first_frame_ms": self.first_frame.map(|d| round(ms(d))),
            "first_frame_unix_ms": self.first_frame.map(|d| unix_ms(self.started + d)),
            "warmup_frames": self.warmup,
            "frames": self.intervals.len(),
            "interval_ms": stats(&self.intervals),
            "work_ms": stats(&self.work),
            "dropped_60hz": dropped(&self.intervals, 1000.0 / 60.0),
            "dropped_120hz": dropped(&self.intervals, 1000.0 / 120.0),
            "missed_vsyncs_60hz": missed(&self.intervals, 1000.0 / 60.0),
            "missed_vsyncs_120hz": missed(&self.intervals, 1000.0 / 120.0),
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

/// Refresh periods skipped in total: an interval of n periods missed n - 1.
pub fn missed(intervals: &[f64], period_ms: f64) -> usize {
    intervals
        .iter()
        .map(|i| ((i / period_ms).round() as usize).saturating_sub(1))
        .sum()
}

/// Prints a protocol line for the runner (`scripts/lab.py`).
pub fn announce(what: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{what}");
    let _ = out.flush();
}

/// `instant` as milliseconds since the Unix epoch (for launch latency, which
/// the runner measures from before it spawns the process).
pub fn unix_ms(instant: Instant) -> f64 {
    let now = std::time::SystemTime::now();
    let ago = Instant::now().saturating_duration_since(instant);
    (now - ago)
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| round(d.as_secs_f64() * 1000.0))
        .unwrap_or(0.0)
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
    #[cfg(not(feature = "baseline-0-2"))]
    let (wakeups_per_s, peak) = (
        match (a.wakeups, b.wakeups) {
            (Some(x), Some(y)) => Some(round(y.saturating_sub(x) as f64 / wall_s)),
            _ => None,
        },
        b.peak_footprint_bytes.map(|x| round(x as f64 / 1048576.0)),
    );
    // PRISM 0.2's sampler has neither counter.
    #[cfg(feature = "baseline-0-2")]
    let (wakeups_per_s, peak): (Option<f64>, Option<f64>) = (None, None);
    json!({
        "wall_s": round(wall_s),
        "wakeups_per_s": wakeups_per_s,
        "peak_footprint_mb": peak,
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
        assert_eq!(missed(&[8.3, 16.7, 50.0], 1000.0 / 120.0), 6);
    }
}
