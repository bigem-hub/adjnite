use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::model::{Card, CheckIn, Goal, JournalEntry, Milestone, Task, WeeklyReview};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Goal,
    Milestone,
    Task,
    CheckIn,
    WeeklyReview,
    JournalEntry,
    Card,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Upsert,
    Delete,
}

/// Matches Pane 1 OpenAPI `SyncChange` (pull) shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncChange {
    pub change_id: String,
    pub entity_type: EntityKind,
    pub entity_id: String,
    pub op: Op,
    pub entity_version: u64,
    pub changed_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
}

/// Matches Pane 1 OpenAPI `SyncMutation` (push) shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncMutation {
    pub entity_type: EntityKind,
    pub entity_id: String,
    pub op: Op,
    pub base_version: u64,
    #[serde(default)]
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncPushRequest {
    pub device_id: String,
    pub changes: Vec<SyncMutation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncPushResponse {
    #[serde(default)]
    pub applied: Vec<AppliedChange>,
    #[serde(default)]
    pub conflicts: Vec<SyncConflict>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedChange {
    pub entity_type: EntityKind,
    pub entity_id: String,
    pub new_version: u64,
    pub changed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncConflict {
    pub entity_type: EntityKind,
    pub entity_id: String,
    pub reason: ConflictReason,
    pub server_version: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_payload: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictReason {
    VersionMismatch,
    Deleted,
    Validation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncPullResponse {
    pub changes: Vec<SyncChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tombstone {
    pub entity_type: EntityKind,
    pub entity_id: String,
    pub version: u64,
    pub deleted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "entity_type", content = "record", rename_all = "snake_case")]
pub enum Record {
    Goal(Goal),
    Milestone(Milestone),
    Task(Task),
    CheckIn(CheckIn),
    WeeklyReview(WeeklyReview),
    JournalEntry(JournalEntry),
    Card(Card),
}

/// Field-level last-writer-wins decision for a single record.
/// Rule: higher version wins. If versions tie, later `updated_at` wins.
/// If still tied, remote wins (server-authoritative tiebreak) to converge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeDecision {
    KeepLocal,
    KeepRemote,
    Merged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeResult {
    pub decision: MergeDecision,
    pub version: u64,
}

#[must_use]
pub fn lww(
    local_version: u64,
    local_updated: DateTime<Utc>,
    remote_version: u64,
    remote_updated: DateTime<Utc>,
) -> MergeResult {
    if local_version > remote_version {
        return MergeResult {
            decision: MergeDecision::KeepLocal,
            version: local_version,
        };
    }
    if remote_version > local_version {
        return MergeResult {
            decision: MergeDecision::KeepRemote,
            version: remote_version,
        };
    }
    if local_updated > remote_updated {
        return MergeResult {
            decision: MergeDecision::KeepLocal,
            version: local_version,
        };
    }
    // Tie or remote newer/equal: converge on remote.
    MergeResult {
        decision: MergeDecision::KeepRemote,
        version: remote_version,
    }
}

/// Merge a journal entry using a deterministic CRDT-lite rule:
/// - tombstone wins if its version is >= other side
/// - if text differs, keep the higher text_clock
/// - if clocks tie, keep lexicographically greater text and bump clock/version
#[must_use]
pub fn merge_journal(local: &JournalEntry, remote: &JournalEntry) -> JournalEntry {
    if remote.deleted_at.is_some() && remote.version >= local.version {
        return remote.clone();
    }
    if local.deleted_at.is_some() && local.version >= remote.version {
        return local.clone();
    }

    if local.text == remote.text {
        let decision = lww(
            local.version,
            local.updated_at,
            remote.version,
            remote.updated_at,
        );
        return if decision.decision == MergeDecision::KeepLocal {
            local.clone()
        } else {
            remote.clone()
        };
    }

    if local.text_clock > remote.text_clock {
        return local.clone();
    }
    if remote.text_clock > local.text_clock {
        return remote.clone();
    }

    // Same clock, different text: deterministic convergence.
    let mut winner = if local.text >= remote.text {
        local.clone()
    } else {
        remote.clone()
    };
    winner.text_clock = winner.text_clock.saturating_add(1);
    winner.version = winner
        .version
        .max(local.version)
        .max(remote.version)
        .saturating_add(1);
    winner.updated_at = local.updated_at.max(remote.updated_at);
    winner
}

pub fn validate_mutation(m: &SyncMutation) -> CoreResult<()> {
    if m.entity_id.trim().is_empty() {
        return Err(CoreError::Sync("entity_id is required".into()));
    }
    match m.op {
        Op::Delete => Ok(()),
        Op::Upsert => {
            if m.payload.is_null() {
                return Err(CoreError::Sync("upsert requires payload".into()));
            }
            Ok(())
        }
    }
}

pub fn validate_change(c: &SyncChange) -> CoreResult<()> {
    if c.change_id.trim().is_empty() {
        return Err(CoreError::Sync("change_id is required".into()));
    }
    if c.entity_id.trim().is_empty() {
        return Err(CoreError::Sync("entity_id is required".into()));
    }
    if c.entity_version == 0 {
        return Err(CoreError::Sync("entity_version must be >= 1".into()));
    }
    if c.op == Op::Upsert && c.payload.is_none() {
        return Err(CoreError::Sync("upsert change requires payload".into()));
    }
    Ok(())
}
