use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::model::{Goal, GoalStatus, Milestone, MilestoneStatus, Task, TaskStatus};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressSummary {
    pub goals_total: usize,
    pub goals_done: usize,
    pub milestones_total: usize,
    pub milestones_done: usize,
    pub tasks_done_this_week: usize,
    pub tasks_total_this_week: usize,
    pub streak_days: u32,
}

#[must_use]
pub fn goal_progress(goals: &[Goal]) -> (usize, usize) {
    let active_or_done: Vec<_> = goals
        .iter()
        .filter(|g| !matches!(g.status, GoalStatus::Dropped))
        .collect();
    let done = active_or_done
        .iter()
        .filter(|g| g.status == GoalStatus::Done)
        .count();
    (done, active_or_done.len())
}

#[must_use]
pub fn milestone_progress(milestones: &[Milestone]) -> (usize, usize) {
    let total = milestones.len();
    let done = milestones
        .iter()
        .filter(|m| m.status == MilestoneStatus::Done)
        .count();
    (done, total)
}

#[must_use]
pub fn tasks_in_week(tasks: &[Task], week_start: NaiveDate) -> Vec<&Task> {
    let week_end = week_start + chrono::Duration::days(7);
    tasks
        .iter()
        .filter(|t| {
            t.scheduled_for
                .is_some_and(|d| d >= week_start && d < week_end)
        })
        .collect()
}

#[must_use]
pub fn weekly_task_progress(tasks: &[Task], week_start: NaiveDate) -> (usize, usize) {
    let week = tasks_in_week(tasks, week_start);
    let total = week.len();
    let done = week.iter().filter(|t| t.status == TaskStatus::Done).count();
    (done, total)
}

/// Compute a daily check-in streak ending at `today` (inclusive) given dates
/// when the user checked in. Dates must be unique or duplicates; unsorted is ok.
#[must_use]
pub fn streak_days(mut checkin_dates: Vec<NaiveDate>, today: NaiveDate) -> u32 {
    checkin_dates.sort_unstable();
    checkin_dates.dedup();
    let mut streak = 0u32;
    let mut cursor = today;
    loop {
        if checkin_dates.binary_search(&cursor).is_ok() {
            streak += 1;
            if let Some(prev) = cursor.pred_opt() {
                cursor = prev;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    streak
}

#[must_use]
pub fn is_week_start(date: NaiveDate) -> bool {
    date.weekday() == chrono::Weekday::Mon
}
