use chrono::{NaiveDate, Utc};

use adjnite_core::fallback::build_fallback_plan;
use adjnite_core::ids::UserId;
use adjnite_core::model::{CapacityProfile, FactSource, UserFact};
use adjnite_core::model::{Card, GoalHorizon};
use adjnite_core::plan::{build_plan, detect_overload, PlanRequest, ThemeInput};
use adjnite_core::progress::streak_days;
use adjnite_core::srs::{apply_review, ReviewOutcome};

#[test]
fn fallback_plan_is_small_and_deterministic() {
    let user = UserId::new();
    let facts = vec![UserFact {
        id: "f1".into(),
        label: "Energy".into(),
        value: "mornings work best".into(),
        source: FactSource::Onboarding,
    }];
    let cap = CapacityProfile {
        weekly_available_minutes: 180,
        max_daily_focus_tasks: 3,
        busy_blocks: vec![],
    };
    let start = NaiveDate::from_ymd_opt(2027, 1, 4).unwrap();
    let a = build_fallback_plan(user, &["health".into()], &facts, &cap, start);
    let b = build_fallback_plan(user, &["health".into()], &facts, &cap, start);
    assert_eq!(a.goals.len(), b.goals.len());
    assert_eq!(a.tasks.len(), 1);
    assert!(a.tasks[0].estimated_minutes <= 30);
    assert!(a.note.contains("AI is unavailable"));
}

#[test]
fn overload_detected() {
    let w = detect_overload(300, 180);
    assert_eq!(w[0].code, "over_capacity");
}

#[test]
fn plan_builds_three_layers() {
    let req = PlanRequest {
        user_id: UserId::new(),
        year: 2027,
        themes: vec![ThemeInput {
            title: "Health".into(),
            why: "feel better".into(),
        }],
        capacity: CapacityProfile {
            weekly_available_minutes: 240,
            max_daily_focus_tasks: 3,
            busy_blocks: vec![],
        },
        facts: vec![],
        start_date: NaiveDate::from_ymd_opt(2027, 1, 4).unwrap(),
    };
    let plan = build_plan(&req).unwrap();
    assert!(plan.goals.iter().any(|g| g.horizon == GoalHorizon::Year));
    assert!(plan.goals.iter().any(|g| g.horizon == GoalHorizon::Quarter));
    assert_eq!(plan.tasks.len(), 1);
}

#[test]
fn streak_counts_consecutive_days() {
    let today = NaiveDate::from_ymd_opt(2027, 1, 10).unwrap();
    let dates = vec![
        NaiveDate::from_ymd_opt(2027, 1, 10).unwrap(),
        NaiveDate::from_ymd_opt(2027, 1, 9).unwrap(),
        NaiveDate::from_ymd_opt(2027, 1, 8).unwrap(),
        NaiveDate::from_ymd_opt(2027, 1, 6).unwrap(),
    ];
    assert_eq!(streak_days(dates, today), 3);
}

#[test]
fn srs_lapse_resets_interval() {
    let today = NaiveDate::from_ymd_opt(2027, 1, 10).unwrap();
    let card = Card {
        id: adjnite_core::ids::CardId::new(),
        user_id: UserId::new(),
        prompt: "p".into(),
        answer: "a".into(),
        due_on: today,
        interval_days: 10,
        ease: 2.5,
        lapses: 0,
        version: 1,
        updated_at: Utc::now(),
        deleted_at: None,
    };
    let next = apply_review(card, ReviewOutcome { quality: 1 }, today);
    assert_eq!(next.interval_days, 1);
    assert_eq!(next.lapses, 1);
    assert_eq!(next.due_on, NaiveDate::from_ymd_opt(2027, 1, 11).unwrap());
}
