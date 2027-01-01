use crate::{config::GroqConfig, error::GatewayError, models::*};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde_json::json;
use std::time::Instant;

/// The only place allowed to call Groq. API/worker use this trait.
pub trait AiGateway {
    fn structured_json(
        &self,
        req: StructuredRequest,
    ) -> impl std::future::Future<Output = Result<serde_json::Value, GatewayError>> + Send;
    fn ask_grounded(
        &self,
        req: GroundedAskRequest,
    ) -> impl std::future::Future<Output = Result<serde_json::Value, GatewayError>> + Send;
    fn transcribe(
        &self,
        req: TranscriptionRequest,
    ) -> impl std::future::Future<Output = Result<TranscriptionResponse, GatewayError>> + Send;
    fn synthesize_speech(
        &self,
        req: SpeechRequest,
    ) -> impl std::future::Future<Output = Result<SpeechResponse, GatewayError>> + Send;
}

#[derive(Clone, Debug)]
pub struct GroqGateway {
    pub config: GroqConfig,
    http: reqwest::Client,
}

impl GroqGateway {
    pub fn new(config: GroqConfig) -> Result<Self, GatewayError> {
        if config.api_key.trim().is_empty() {
            return Err(GatewayError::MissingApiKey);
        }
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(config.timeout_ms))
            .build()
            .map_err(|e| GatewayError::Request(e.to_string()))?;
        Ok(Self { config, http })
    }

    pub fn redact_for_log(&self) -> &'static str {
        "[redacted]"
    }

    fn auth_header(&self) -> String {
        format!("Bearer {}", self.config.api_key)
    }

    async fn post_chat(
        &self,
        model: &str,
        system: &str,
        user: &str,
        schema_name: &str,
        schema: &serde_json::Value,
    ) -> Result<String, GatewayError> {
        let body = json!({
            "model": model,
            "temperature": 0.2,
            "messages": [
                {"role":"system","content": system},
                {"role":"user","content": user}
            ],
            "response_format": {
                "type": "json_schema",
                "json_schema": {
                    "name": schema_name,
                    "strict": true,
                    "schema": schema
                }
            }
        });

        let mut last_err = None;
        for attempt in 0..=self.config.max_retries {
            let resp = self
                .http
                .post(format!(
                    "{}/chat/completions",
                    self.config.base_url.trim_end_matches('/')
                ))
                .header(AUTHORIZATION, self.auth_header())
                .header(CONTENT_TYPE, "application/json")
                .json(&body)
                .send()
                .await;
            match resp {
                Ok(r) if r.status().is_success() => {
                    let v: serde_json::Value = r
                        .json()
                        .await
                        .map_err(|e| GatewayError::InvalidResponse(e.to_string()))?;
                    let content = v["choices"][0]["message"]["content"]
                        .as_str()
                        .ok_or_else(|| GatewayError::InvalidResponse("missing content".into()))?;
                    return Ok(content.to_string());
                }
                Ok(r) if r.status().as_u16() == 429 || r.status().is_server_error() => {
                    last_err = Some(GatewayError::Request(format!("status {}", r.status())));
                    if attempt < self.config.max_retries {
                        let backoff = 250u64 * 2u64.pow(attempt as u32);
                        tokio::time::sleep(std::time::Duration::from_millis(backoff)).await;
                        continue;
                    }
                }
                Ok(r) => {
                    let status = r.status();
                    let text = r.text().await.unwrap_or_default();
                    return Err(GatewayError::Request(format!("status {status}: {text}")));
                }
                Err(e) => {
                    last_err = Some(GatewayError::Request(e.to_string()));
                    if attempt < self.config.max_retries {
                        let backoff = 250u64 * 2u64.pow(attempt as u32);
                        tokio::time::sleep(std::time::Duration::from_millis(backoff)).await;
                        continue;
                    }
                }
            }
        }
        Err(last_err.unwrap_or(GatewayError::Unavailable))
    }

    fn parse_and_validate(&self, content: &str) -> Result<serde_json::Value, GatewayError> {
        let parsed: serde_json::Value = serde_json::from_str(content)
            .map_err(|e| GatewayError::InvalidResponse(format!("invalid json: {e}")))?;
        // Schema validation hook: full JSON-schema validation wired in Phase 2 with jsonschema crate.
        Ok(parsed)
    }
}

