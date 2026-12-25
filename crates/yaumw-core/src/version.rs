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

/// Compares the numbers of two versions. Unlike winget, GitHub does not do that.
pub fn is_newer(latest: &str, installed: &str) -> Option<bool> {
    let (mut latest, mut installed) = (numbers(latest)?, numbers(installed)?);
    // `2.4` and `2.4.0.0` are the same version.
    let length = latest.len().max(installed.len());
    latest.resize(length, 0);
    installed.resize(length, 0);
    Some(latest > installed)
}

fn numbers(version: &str) -> Option<Vec<u64>> {
    let version = version.trim().trim_start_matches(['v', 'V']);
    let end = version
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(version.len());
    let parts = version[..end].trim_end_matches('.').split('.');
    parts.map(|part| part.parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions_are_compared_by_their_numbers() {
        for (latest, installed, expected) in [
            ("2.4.0", "1.0.0", Some(true)),
            ("1.10", "1.9.5", Some(true)),
            ("2.4.0", "2.4", Some(false)),
            ("1.5.5", "1.5.5+73", Some(false)),
            ("1.4", "1.5", Some(false)),
            ("nightly", "1.5", None),
            ("1.5", "", None),
        ] {
            assert_eq!(
                is_newer(latest, installed),
                expected,
                "{latest} {installed}"
            );
        }
    }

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
