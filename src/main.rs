use clap::Parser;
use cli::{Cli, Commands};

mod cli;
mod server;
mod client;
mod db;
mod metrics;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Server => {
            server::start_server();
        }
        Commands::Set { key, value } => {
            client::send_command(format!("SET {} {}", key, value));
        }
        Commands::Get { key } => {
            client::send_command(format!("GET {}", key));
        }
        Commands::Delete { key } => {
            client::send_command(format!("DELETE {}", key));
        }
    }
}