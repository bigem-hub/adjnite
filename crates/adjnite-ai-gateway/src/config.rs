use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct GroqConfig {
    pub api_key: String,
    pub base_url: String,
    pub chat_model: String,
    pub chat_fallback_model: String,
    pub stt_model: String,
    pub tts_model: String,
    pub timeout_ms: u64,
    pub max_retries: u8,
}

impl std::fmt::Debug for GroqConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroqConfig")
            .field("api_key", &"[redacted]")
            .field("base_url", &self.base_url)
            .field("chat_model", &self.chat_model)
            .field("chat_fallback_model", &self.chat_fallback_model)
            .field("stt_model", &self.stt_model)
            .field("tts_model", &self.tts_model)
            .field("timeout_ms", &self.timeout_ms)
            .field("max_retries", &self.max_retries)
            .finish()
    }
}

impl GroqConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let api_key = std::env::var("GROQ_API_KEY").unwrap_or_default();
        Ok(Self {
            api_key,
            base_url: std::env::var("ADJNITE_GROQ_BASE_URL")
                .unwrap_or_else(|_| "https://api.groq.com/openai/v1".into()),
            chat_model: std::env::var("ADJNITE_GROQ_CHAT_MODEL")
                .unwrap_or_else(|_| "openai/gpt-oss-120b".into()),
            chat_fallback_model: std::env::var("ADJNITE_GROQ_CHAT_FALLBACK_MODEL")
                .unwrap_or_else(|_| "openai/gpt-oss-20b".into()),
            stt_model: std::env::var("ADJNITE_GROQ_STT_MODEL")
                .unwrap_or_else(|_| "whisper-large-v3-turbo".into()),
            tts_model: std::env::var("ADJNITE_GROQ_TTS_MODEL")
                .unwrap_or_else(|_| "canopylabs/orpheus-v1-english".into()),
            timeout_ms: std::env::var("ADJNITE_GROQ_TIMEOUT_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30_000),
            max_retries: std::env::var("ADJNITE_GROQ_MAX_RETRIES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2),
        })
    }

    pub fn has_key(&self) -> bool {
        !self.api_key.trim().is_empty() && self.api_key != "replace-with-groq-api-key"
    }
}

#[cfg(test)]
mod tests {
    use super::GroqConfig;

    #[test]
    fn loads_without_key() {
        std::env::remove_var("GROQ_API_KEY");
        let cfg = GroqConfig::from_env().unwrap();
        assert!(!cfg.has_key());
    }

    #[test]
    fn redacts_key_in_debug() {
        let cfg = GroqConfig {
            api_key: "secret-key".into(),
            base_url: "https://api.groq.com/openai/v1".into(),
            chat_model: "openai/gpt-oss-120b".into(),
            chat_fallback_model: "openai/gpt-oss-20b".into(),
            stt_model: "whisper-large-v3-turbo".into(),
            tts_model: "canopylabs/orpheus-v1-english".into(),
            timeout_ms: 30000,
            max_retries: 2,
        };
        let dbg = format!("{:?}", cfg);
        assert!(!dbg.contains("secret-key"));
        assert!(dbg.contains("[redacted]"));
    }
}
