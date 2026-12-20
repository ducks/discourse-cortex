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
    Remember {
        #[arg(long)]
        title: String,
        #[arg(long)]
        text: String,
        #[arg(long)]
        source: String,
        #[arg(long)]
        op: String,
    },
    Inspect {
        topic: u64,
    },
    List {
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    Doctor {
        sentinel: u64,
    },
}
fn run() -> Result<Value> {
    let args = Args::parse();
    let mut f = Forum::connect(Config::env()?)?;
    match args.command {
        Command::Remember {
            title,
            text,
            source,
            op,
        } => f.remember(&title, &text, &source, &op),
        Command::Inspect { topic } => Ok(serde_json::json!(f.topic(topic)?)),
        Command::List { limit } => Ok(serde_json::json!(f.ids(limit)?)),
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
