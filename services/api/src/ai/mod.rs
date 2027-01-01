// Phase 1: AI orchestration layer (API side).
// Loads prompt manifests from /prompts, builds grounded context, calls adjnite-ai-gateway,
// validates schema, records ai_runs, returns contract-shaped responses.
pub mod prompts;
