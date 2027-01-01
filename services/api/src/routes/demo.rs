use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{app::AppState, error::ApiError};
use adjnite_ai_gateway::AiGateway;

#[derive(Debug, Deserialize)]
pub struct PlanRequest {
    pub about_you: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub focus: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AskRequest {
    pub question: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Serialize)]
pub struct MetaResponse {
    pub name: &'static str,
    pub env: String,
    pub groq_configured: bool,
    pub mode: &'static str,
    pub note: &'static str,
}

pub async fn meta(State(state): State<AppState>) -> Json<MetaResponse> {
    Json(MetaResponse {
        name: "adjnite-api",
        env: state.config.env.clone(),
        groq_configured: !state.config.groq_api_key.trim().is_empty()
            && state.config.groq_api_key != "replace-with-groq-api-key",
        mode: "phase0-demo",
        note: "Demo endpoints use Groq server-side. Full DB/sync/auth flows are Phase 1+ stubs.",
    })
}

pub async fn plan(
    State(state): State<AppState>,
    Json(req): Json<PlanRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if req.about_you.trim().is_empty() {
        return Err(ApiError::bad_request("about_you is required"));
    }

    let system = "You are adjnite, a calm personal goal engine. Return ONLY valid JSON matching the schema. Be specific, realistic, and kind. No hype, no emojis, no filler phrases like 'Great question' or 'Let's dive in'. Base suggestions on the user's provided text; if information is missing, state assumptions plainly.";
    let user = json!({
        "about_you": req.about_you,
        "notes": req.notes,
        "focus": req.focus,
        "task": "Create a small 2027 plan: 3 year themes, 2 quarter goals, 3 weekly actions, overload_warnings, assumptions. Keep it doable."
    });
    let schema = json!({
        "type":"object",
        "required":["year_themes","quarters","weeks","overload_warnings","assumptions"],
        "additionalProperties": false,
        "properties":{
            "year_themes":{"type":"array","minItems":3,"maxItems":5,"items":{"$ref":"#/$defs/goal"}},
            "quarters":{"type":"array","minItems":1,"maxItems":4,"items":{"$ref":"#/$defs/goal"}},
            "weeks":{"type":"array","minItems":3,"maxItems":6,"items":{"$ref":"#/$defs/weeklyAction"}},
            "overload_warnings":{"type":"array","items":{"type":"string"}},
            "assumptions":{"type":"array","items":{"type":"string"}}
        },
        "$defs":{
            "goal":{
                "type":"object",
                "required":["title","horizon","life_area","why_this_fits_you","success_metric","difficulty","weekly_time_cost_minutes","milestones","evidence_refs"],
                "additionalProperties": false,
                "properties":{
                    "title":{"type":"string"},
                    "horizon":{"type":"string","enum":["year","quarter","week"]},
                    "life_area":{"type":["string","null"]},
                    "why_this_fits_you":{"type":"string"},
                    "success_metric":{"type":"string"},
                    "difficulty":{"type":"integer","minimum":1,"maximum":5},
                    "weekly_time_cost_minutes":{"type":"integer","minimum":0},
                    "milestones":{"type":"array","items":{"type":"string"}},
                    "evidence_refs":{"type":"array","items":{"type":"string"}}
                }
            },
            "weeklyAction":{
                "type":"object",
                "required":["title","goal_title","why_this_fits_you","estimated_minutes","evidence_refs"],
                "additionalProperties": false,
                "properties":{
                    "title":{"type":"string"},
                    "goal_title":{"type":"string"},
                    "why_this_fits_you":{"type":"string"},
                    "estimated_minutes":{"type":"integer","minimum":0},
                    "evidence_refs":{"type":"array","items":{"type":"string"}}
                }
            }
        }
    });

    let result = state
        .groq
        .structured_json(adjnite_ai_gateway::StructuredRequest {
            feature: "demo_plan".into(),
            prompt_id: "demo_plan".into(),
            prompt_version: "v1".into(),
            system_prompt: system.into(),
            user_payload: user,
            schema_name: "goal_plan".into(),
            json_schema: schema,
        })
        .await
        .map_err(|e| ApiError::unavailable(format!("AI request failed: {}", e)))?;

    Ok(Json(json!({"ok": true, "plan": result})))
}

pub async fn ask(
    State(state): State<AppState>,
    Json(req): Json<AskRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if req.question.trim().is_empty() {
        return Err(ApiError::bad_request("question is required"));
    }
    let system = "You are adjnite. Answer the user's question using only the notes they provided. If notes are empty or do not contain the answer, say so plainly. Return ONLY valid JSON matching the schema. No hype, no emojis.";
    let user = json!({
        "question": req.question,
        "notes": req.notes,
        "instructions":"Give a short grounded answer. Citations should reference the provided notes as source_kind='user_note' with a short excerpt."
    });
    let schema = json!({
        "type":"object",
        "required":["answer","citations","confidence","grounded","not_enough_data","follow_ups"],
        "additionalProperties": false,
        "properties":{
            "answer":{"type":"string"},
            "grounded":{"type":"boolean"},
            "confidence":{"type":"string","enum":["high","medium","low","none"]},
            "not_enough_data":{"type":"boolean"},
            "citations":{"type":"array","items":{
                "type":"object",
                "required":["label","source_id","chunk_id","entry_id","checkin_id","source_kind","title","date","excerpt","start_offset","end_offset"],
                "additionalProperties": false,
                "properties":{
                    "label":{"type":"string"},
                    "source_id":{"type":"string"},
                    "chunk_id":{"type":["string","null"]},
                    "entry_id":{"type":["string","null"]},
                    "checkin_id":{"type":["string","null"]},
                    "source_kind":{"type":"string"},
                    "title":{"type":["string","null"]},
                    "date":{"type":["string","null"]},
                    "excerpt":{"type":"string"},
                    "start_offset":{"type":["integer","null"]},
                    "end_offset":{"type":["integer","null"]}
                }
            }},
            "follow_ups":{"type":"array","maxItems":3,"items":{"type":"string"}}
        }
    });
    let result = state
        .groq
        .structured_json(adjnite_ai_gateway::StructuredRequest {
            feature: "demo_ask".into(),
            prompt_id: "demo_ask".into(),
            prompt_version: "v1".into(),
            system_prompt: system.into(),
            user_payload: user,
            schema_name: "ask_answer".into(),
            json_schema: schema,
        })
        .await
        .map_err(|e| ApiError::unavailable(format!("AI request failed: {}", e)))?;
    Ok(Json(json!({"ok": true, "result": result})))
}
