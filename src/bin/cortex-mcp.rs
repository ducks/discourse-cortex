fn main() {
    match cortex::Config::env() {
        Ok(cfg) => mcp_stdio::serve(&cortex::tools::Tools::new(cfg)),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
