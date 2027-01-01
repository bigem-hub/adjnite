use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{GoalId, MilestoneId, TaskId, UserId};
use crate::model::{
    CapacityProfile, Difficulty, Goal, GoalHorizon, GoalStatus, Milestone, MilestoneStatus, Task,
    TaskStatus, UserFact,
};

/// Rule-based plan used when AI is unavailable. Deterministic, local, honest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FallbackPlan {
    pub goals: Vec<Goal>,
    pub milestones: Vec<Milestone>,
    pub tasks: Vec<Task>,
    pub note: String,
}

pub fn build_fallback_plan(
    user_id: UserId,
    themes: &[String],
    facts: &[UserFact],
    capacity: &CapacityProfile,
    start: NaiveDate,
) -> FallbackPlan {
    let why = if let Some(f) = facts.first() {
        format!(
            "Based on what you told us ({}: {}), kept small on purpose.",
            f.label.to_lowercase(),
            f.value
        )
    } else {
        "Kept small on purpose because we're planning without AI context. You can refine this later.".into()
    };

    let selected: Vec<String> = if themes.is_empty() {
        vec!["health".into(), "learning".into(), "relationships".into()]
    } else {
        themes.iter().take(3).cloned().collect()
    };

    let per_goal_minutes =
        (capacity.weekly_available_minutes / (selected.len() as u32).max(1)).clamp(30, 180);
    let mut goals = Vec::new();
    let mut milestones = Vec::new();
    let mut tasks = Vec::new();

    for (idx, theme) in selected.iter().enumerate() {
        let goal_id = GoalId::new();
        let q_id = GoalId::new();
        let ms_id = MilestoneId::new();
        let title = theme.trim();
        let title = if title.is_empty() {
            "focus goal"
        } else {
            title
        };

        goals.push(Goal {
            id: goal_id,
            user_id,
            parent_id: None,
            horizon: GoalHorizon::Year,
            title: format!("2027: {title}"),
            why: format!("You named {title} as a priority."),
            why_this_fits_you: why.clone(),
            success_metric: format!("Weekly action completed 3 out of 4 weeks for {title}."),
            target_date: NaiveDate::from_ymd_opt(2027, 12, 31),
            weekly_time_cost_minutes: per_goal_minutes,
            difficulty: Difficulty::Medium,
            status: GoalStatus::Active,
            version: 1,
            updated_at: Utc::now(),
            deleted_at: None,
        });

        goals.push(Goal {
            id: q_id,
            user_id,
            parent_id: Some(goal_id),
            horizon: GoalHorizon::Quarter,
            title: format!("Q1: build a {title} routine"),
            why: "Start with a routine small enough to survive busy weeks.".into(),
            why_this_fits_you: why.clone(),
            success_metric: "One small action done each week.".into(),
            target_date: start.checked_add_signed(chrono::Duration::days(84)),
            weekly_time_cost_minutes: per_goal_minutes,
            difficulty: Difficulty::Easy,
            status: GoalStatus::Active,
            version: 1,
            updated_at: Utc::now(),
            deleted_at: None,
        });

        milestones.push(Milestone {
            id: ms_id,
            goal_id: q_id,
            title: format!("Do the first {title} action 3 times"),
            due_date: start.checked_add_signed(chrono::Duration::days(21)),
            status: MilestoneStatus::Pending,
            version: 1,
            updated_at: Utc::now(),
            deleted_at: None,
        });

        tasks.push(Task {
            id: TaskId::new(),
            goal_id: Some(q_id),
            milestone_id: Some(ms_id),
            title: format!("15-minute {title} action"),
            why_this_fits_you: why.clone(),
            scheduled_for: start.checked_add_signed(chrono::Duration::days(idx as i64)),
            estimated_minutes: 15,
            difficulty: Difficulty::Easy,
            status: TaskStatus::Todo,
            version: 1,
            updated_at: Utc::now(),
            deleted_at: None,
        });
    }

    FallbackPlan {
        goals,
        milestones,
        tasks,
        note: "AI is unavailable, so this is a simple rule-based starter plan. It is intentionally small and adjustable.".into(),
    }
}
