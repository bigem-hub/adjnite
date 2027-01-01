use chrono::{Duration, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::model::Card;

/// SM-2 inspired, deterministic, small-scope scheduler for goal-reminder cards.
/// Quality: 0-5 (0=forgot, 5=easy). Keeps ease >= 1.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewOutcome {
    pub quality: u8, // 0..=5
}

pub fn apply_review(mut card: Card, outcome: ReviewOutcome, today: NaiveDate) -> Card {
    let q = outcome.quality.min(5) as f32;
    let mut ease = card.ease + (0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02));
    if ease < 1.3 {
        ease = 1.3;
    }

    let (interval_days, lapses) = if outcome.quality < 3 {
        (1u16, card.lapses.saturating_add(1))
    } else {
        let next = match card.interval_days {
            0 => 1,
            1 => 6,
            n => ((n as f32) * ease).round().clamp(1.0, 365.0) as u16,
        };
        (next, card.lapses)
    };

    card.ease = ease;
    card.interval_days = interval_days;
    card.lapses = lapses;
    card.due_on = today + Duration::days(i64::from(interval_days));
    card.version = card.version.saturating_add(1);
    card
}

pub fn due_cards(cards: &[Card], today: NaiveDate) -> Vec<&Card> {
    cards
        .iter()
        .filter(|c| c.due_on <= today && c.deleted_at.is_none())
        .collect()
}
