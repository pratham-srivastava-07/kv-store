use crate::db::Db;
use crate::metrics::Metrics;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Instant;

pub fn start_server() {
    let address = "127.0.0.1:8080";
    let listener = TcpListener::bind(address).expect("Failed to bind to address");
    println!("Server listening on {}", address);

    let db = Db::new();
    let metrics = Metrics::new();
    
    // Start background reporter
    metrics.start_reporter(5);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let db_clone = db.clone();
                let metrics_clone = metrics.clone();
                thread::spawn(move || {
                    handle_client(stream, db_clone, metrics_clone);
                });
            }
            Err(e) => {
                eprintln!("Failed to establish connection: {}", e);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream, db: Db, metrics: Metrics) {
    let mut buffer = [0; 1024];
    match stream.read(&mut buffer) {
        Ok(size) if size > 0 => {
            let start = Instant::now();
            let request = String::from_utf8_lossy(&buffer[..size]);
            
            // Basic logging & type extraction
            let parts: Vec<&str> = request.trim().split_whitespace().collect();
            let req_type = if !parts.is_empty() { parts[0].to_uppercase() } else { "UNKNOWN".to_string() };
            
            let response = process_command(&parts, &db);
            
            let duration = start.elapsed();
            metrics.record(duration);
            
            println!("[LOG] Request: {} | Latency: {} \u{00B5}s", req_type, duration.as_micros());

            if let Err(e) = stream.write_all(response.as_bytes()) {
                eprintln!("Failed to send response: {}", e);
            }
        }
        Ok(_) => {}
        Err(e) => eprintln!("Failed to read from connection: {}", e),
    }
}

fn process_command(parts: &Vec<&str>, db: &Db) -> String {
    if parts.is_empty() {
        return "ERROR: Empty command\n".to_string();
    }

    match parts[0].to_uppercase().as_str() {
        "SET" => {
            if parts.len() >= 3 {
                let key = parts[1].to_string();
                let value = parts[2..].join(" ");
                db.set(key, value);
                "OK\n".to_string()
            } else {
                "ERROR: Usage: SET key value\n".to_string()
            }
        }
        "GET" => {
            if parts.len() == 2 {
                let key = parts[1];
                match db.get(key) {
                    Some(val) => format!("{}\n", val),
                    None => "ERROR: Key not found\n".to_string(),
                }
            } else {
                "ERROR: Usage: GET key\n".to_string()
            }
        }
        "DELETE" => {
            if parts.len() == 2 {
                let key = parts[1];
                if db.delete(key) {
                    "OK\n".to_string()
                } else {
                    "ERROR: Key not found\n".to_string()
                }
            } else {
                "ERROR: Usage: DELETE key\n".to_string()
            }
        }
        _ => "ERROR: Unknown command\n".to_string(),
    }
}