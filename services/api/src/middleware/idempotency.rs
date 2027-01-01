// Phase 1: Idempotency-Key middleware.
// Contract: mutating endpoints accept `Idempotency-Key` header (max 128 chars).
// Store key + user + route + request hash in Redis with TTL; replay stored response for duplicates.
// Conflicts (same key, different payload) return 409 problem+json.
pub const IDEMPOTENCY_HEADER: &str = "idempotency-key";
pub const MAX_IDEMPOTENCY_KEY_LEN: usize = 128;
