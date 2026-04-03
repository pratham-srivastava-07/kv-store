use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "kv-store")]
#[command(about = "A simple Key-Value store", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Server,
    Set { key: String, value: String },
    Get { key: String },
    Delete { key: String },
}