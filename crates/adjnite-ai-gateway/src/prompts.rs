pub const BANNED_PHRASES: &[&str] = &["Great question", "Let's dive in", "unlock your potential"];

pub fn contains_banned_phrase(text: &str) -> bool {
    let lower = text.to_lowercase();
    BANNED_PHRASES
        .iter()
        .any(|p| lower.contains(&p.to_lowercase()))
}
#[cfg(test)]
mod tests {
    use crate::prompts::contains_banned_phrase;

    #[test]
    fn detects_banned_phrases_case_insensitive() {
        assert!(contains_banned_phrase("Great question - here is the plan"));
        assert!(contains_banned_phrase("let's dive in"));
        assert!(contains_banned_phrase("This will unlock your potential"));
        assert!(!contains_banned_phrase("Here is what your notes show."));
    }
}
