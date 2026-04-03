use std::io::{Read, Write};
use std::net::TcpStream;

pub fn send_command(cmd: String) {
    match TcpStream::connect("127.0.0.1:8080") {
        Ok(mut stream) => {
            if let Err(e) = writeln!(stream, "{}", cmd) {
                eprintln!("Failed to send command: {}", e);
                return;
            }

            let mut buffer = String::new();
            if let Err(e) = stream.read_to_string(&mut buffer) {
                eprintln!("Failed to read response: {}", e);
                return;
            }

            print!("{}", buffer);
        }
        Err(e) => {
            eprintln!("Failed to connect to server: {}", e);
        }
    }
}