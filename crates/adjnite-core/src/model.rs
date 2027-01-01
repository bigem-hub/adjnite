use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{
    CardId, CheckInId, DeviceId, GoalId, JournalEntryId, MilestoneId, ReviewId, TaskId, UserId,
};

/// Minutes since midnight local-time are represented as `u16` for scheduling
/// inputs in this pure layer; timezone handling lives at the edges (API/app).
pub type Minutes = u16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfile {
    pub user_id: UserId,
    pub display_name: String,
    pub timezone: String, // IANA, validated at edges; kept as string in core
    pub weekly_capacity_minutes: u32,
    pub onboarded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalHorizon {
    Year,
    Quarter,
    Week,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    Draft,
    Active,
    Paused,
    Done,
    Dropped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    pub id: GoalId,
    pub user_id: UserId,
    pub parent_id: Option<GoalId>,
    pub horizon: GoalHorizon,
    pub title: String,
    pub why: String,
    pub why_this_fits_you: String,
    pub success_metric: String,
    pub target_date: Option<NaiveDate>,
    pub weekly_time_cost_minutes: u32,
    pub difficulty: Difficulty,
    pub status: GoalStatus,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneStatus {
    Pending,
    Done,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Milestone {
    pub id: MilestoneId,
    pub goal_id: GoalId,
    pub title: String,
    pub due_date: Option<NaiveDate>,
    pub status: MilestoneStatus,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    Done,
    Skipped,
    Moved,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub goal_id: Option<GoalId>,
    pub milestone_id: Option<MilestoneId>,
    pub title: String,
    pub why_this_fits_you: String,
    pub scheduled_for: Option<NaiveDate>,
    pub estimated_minutes: u16,
    pub difficulty: Difficulty,
    pub status: TaskStatus,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckInKind {
    Daily,
    Weekly,
    Voice,
    AdHoc,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckIn {
    pub id: CheckInId,
    pub user_id: UserId,
    pub kind: CheckInKind,
    pub text: String,
    pub mood_1_to_5: Option<u8>,
    pub energy_1_to_5: Option<u8>,
    pub created_at: DateTime<Utc>,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeeklyReview {
    pub id: ReviewId,
    pub user_id: UserId,
    pub week_start: NaiveDate,
    pub wins: Vec<String>,
    pub slips: Vec<String>,
    pub lesson: String,
    pub next_week_focus: String,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: JournalEntryId,
    pub user_id: UserId,
    pub date: NaiveDate,
    pub text: String,
    /// For CRDT merge of text: opaque logical/clock metadata owned by sync.
    pub text_clock: u64,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub id: CardId,
    pub user_id: UserId,
    pub prompt: String,
    pub answer: String,
    pub due_on: NaiveDate,
    pub interval_days: u16,
    pub ease: f32,
    pub lapses: u16,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub id: DeviceId,
    pub user_id: UserId,
    pub label: String,
    pub last_seen_at: Option<DateTime<Utc>>,
}

/// A normalized fact about the user that can be cited as "why this fits you".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserFact {
    pub id: String,
    pub label: String,
    pub value: String,
    pub source: FactSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactSource {
    Onboarding,
    Journal,
    HabitCsv,
    Calendar,
    CheckIn,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapacityProfile {
    pub weekly_available_minutes: u32,
    pub max_daily_focus_tasks: u8,
    pub busy_blocks: Vec<BusyBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusyBlock {
    pub weekday: u8, // 0=Mon .. 6=Sun
    pub start_minute: Minutes,
    pub end_minute: Minutes,
}
