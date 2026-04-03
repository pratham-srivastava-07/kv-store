use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[derive(Clone)]
pub struct Metrics {
    pub total_requests: Arc<AtomicUsize>,
    pub total_latency_us: Arc<AtomicU64>,
}

impl Metrics {
    pub fn new() -> Self {
        Metrics {
            total_requests: Arc::new(AtomicUsize::new(0)),
            total_latency_us: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Records a new request completion with its duration.
    pub fn record(&self, duration: Duration) {
        self.total_requests.fetch_add(1, Ordering::Relaxed);
        let us = duration.as_micros() as u64;
        self.total_latency_us.fetch_add(us, Ordering::Relaxed);
    }

    /// Spawns a background thread to print metrics every N seconds.
    pub fn start_reporter(&self, interval_secs: u64) {
        let metrics = self.clone();
        thread::spawn(move || {
            let mut last_reqs = 0;
            let mut last_latency = 0;

            loop {
                thread::sleep(Duration::from_secs(interval_secs));

                let current_reqs = metrics.total_requests.load(Ordering::Relaxed);
                let current_latency = metrics.total_latency_us.load(Ordering::Relaxed);

                let window_reqs = current_reqs - last_reqs;
                let window_latency = current_latency.saturating_sub(last_latency);

                let req_per_sec = window_reqs as f64 / (interval_secs as f64);
                let avg_latency = if window_reqs > 0 {
                    window_latency / (window_reqs as u64)
                } else {
                    0
                };

                println!(
                    "[METRICS] Req/sec: {:.2} | Avg Latency: {} \u{00B5}s | Total Reqs: {}",
                    req_per_sec, avg_latency, current_reqs
                );

                last_reqs = current_reqs;
                last_latency = current_latency;
            }
        });
    }
}
