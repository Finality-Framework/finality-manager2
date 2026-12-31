//! Remote configuration and version checks.

use std::cmp::Ordering;

pub const CONFIG_URL: &str = "https://rainfall.aoh.moe/config/finality-v2.txt";
pub const WEBSITE_URL: &str = "https://finality.aoh.moe";

/// Reads a `key:value` field from the small remote configuration file, e.g.
/// `manager:1.2.0,loader:1.2.0`.
pub fn config_value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        for entry in line.split([',', ';']) {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            let pair = entry
                .split_once(':')
                .or_else(|| entry.split_once('='));
            let Some((name, value)) = pair else {
                continue;
            };
            if !name.trim().eq_ignore_ascii_case(key) {
                continue;
            }
            let value = value
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

pub fn manager_version(text: &str) -> Option<String> {
    config_value(text, "manager")
}

fn version_parts(version: &str) -> Vec<u64> {
    let trimmed = version
        .trim()
        .trim_start_matches(['v', 'V'])
        .trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    trimmed
        .split('.')
        .map(|part| {
            let digits: String = part
                .trim()
                .chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect();
            digits.parse::<u64>().unwrap_or(0)
        })
        .collect()
}

/// Compares dotted numeric version strings. Missing trailing components count
/// as zero, so `1.0` equals `1.0.0` and `1.0.0.1` is newer than `1.0.0`.
pub fn compare_versions(left: &str, right: &str) -> Ordering {
    let a = version_parts(left);
    let b = version_parts(right);
    let length = a.len().max(b.len());
    for index in 0..length {
        let x = a.get(index).copied().unwrap_or(0);
        let y = b.get(index).copied().unwrap_or(0);
        match x.cmp(&y) {
            Ordering::Equal => continue,
            other => return other,
        }
    }
    Ordering::Equal
}

pub fn is_newer(remote: &str, current: &str) -> bool {
    compare_versions(remote, current) == Ordering::Greater
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_manager_field() {
        assert_eq!(
            manager_version("manager:1000,loader:1000"),
            Some("1000".to_string())
        );
        assert_eq!(
            manager_version("loader: 2.0.0\nmanager: \"1.2.3\"\n"),
            Some("1.2.3".to_string())
        );
        assert_eq!(manager_version("loader:1000"), None);
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("1.0.1", "1.0.0"));
        assert!(is_newer("1.1", "1.0.9"));
        assert!(is_newer("v2.0.0", "1.9.9"));
        assert!(is_newer("1.0.0.1", "1.0.0"));
        assert!(is_newer("1000", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0", "1.0.0"));
        assert!(!is_newer("0.9.9", "1.0.0"));
    }
}
