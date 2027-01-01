use std::env;

#[derive(Clone)]
pub struct Config {
    pub env: String,
    pub http_addr: String,
    pub database_url: String,
    pub redis_url: String,
    pub groq_api_key: String,
    pub groq_base_url: String,
    pub groq_chat_model: String,
    pub groq_chat_fallback_model: String,
    pub groq_stt_model: String,
    pub groq_tts_model: String,
    pub groq_timeout_ms: u64,
    pub groq_max_retries: u8,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("env", &self.env)
            .field("http_addr", &self.http_addr)
            .field("database_url", &"[redacted]")
            .field("redis_url", &"[redacted]")
            .field("groq_api_key", &"[redacted]")
            .field("groq_base_url", &self.groq_base_url)
            .field("groq_chat_model", &self.groq_chat_model)
            .field("groq_chat_fallback_model", &self.groq_chat_fallback_model)
            .field("groq_stt_model", &self.groq_stt_model)
            .field("groq_tts_model", &self.groq_tts_model)
            .field("groq_timeout_ms", &self.groq_timeout_ms)
            .field("groq_max_retries", &self.groq_max_retries)
            .finish()
    }
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        Ok(Self {
            env: env::var("ADJNITE_ENV").unwrap_or_else(|_| "development".into()),
            http_addr: env::var("ADJNITE_HTTP_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into()),
            database_url: env::var("ADJNITE_DATABASE_URL").unwrap_or_default(),
            redis_url: env::var("ADJNITE_REDIS_URL").unwrap_or_default(),
            groq_api_key: env::var("GROQ_API_KEY").unwrap_or_default(),
            groq_base_url: env::var("ADJNITE_GROQ_BASE_URL")
                .unwrap_or_else(|_| "https://api.groq.com/openai/v1".into()),
            groq_chat_model: env::var("ADJNITE_GROQ_CHAT_MODEL")
                .unwrap_or_else(|_| "openai/gpt-oss-120b".into()),
            groq_chat_fallback_model: env::var("ADJNITE_GROQ_CHAT_FALLBACK_MODEL")
                .unwrap_or_else(|_| "openai/gpt-oss-20b".into()),
            groq_stt_model: env::var("ADJNITE_GROQ_STT_MODEL")
                .unwrap_or_else(|_| "whisper-large-v3-turbo".into()),
            groq_tts_model: env::var("ADJNITE_GROQ_TTS_MODEL")
                .unwrap_or_else(|_| "canopylabs/orpheus-v1-english".into()),
            groq_timeout_ms: env::var("ADJNITE_GROQ_TIMEOUT_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30_000),
            groq_max_retries: env::var("ADJNITE_GROQ_MAX_RETRIES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2),
        })
    }

    pub fn validate_startup(&self) -> anyhow::Result<()> {
        if self.groq_api_key.trim().is_empty() {
            tracing::warn!(
                "GROQ_API_KEY is not set; AI endpoints will return unavailable until configured"
            );
        }
        Ok(())
    }

    pub fn groq_config(&self) -> adjnite_ai_gateway::GroqConfig {
        adjnite_ai_gateway::GroqConfig {
            api_key: self.groq_api_key.clone(),
            base_url: self.groq_base_url.clone(),
            chat_model: self.groq_chat_model.clone(),
            chat_fallback_model: self.groq_chat_fallback_model.clone(),
            stt_model: self.groq_stt_model.clone(),
            tts_model: self.groq_tts_model.clone(),
            timeout_ms: self.groq_timeout_ms,
            max_retries: self.groq_max_retries,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    fn base() -> Config {
        Config {
            env: "test".into(),
            http_addr: "127.0.0.1:8080".into(),
            database_url: "postgres://x".into(),
            redis_url: "redis://x".into(),
            groq_api_key: "test-key".into(),
            groq_base_url: "https://api.groq.com/openai/v1".into(),
            groq_chat_model: "openai/gpt-oss-120b".into(),
            groq_chat_fallback_model: "openai/gpt-oss-20b".into(),
            groq_stt_model: "whisper-large-v3-turbo".into(),
            groq_tts_model: "canopylabs/orpheus-v1-english".into(),
            groq_timeout_ms: 30_000,
            groq_max_retries: 2,
        }
    }

    #[test]
    fn allows_missing_groq_key_for_local_demo() {
        let mut cfg = base();
        cfg.groq_api_key = "".into();
        assert!(cfg.validate_startup().is_ok());
    }

    #[test]
    fn redacts_secrets_in_debug() {
        let mut cfg = base();
        cfg.database_url = "postgres://secret".into();
        cfg.redis_url = "redis://secret".into();
        cfg.groq_api_key = "super-secret".into();
        let dbg = format!("{:?}", cfg);
        assert!(!dbg.contains("super-secret"));
        assert!(!dbg.contains("postgres://secret"));
        assert!(dbg.contains("[redacted]"));
    }
}
