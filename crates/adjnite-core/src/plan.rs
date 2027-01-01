use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::ids::UserId;
use crate::model::{
    CapacityProfile, Difficulty, Goal, GoalHorizon, GoalStatus, Milestone, Task, UserFact,
};

/// Input for deterministic planning. The AI layer may produce richer prose, but
/// the plan shape and capacity math are enforced here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanRequest {
    pub user_id: UserId,
    pub year: i32,
    pub themes: Vec<ThemeInput>,
    pub capacity: CapacityProfile,
    pub facts: Vec<UserFact>,
    pub start_date: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeInput {
    pub title: String,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanDraft {
    pub goals: Vec<Goal>,
    pub milestones: Vec<Milestone>,
    pub tasks: Vec<Task>,
    pub warnings: Vec<PlanWarning>,
    pub total_weekly_minutes: u32,
    pub capacity_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanWarning {
    pub code: String,
    pub message: String,
}

pub fn build_plan(request: &PlanRequest) -> CoreResult<PlanDraft> {
    if request.themes.is_empty() {
        return Err(CoreError::Validation(
            "at least one theme is required".into(),
        ));
    }
    if request.themes.len() > 5 {
        return Err(CoreError::Validation("maximum 5 year themes".into()));
    }
    if request.capacity.weekly_available_minutes == 0 {
        return Err(CoreError::Validation("weekly capacity must be > 0".into()));
    }

    let mut goals = Vec::new();
    let mut milestones = Vec::new();
    let mut tasks = Vec::new();
    let mut total_weekly_minutes: u32 = 0;

    let fit = why_this_fits_you(&request.facts);

    for (i, theme) in request.themes.iter().enumerate() {
        let year_goal = Goal {
            id: crate::ids::GoalId::new(),
            user_id: request.user_id,
            parent_id: None,
            horizon: GoalHorizon::Year,
            title: theme.title.trim().to_string(),
            why: theme.why.trim().to_string(),
            why_this_fits_you: fit.clone(),
            success_metric: format!("Complete quarterly milestones for {}", theme.title.trim()),
            target_date: NaiveDate::from_ymd_opt(request.year, 12, 31),
            weekly_time_cost_minutes: 0, // rolled up below
            difficulty: Difficulty::Medium,
            status: GoalStatus::Draft,
            version: 1,
            updated_at: chrono::Utc::now(),
            deleted_at: None,
        };

        let quarter_goal = Goal {
            id: crate::ids::GoalId::new(),
            user_id: request.user_id,
            parent_id: Some(year_goal.id),
            horizon: GoalHorizon::Quarter,
            title: format!("Q1: {}", theme.title.trim()),
            why: format!("First concrete step toward {}", theme.title.trim()),
            why_this_fits_you: fit.clone(),
            success_metric: "2 weekly actions completed consistently".into(),
            target_date: request
                .start_date
                .checked_add_signed(chrono::Duration::days(84)),
            weekly_time_cost_minutes: 90,
            difficulty: Difficulty::Medium,
            status: GoalStatus::Draft,
            version: 1,
            updated_at: chrono::Utc::now(),
            deleted_at: None,
        };

        let ms = Milestone {
            id: crate::ids::MilestoneId::new(),
            goal_id: quarter_goal.id,
            title: format!("Milestone 1 for {}", theme.title.trim()),
            due_date: request
                .start_date
                .checked_add_signed(chrono::Duration::days(21)),
            status: crate::model::MilestoneStatus::Pending,
            version: 1,
            updated_at: chrono::Utc::now(),
            deleted_at: None,
        };

        let task = Task {
            id: crate::ids::TaskId::new(),
            goal_id: Some(quarter_goal.id),
            milestone_id: Some(ms.id),
            title: format!("First small action: {}", theme.title.trim()),
            why_this_fits_you: fit.clone(),
            scheduled_for: request
                .start_date
                .checked_add_signed(chrono::Duration::days(i as i64)),
            estimated_minutes: 30,
            difficulty: Difficulty::Easy,
            status: crate::model::TaskStatus::Todo,
            version: 1,
            updated_at: chrono::Utc::now(),
            deleted_at: None,
        };

        total_weekly_minutes =
            total_weekly_minutes.saturating_add(quarter_goal.weekly_time_cost_minutes);
        goals.push(year_goal);
        goals.push(quarter_goal);
        milestones.push(ms);
        tasks.push(task);
    }

    let warnings = detect_overload(
        total_weekly_minutes,
        request.capacity.weekly_available_minutes,
    );

    Ok(PlanDraft {
        goals,
        milestones,
        tasks,
        warnings,
        total_weekly_minutes,
        capacity_minutes: request.capacity.weekly_available_minutes,
    })
}

#[must_use]
pub fn why_this_fits_you(facts: &[UserFact]) -> String {
    facts.first().map_or_else(
        || {
            "Fits you because you chose this as a priority; we'll refine it as we learn more."
                .into()
        },
        |fact| {
            format!(
                "Fits you because {}: {}.",
                fact.label.to_lowercase(),
                fact.value
            )
        },
    )
}

#[must_use]
pub fn detect_overload(planned_minutes: u32, capacity_minutes: u32) -> Vec<PlanWarning> {
    let mut warnings = Vec::new();
    if planned_minutes > capacity_minutes {
        warnings.push(PlanWarning {
            code: "over_capacity".into(),
            message: format!(
                "Planned {planned_minutes} min/week exceeds your {capacity_minutes} min/week capacity. Reduce scope or drop a goal."
            ),
        });
    } else if planned_minutes > (capacity_minutes * 85 / 100) {
        warnings.push(PlanWarning {
            code: "near_capacity".into(),
            message: format!(
                "Planned {planned_minutes} min/week uses over 85% of your {capacity_minutes} min/week capacity. Leave buffer for life."
            ),
        });
    }
    warnings
}
