use clap::{Parser, Subcommand};
use cortex::{Config, Result, http::Forum};
use serde_json::Value;
#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Doctor { sentinel: u64 },
}
fn run() -> Result<Value> {
    let args = Args::parse();
    let mut f = Forum::connect(Config::env()?)?;
    match args.command {
        Command::Doctor { sentinel } => f.doctor(sentinel),
    }
}
fn main() {
    match run() {
        Ok(v) => println!("{v}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
