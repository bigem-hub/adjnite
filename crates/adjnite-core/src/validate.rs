use crate::error::{CoreError, CoreResult};
use crate::model::{Goal, Milestone, Task, UserProfile};

pub fn validate_profile(p: &UserProfile) -> CoreResult<()> {
    if p.display_name.trim().is_empty() {
        return Err(CoreError::Validation("display_name is required".into()));
    }
    if p.weekly_capacity_minutes == 0 {
        return Err(CoreError::Validation(
            "weekly_capacity_minutes must be > 0".into(),
        ));
    }
    if p.weekly_capacity_minutes > 7 * 24 * 60 {
        return Err(CoreError::Validation(
            "weekly_capacity_minutes is unrealistic".into(),
        ));
    }
    Ok(())
}

pub fn validate_goal(goal: &Goal) -> CoreResult<()> {
    if goal.title.trim().is_empty() {
        return Err(CoreError::Validation("goal title is required".into()));
    }
    if goal.why.trim().is_empty() {
        return Err(CoreError::Validation("goal why is required".into()));
    }
    if goal.success_metric.trim().is_empty() {
        return Err(CoreError::Validation(
            "goal success_metric is required".into(),
        ));
    }
    if goal.weekly_time_cost_minutes > 7 * 24 * 60 {
        return Err(CoreError::Validation(
            "goal weekly_time_cost_minutes is unrealistic".into(),
        ));
    }
    Ok(())
}

pub fn validate_task(task: &Task) -> CoreResult<()> {
    if task.title.trim().is_empty() {
        return Err(CoreError::Validation("task title is required".into()));
    }
    if task.estimated_minutes == 0 {
        return Err(CoreError::Validation(
            "task estimated_minutes must be > 0".into(),
        ));
    }
    Ok(())
}

pub fn validate_milestone(ms: &Milestone) -> CoreResult<()> {
    if ms.title.trim().is_empty() {
        return Err(CoreError::Validation("milestone title is required".into()));
    }
    Ok(())
}
