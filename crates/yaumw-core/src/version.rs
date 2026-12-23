//! Reads version numbers as they occur in the wild.
//!
//! winget decides whether an update is newer. This module only tells new major
//! versions apart from small updates.

/// The first number of a version such as `v2.1.0`, `< 175.4` or `Demo 2024.3`.
pub fn major(version: &str) -> Option<u64> {
    let words = || {
        version
            .split_whitespace()
            .map(|word| word.trim_start_matches(['v', 'V', '(', '<']))
            .filter(|word| word.starts_with(|c: char| c.is_ascii_digit()))
    };
    // Prefers `2026.1.4` over the `4` in "Quail 4 2026.1.4".
    let word = words()
        .find(|word| word.contains('.'))
        .or_else(|| words().next())?;
    let digits = word.split(|c: char| !c.is_ascii_digit()).next()?;
    digits.parse().ok()
}

/// Whether an update may require a new license. Unknown versions do not count.
pub fn is_major_update(installed: Option<&str>, latest: Option<&str>) -> bool {
    match (installed.and_then(major), latest.and_then(major)) {
        (Some(installed), Some(latest)) => installed != latest,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_versions_are_found() {
        for (version, expected) in [
            ("7.23.0", Some(7)),
            ("v2.0.0", Some(2)),
            ("< 175.4.0.13459", Some(175)),
            ("02.09.01.70", Some(2)),
            ("0.4.28+2", Some(0)),
            ("Quail 4 2026.1.4", Some(2026)),
            ("26", Some(26)),
            ("Unknown", None),
            ("", None),
        ] {
            assert_eq!(major(version), expected, "{version}");
        }
    }

    #[test]
    fn only_known_versions_are_compared() {
        assert!(is_major_update(Some("15.2.0"), Some("16.0.0")));
        assert!(!is_major_update(Some("7.23.0"), Some("7.30.0")));
        assert!(!is_major_update(None, Some("2.0")));
        assert!(!is_major_update(Some("1.0"), None));
    }
}
