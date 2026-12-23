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
    Code(cortex::code::Args),
    /// Trace tracked changes to ARF decisions and related tests
    Review(cortex::code::review::Args),
    /// Draft or publish a human review decision from a saved report
    ReviewDecision(cortex::code::memory::Args),
    Meta {
        file: std::path::PathBuf,
        #[arg(long)]
        query: Option<String>,
        #[arg(long, value_enum, default_value = "graph", requires = "query")]
        mode: cortex::activation::Mode,
        #[arg(long, conflicts_with = "query")]
        investigate: bool,
    },
    Reinforce {
        #[arg(long)]
        topic: u64,
        #[arg(long)]
        edge: u64,
        #[arg(long, allow_hyphen_values = true)]
        delta: i8,
        #[arg(long)]
        op: String,
    },
    Graph,
    /// Confirm memories used together. All selected IDs appear on the first topic.
    Useful {
        #[arg(num_args=2..=5,required=true)]
        ids: Vec<u64>,
        #[arg(long)]
        op: String,
    },
    Associate {
        #[arg(long)]
        topic: u64,
        #[arg(long)]
        target: u64,
        #[arg(long, value_enum)]
        relation: cortex::graph::Relation,
        #[arg(long)]
        op: String,
    },
    Recall {
        #[arg(long, value_enum, default_value = "lexical")]
        mode: cortex::activation::Mode,
        query: String,
        #[arg(long)]
        json: bool,
        #[arg(long, default_value_t = 5)]
        limit: usize,
        #[arg(long)]
        explain: bool,
    },
    Resolve {
        topic: u64,
    },
    Correct {
        #[arg(long)]
        topic: u64,
        #[arg(long)]
        base: u64,
        #[arg(long)]
        text: String,
        #[arg(long)]
        op: String,
    },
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
    if let Command::ReviewDecision(args) = args.command {
        return cortex::code::memory::run(args);
    }
    if let Command::Review(args) = args.command {
        return cortex::code::review::run(args);
    }
    if let Command::Code(args) = args.command {
        return cortex::code::run(args);
    }
    if let Command::Meta {
        file,
        query,
        investigate,
        mode,
    } = args.command
    {
        let bytes = std::fs::read(file).map_err(|_| cortex::Error::Invalid)?;
        let topics = serde_json::from_slice(&bytes).map_err(|_| cortex::Error::Invalid)?;
        if investigate {
            return cortex::investigate::scan(topics);
        }
        return cortex::discovery::project(
            &url::Url::parse("https://meta.discourse.org/").unwrap(),
            topics,
            query.as_deref().map(|q| (q, mode, 10, true)),
        );
    }
    let mut f = Forum::connect(Config::env()?)?;
    match args.command {
        Command::ReviewDecision(_)
        | Command::Review(_)
        | Command::Code(_)
        | Command::Meta { .. } => unreachable!(),
        Command::Reinforce {
            topic,
            edge,
            delta,
            op,
        } => f.reinforce(topic, edge, delta, &op),
        Command::Useful { ids, op } => f.useful(&ids, &op),
        Command::Graph => f.graph(),
        Command::Associate {
            topic,
            target,
            relation,
            op,
        } => f.associate(topic, target, relation, &op),
        Command::Recall {
            mode,
            query,
            limit,
            explain,
            ..
        } => f.recall_mode(&query, limit, explain, mode),
        Command::Resolve { topic } => f.resolve(topic),
        Command::Correct {
            topic,
            base,
            text,
            op,
        } => f.correct(topic, base, &text, &op),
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
