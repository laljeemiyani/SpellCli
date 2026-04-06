//! Fuzzy string matching utilities

use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;

/// Perform fuzzy matching on a string
pub fn fuzzy_match(pattern: &str, text: &str) -> Option<i64> {
    let matcher = SkimMatcherV2::default();
    matcher.fuzzy_match(text, pattern)
}

/// Check if a string fuzzy-matches another with minimum score
pub fn fuzzy_matches(pattern: &str, text: &str, min_score: i64) -> bool {
    fuzzy_match(pattern, text)
        .map(|score| score >= min_score)
        .unwrap_or(false)
}
