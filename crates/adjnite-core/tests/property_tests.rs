use chrono::{DateTime, NaiveDate, Utc};
use proptest::prelude::*;

use adjnite_core::ids::UserId;
use adjnite_core::model::Card;
use adjnite_core::model::{CapacityProfile, FactSource, UserFact};
use adjnite_core::plan::{build_plan, detect_overload, PlanRequest, ThemeInput};
use adjnite_core::progress::streak_days;
use adjnite_core::srs::{apply_review, ReviewOutcome};

proptest! {
    #[test]
    fn overload_warning_only_when_over_85pct(planned in 1u32..2000, capacity in 1u32..2000) {
        let w = detect_overload(planned, capacity);
        if planned > capacity {
            prop_assert!(w.iter().any(|x| x.code == "over_capacity"));
        } else if planned > (capacity * 85 / 100) {
            prop_assert!(w.iter().any(|x| x.code == "near_capacity"));
        } else {
            prop_assert!(w.is_empty());
        }
    }

    #[test]
    fn streak_is_never_negative_and_bounded(days_back in 0u32..40) {
        let today = NaiveDate::from_ymd_opt(2027, 6, 1).unwrap();
        let dates: Vec<NaiveDate> = (0..days_back).map(|i| today - chrono::Duration::days(i64::from(i))).collect();
        let s = streak_days(dates, today);
        prop_assert!(s <= days_back);
    }

    #[test]
    fn srs_interval_minimum_one(quality in 0u8..=5, interval in 0u16..365, ease in 1.3f32..3.0f32) {
        let today = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let card = Card {
            id: adjnite_core::ids::CardId::new(),
            user_id: UserId::new(),
            prompt: "p".into(),
            answer: "a".into(),
            due_on: today,
            interval_days: interval,
            ease,
            lapses: 0,
            version: 1,
            updated_at: DateTime::<Utc>::from_naive_utc_and_offset(today.and_hms_opt(0,0,0).unwrap(), Utc),
            deleted_at: None,
        };
        let next = apply_review(card, ReviewOutcome { quality }, today);
        prop_assert!(next.interval_days >= 1);
        prop_assert!(next.ease >= 1.3);
        prop_assert!(next.due_on >= today + chrono::Duration::days(1));
    }

    #[test]
    fn plan_never_panics_for_1_to_5_themes(n in 1usize..=5, cap in 30u32..600u32) {
        let themes: Vec<ThemeInput> = (0..n).map(|i| ThemeInput { title: format!("t{i}"), why: "why".into() }).collect();
        let req = PlanRequest {
            user_id: UserId::new(),
            year: 2027,
            themes,
            capacity: CapacityProfile { weekly_available_minutes: cap, max_daily_focus_tasks: 3, busy_blocks: vec![] },
            facts: vec![UserFact { id:"1".into(), label:"L".into(), value:"v".into(), source: FactSource::Manual }],
            start_date: NaiveDate::from_ymd_opt(2027,1,4).unwrap(),
        };
        let plan = build_plan(&req).unwrap();
        prop_assert_eq!(plan.goals.len(), n * 2);
        prop_assert_eq!(plan.tasks.len(), n);
    }
}
