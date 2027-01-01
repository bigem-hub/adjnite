use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiRunRecord {
    pub feature: String,
    pub prompt_id: String,
    pub prompt_version: String,
    pub model: String,
    pub status: String,
    pub input_hash: Option<String>,
    pub input_tokens: Option<u32>,
    pub output_tokens: Option<u32>,
    pub latency_ms: Option<u64>,
    pub cost_usd_micros: Option<i64>,
    pub schema_name: Option<String>,
    pub schema_valid: Option<bool>,
    pub repair_attempted: bool,
    pub error_message_safe: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContextBlock {
    pub source_id: String,
    pub source_kind: String,
    pub title: Option<String>,
    pub date: Option<String>,
    pub excerpt: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GroundedAskRequest {
    pub question: String,
    pub context_blocks: Vec<ContextBlock>,
    pub prompt_id: String,
    pub prompt_version: String,
    pub system_prompt: String,
    pub schema_name: String,
    pub json_schema: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StructuredRequest {
    pub feature: String,
    pub prompt_id: String,
    pub prompt_version: String,
    pub system_prompt: String,
    pub user_payload: serde_json::Value,
    pub schema_name: String,
    pub json_schema: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TranscriptionRequest {
    pub audio_bytes: Vec<u8>,
    pub filename: String,
    pub mime_type: String,
    pub prompt: Option<String>,
    pub language: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TranscriptionResponse {
    pub text: String,
    pub model: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpeechRequest {
    pub text: String,
    pub voice: Option<String>,
    pub response_format: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpeechResponse {
    pub audio_bytes: Vec<u8>,
    pub content_type: String,
    pub model: String,
}
