fn main() -> cortex::Result<()> {
    cortex::viewer::run(cortex::Config::env()?)
}
