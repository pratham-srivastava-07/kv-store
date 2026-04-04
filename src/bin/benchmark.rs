use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let connections = 100;
    let requests_per_conn = 200;
    let total_requests = connections * requests_per_conn;

    println!("Starting Benchmark...");
    println!("Connections: {}", connections);
    println!("Requests/Conn: {}", requests_per_conn);
    println!("Total Requests: {}", total_requests);

    let latencies = Arc::new(Mutex::new(Vec::with_capacity(total_requests)));
    let start_time = Instant::now();

    let mut handles = vec![];

    for t in 0..connections {
        let latencies_clone = Arc::clone(&latencies);
        let handle = thread::spawn(move || {
            for i in 0..requests_per_conn {
                // Determine whether to do a SET or GET
                let command = if i % 2 == 0 {
                    format!("SET bench_key_{} test_value\n", t)
                } else {
                    format!("GET bench_key_{}\n", t)
                };

                // Open connection (each request opens a new stream currently matching our handler)
                match TcpStream::connect("127.0.0.1:8080") {
                    Ok(mut stream) => {
                        let req_start = Instant::now();
                        if stream.write_all(command.as_bytes()).is_ok() {
                            let mut buf = [0; 512];
                            let _ = stream.read(&mut buf);
                        }
                        let duration = req_start.elapsed();
                        match latencies_clone.lock() {
                            Ok(mut some) => {
                                some.push(duration)
                            },
                            Err(e) => {
                                eprintln!("Error occured {}", e)
                            }
                        }
                    }
                    Err(_) => {} // Silently ignore failures to allow completion of test
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        if let Err(e) = handle.join() {
            eprintln!("Thread panicked: {:?}", e);
        }
    }

    let elapsed = start_time.elapsed();
    let mut recorded = match latencies.lock() {
        Ok(guard) => guard,
        Err(e) => {
            eprintln!("Failed to lock latencies: {}", e);
            return;
        }
    };
    recorded.sort();

    let reqs_sec = total_requests as f64 / elapsed.as_secs_f64();

    let total_us: u128 = recorded.iter().map(|d| d.as_micros()).sum();
    let avg_latency = if recorded.len() > 0 { total_us as f64 / recorded.len() as f64 } else { 0.0 };

    let p95_idx = (recorded.len() as f64 * 0.95).floor() as usize;
    let p99_idx = (recorded.len() as f64 * 0.99).floor() as usize;

    let p95 = recorded.get(p95_idx).unwrap_or(&Duration::from_secs(0)).as_micros();
    let p99 = recorded.get(p99_idx).unwrap_or(&Duration::from_secs(0)).as_micros();

    println!("\n=== BENCHMARK RESULTS ===");
    println!("Completed in: {:.2?}", elapsed);
    println!("Requests processed: {}", recorded.len());
    println!("Requests/sec: {:.2}", reqs_sec);
    println!("Average latency: {:.2} \u{00B5}s", avg_latency);
    println!("p95 latency: {} \u{00B5}s", p95);
    println!("p99 latency: {} \u{00B5}s", p99);
}