impl AiGateway for GroqGateway {
    async fn structured_json(
        &self,
        req: StructuredRequest,
    ) -> Result<serde_json::Value, GatewayError> {
        let _started = Instant::now();
        let user = serde_json::to_string(&req.user_payload)
            .map_err(|e| GatewayError::InvalidResponse(e.to_string()))?;
        let content = self
            .post_chat(
                &self.config.chat_model,
                &req.system_prompt,
                &user,
                &req.schema_name,
                &req.json_schema,
            )
            .await?;
        match self.parse_and_validate(&content) {
            Ok(v) => Ok(v),
            Err(_) => {
                // one repair retry
                let repair_system = format!("{}\n\nYour previous output was invalid JSON for the schema. Return ONLY valid JSON matching the schema.", req.system_prompt);
                let repaired = self
                    .post_chat(
                        &self.config.chat_model,
                        &repair_system,
                        &user,
                        &req.schema_name,
                        &req.json_schema,
                    )
                    .await?;
                self.parse_and_validate(&repaired)
            }
        }
    }

    async fn ask_grounded(
        &self,
        req: GroundedAskRequest,
    ) -> Result<serde_json::Value, GatewayError> {
        let user = json!({
            "question": req.question,
            "context_blocks": req.context_blocks,
            "instructions": "Answer only from context_blocks. Cite source_id/chunk_id/entry_id/checkin_id used. If unsupported, say so plainly."
        });
        self.structured_json(StructuredRequest {
            feature: "ask".into(),
            prompt_id: req.prompt_id,
            prompt_version: req.prompt_version,
            system_prompt: req.system_prompt,
            user_payload: user,
            schema_name: req.schema_name,
            json_schema: req.json_schema,
        })
        .await
    }

    async fn transcribe(
        &self,
        req: TranscriptionRequest,
    ) -> Result<TranscriptionResponse, GatewayError> {
        let part = reqwest::multipart::Part::bytes(req.audio_bytes)
            .file_name(req.filename)
            .mime_str(&req.mime_type)
            .map_err(|e| GatewayError::Request(e.to_string()))?;
        let mut form = reqwest::multipart::Form::new()
            .text("model", self.config.stt_model.clone())
            .text("response_format", "json")
            .part("file", part);
        if let Some(p) = req.prompt {
            form = form.text("prompt", p);
        }
        if let Some(l) = req.language {
            form = form.text("language", l);
        }

        let resp = self
            .http
            .post(format!(
                "{}/audio/transcriptions",
                self.config.base_url.trim_end_matches('/')
            ))
            .header(AUTHORIZATION, self.auth_header())
            .multipart(form)
            .send()
            .await
            .map_err(|e| GatewayError::Request(e.to_string()))?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(GatewayError::Request(format!("status {status}: {text}")));
        }
        let v: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GatewayError::InvalidResponse(e.to_string()))?;
        let text = v["text"]
            .as_str()
            .ok_or_else(|| GatewayError::InvalidResponse("missing text".into()))?
            .to_string();
        Ok(TranscriptionResponse {
            text,
            model: self.config.stt_model.clone(),
        })
    }

    async fn synthesize_speech(&self, req: SpeechRequest) -> Result<SpeechResponse, GatewayError> {
        let body = json!({
            "model": self.config.tts_model,
            "input": req.text,
            "voice": req.voice.unwrap_or_else(|| "troy".into()),
            "response_format": req.response_format.unwrap_or_else(|| "wav".into())
        });
        let resp = self
            .http
            .post(format!(
                "{}/audio/speech",
                self.config.base_url.trim_end_matches('/')
            ))
            .header(AUTHORIZATION, self.auth_header())
            .header(CONTENT_TYPE, "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| GatewayError::Request(e.to_string()))?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(GatewayError::Request(format!("status {status}: {text}")));
        }
        let content_type = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("audio/wav")
            .to_string();
        let audio_bytes = resp
            .bytes()
            .await
            .map_err(|e| GatewayError::InvalidResponse(e.to_string()))?
            .to_vec();
        Ok(SpeechResponse {
            audio_bytes,
            content_type,
            model: self.config.tts_model.clone(),
        })
    }
}
