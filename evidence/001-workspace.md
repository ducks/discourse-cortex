# Validate configuration and scaffold the Rust client

cargo test --locked --test config and make lint test passed. Two tests cover prefix confinement, credential redaction, invalid settings and CLI output.
