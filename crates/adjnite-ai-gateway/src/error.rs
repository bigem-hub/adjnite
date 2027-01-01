use thiserror::Error;

#[derive(Debug, Error)]
pub enum GatewayError {
    #[error("missing groq api key")]
    MissingApiKey,
    #[error("groq request failed: {0}")]
    Request(String),
    #[error("groq response invalid: {0}")]
    InvalidResponse(String),
    #[error("schema validation failed: {0}")]
    SchemaValidation(String),
    #[error("rate limited")]
    RateLimited,
    #[error("temporarily unavailable")]
    Unavailable,
}
