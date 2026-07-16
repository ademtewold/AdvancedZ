// src/main.rs
/*
 * Main executable for ZKSyncX
 */

use clap::Parser;
use zksyncx::{Result, run};

#[derive(Parser)]
#[command(version, about = "ZKSyncX - A Rust implementation")]
struct Cli {
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
    
    /// Input file path
    #[arg(short, long)]
    input: Option<String>,
    
    /// Output file path
    #[arg(short, long)]
    output: Option<String>,
}

fn main() -> Result<()> {
    let args = Cli::parse();
    run(args.verbose, args.input, args.output)
}
