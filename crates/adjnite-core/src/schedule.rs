use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::TaskId;
use crate::model::{CapacityProfile, Task, TaskStatus};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleSlot {
    pub task_id: TaskId,
    pub date: NaiveDate,
    pub start_minute: u16,
    pub end_minute: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayPlan {
    pub date: NaiveDate,
    pub slots: Vec<ScheduleSlot>,
    pub total_minutes: u16,
}

#[must_use]
pub fn schedule_week(tasks: &[Task], capacity: &CapacityProfile, week_start: NaiveDate) -> Vec<DayPlan> {
    let mut days: Vec<DayPlan> = (0..7_i64)
        .map(|i| DayPlan {
            date: week_start + Duration::days(i),
            slots: Vec::new(),
            total_minutes: 0,
        })
        .collect();

    let max_per_day = usize::from(capacity.max_daily_focus_tasks.max(1));
    let mut day_index = 0usize;

    for task in tasks.iter().filter(|t| t.status == TaskStatus::Todo) {
        let mut placed = false;
        for _ in 0..7 {
            let idx = day_index % 7;
            let slots_len = days[idx].slots.len();
            if slots_len < max_per_day {
                let start = 9 * 60 + (u16::try_from(slots_len).unwrap_or(0) * 60);
                let end = start.saturating_add(task.estimated_minutes);
                let day = &mut days[idx];
                day.slots.push(ScheduleSlot {
                    task_id: task.id,
                    date: day.date,
                    start_minute: start,
                    end_minute: end,
                });
                day.total_minutes = day.total_minutes.saturating_add(task.estimated_minutes);
                day_index += 1;
                placed = true;
                break;
            }
            day_index += 1;
        }
        if !placed {
            // Overfull week: leave unscheduled; caller sees mismatch via warnings/overload.
            break;
        }
    }

    days
}

#[must_use]
pub fn replan_after_slip(
    mut tasks: Vec<Task>,
    now: DateTime<Utc>,
    today: NaiveDate,
    horizon_days: i64,
) -> Vec<Task> {
    let limit = today + Duration::days(horizon_days.max(1));
    for task in &mut tasks {
        if task.status == TaskStatus::Todo {
            if let Some(scheduled) = task.scheduled_for {
                if scheduled < today {
                    // No guilt: move forward, keep the task.
                    task.scheduled_for = Some(today);
                    task.updated_at = now;
                    task.version = task.version.saturating_add(1);
                    // status remains Todo; caller may mark as Moved in UI if desired
                } else if scheduled > limit {
                    task.scheduled_for = Some(limit);
                    task.updated_at = now;
                    task.version = task.version.saturating_add(1);
                }
            }
        }
    }
    tasks
}
