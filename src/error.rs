#[derive(Debug, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("invalid_configuration")]
    Config,
    #[error("access_denied")]
    Denied,
    #[error("incomplete")]
    Incomplete,
    #[error("changed")]
    Changed,
    #[error("conflict")]
    Conflict,
    #[error("rate_limited")]
    Rate,
    #[error("outcome_unknown: {0}")]
    Unknown(String),
    #[error("invalid_input")]
    Invalid,
    #[error("validation_failed: {0}")]
    Validation(String),
}
pub type Result<T> = std::result::Result<T, Error>;
