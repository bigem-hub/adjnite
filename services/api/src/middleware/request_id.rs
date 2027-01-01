// Phase 1: request-id middleware.
// - accept incoming X-Request-Id or generate UUIDv7
// - echo in response header
// - include in tracing span and problem+json request_id
pub const REQUEST_ID_HEADER: &str = "x-request-id";
