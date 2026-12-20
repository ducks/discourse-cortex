use clap::Parser;
#[derive(Parser)]
struct Args {}
fn main() {
    Args::parse();
    match cortex::Config::env() {
        Ok(c) => println!("{c:?}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
