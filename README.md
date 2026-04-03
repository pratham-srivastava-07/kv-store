# Rust In-Memory Key-Value Store

A highly concurrent, thread-safe, text-based in-memory Key-Value database and CLI built strictly in standard Rust. 

## Features
- **Concurrent Connections**: Utilizes isolated threads to accept endless simultaneous commands.
- **Thread-safe Mutables**: Shares underlying dictionaries via `Arc<Mutex<>>`.
- **Text-based Protocol**: Straightforward `SET`/`GET`/`DELETE` plaintext commands passed over raw `TcpStreams`.
- **Diagnostics**: Built-in automated metric tracker for average latency and throughput. 

## Getting Started

### 1. Running the Server

Start the core backend server by executing:
```sh
cargo run -- server
```
It will bind continuously to `127.0.0.1:8080`. Under load, you'll immediately see log outputs detailing internal processing speed for connections alongside a 5-second background daemon polling connection velocities and requests-per-second values.

### 2. Manual Testing (CLI)
You can directly ping operations off the running server using the integrated CLI app:
```sh
cargo run -- set my_key my_value  # Expected: OK
cargo run -- get my_key           # Expected: my_value
cargo run -- delete my_key        # Expected: OK
```
Alternatively, since it embraces raw plaintext protocol, you can manually type commands down an open socket using netcat:
```sh
nc 127.0.0.1 8080
> SET cool_feature loaded
> GET cool_feature
```

## Benchmarks & Testing
The system ships with its own isolated load generator to prove the capacity and concurrent threading structures we integrated without needing HTTP-bound binaries (like `wrk` or `hey`). 

Run the benchmark load-test natively:
```sh
cargo run --bin benchmark
```

*Results from 500 connections executing 200 concurrent requests each:*
```
Completed in: ~2.1s
Requests processed: 100,000
Requests/sec: ~47,500
Average latency: ~141 µs
p95 latency: ~382 µs
p99 latency: ~812 µs
```

## Key Architecture Learnings - Mutex Contention
* The choice to shield the underlying `HashMap` with a `Mutex` is critical to memory safety, enforcing **safe sequential mutation without race conditions**.
* **Tradeoffs**: Despite executing over dozens or hundreds of dedicated threads, the physical data mutation pipeline chokes entirely downstream on the singular `.lock().unwrap()` instruction. At extraordinarily high velocity, heavy thread pools simply pause, creating back-pressure as they stack in sequence fighting to enter the Mutex execution span. 
* To scale further, migrating to fine-grained sharding structures (e.g. mapping `DashMap`) or reader/writer differentiation (`RwLock`) could massively ease throughput overhead beyond standard atomic locks.
