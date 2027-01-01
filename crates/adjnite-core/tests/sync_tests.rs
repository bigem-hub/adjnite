use chrono::{DateTime, NaiveDate, Utc};

use adjnite_core::ids::{JournalEntryId, UserId};
use adjnite_core::model::JournalEntry;
use adjnite_core::sync::{
    lww, merge_journal, validate_mutation, EntityKind, MergeDecision, Op, SyncMutation,
};

fn dt(y: i32, m: u32, d: u32) -> DateTime<Utc> {
    DateTime::<Utc>::from_naive_utc_and_offset(
        NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
        Utc,
    )
}

#[test]
fn lww_higher_version_wins() {
    let r = lww(2, dt(2027, 1, 1), 1, dt(2027, 1, 2));
    assert_eq!(r.decision, MergeDecision::KeepLocal);
}

#[test]
fn lww_tie_breaks_to_remote_for_convergence() {
    let t = dt(2027, 1, 1);
    let r = lww(1, t, 1, t);
    assert_eq!(r.decision, MergeDecision::KeepRemote);
}

#[test]
fn journal_merge_uses_text_clock() {
    let base = JournalEntry {
        id: JournalEntryId::new(),
        user_id: UserId::new(),
        date: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
        text: "local".into(),
        text_clock: 2,
        version: 2,
        updated_at: dt(2027, 1, 2),
        deleted_at: None,
    };
    let remote = JournalEntry {
        text: "remote".into(),
        text_clock: 1,
        version: 3,
        ..base.clone()
    };
    let merged = merge_journal(&base, &remote);
    assert_eq!(merged.text, "local");
}

#[test]
fn journal_merge_tie_is_deterministic() {
    let a = JournalEntry {
        id: JournalEntryId::new(),
        user_id: UserId::new(),
        date: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
        text: "b".into(),
        text_clock: 1,
        version: 1,
        updated_at: dt(2027, 1, 1),
        deleted_at: None,
    };
    let b = JournalEntry {
        text: "a".into(),
        ..a.clone()
    };
    let m1 = merge_journal(&a, &b);
    let m2 = merge_journal(&b, &a);
    assert_eq!(m1.text, m2.text);
    assert_eq!(m1.text, "b");
    assert!(m1.text_clock >= 2);
}

#[test]
fn delete_mutation_validates() {
    let m = SyncMutation {
        entity_type: EntityKind::Task,
        entity_id: "abc".into(),
        op: Op::Delete,
        base_version: 1,
        payload: serde_json::json!({}),
    };
    assert!(validate_mutation(&m).is_ok());
}
