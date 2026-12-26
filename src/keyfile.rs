//! Minimal GLib key-file compatible reader/writer helpers used by the
//! Finality configuration and playlist formats.

pub struct KeyFile {
    groups: Vec<(String, Vec<(String, String)>)>,
}

impl KeyFile {
    pub fn parse(text: &str) -> Self {
        let mut groups: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                let name = trimmed[1..trimmed.len() - 1].to_string();
                groups.push((name, Vec::new()));
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some((_, entries)) = groups.last_mut() else {
                continue;
            };
            entries.push((
                key.trim().to_string(),
                value.trim_start().trim_end().to_string(),
            ));
        }
        Self { groups }
    }

    pub fn get_raw(&self, group: &str, key: &str) -> Option<&str> {
        for (name, entries) in self.groups.iter().rev() {
            if name != group {
                continue;
            }
            for (entry_key, value) in entries.iter().rev() {
                if entry_key == key {
                    return Some(value);
                }
            }
        }
        None
    }

    pub fn get(&self, group: &str, key: &str) -> Option<String> {
        self.get_raw(group, key).map(unescape)
    }

    pub fn get_list_opt(&self, group: &str, key: &str) -> Option<Vec<String>> {
        self.get_raw(group, key).map(split_list)
    }

    pub fn get_list(&self, group: &str, key: &str) -> Vec<String> {
        self.get_list_opt(group, key).unwrap_or_default()
    }

    pub fn groups(&self) -> &[(String, Vec<(String, String)>)] {
        &self.groups
    }
}

pub fn unescape(raw: &str) -> String {
    let mut out = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('s') => out.push(' '),
            Some('\\') => out.push('\\'),
            Some(';') => out.push(';'),
            Some('#') => out.push('#'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if let Ok(value) = u32::from_str_radix(&hex, 16) {
                    if let Some(ch) = char::from_u32(value) {
                        out.push(ch);
                        continue;
                    }
                }
                out.push_str("\\u");
                out.push_str(&hex);
            }
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

pub fn escape_value(value: &str, escape_semicolon: bool) -> String {
    let mut out = String::new();
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ';' if escape_semicolon => out.push_str("\\;"),
            other => out.push(other),
        }
    }
    out
}

pub fn split_list(raw: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            current.push('\\');
            if let Some(next) = chars.next() {
                current.push(next);
            }
        } else if c == ';' {
            if !current.is_empty() {
                parts.push(unescape(&current));
                current.clear();
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        parts.push(unescape(&current));
    }
    parts
}

pub fn format_list(values: &[String]) -> String {
    if values.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for value in values {
        out.push_str(&escape_value(value, true));
        out.push(';');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_groups_lists_and_escapes() {
        let parsed = KeyFile::parse(
            "[state]\nactive=abc\n\n[playlist-0]\nid=abc\nname=My\\sPlaylist\nmods=local:A\\;B;workshop:42;\n",
        );
        assert_eq!(parsed.get("state", "active"), Some("abc".to_string()));
        assert_eq!(parsed.get("playlist-0", "name"), Some("My Playlist".to_string()));
        assert_eq!(
            parsed.get_list("playlist-0", "mods"),
            vec!["local:A;B".to_string(), "workshop:42".to_string()]
        );
        assert_eq!(
            format_list(&["local:A;B".to_string(), "workshop:42".to_string()]),
            "local:A\\;B;workshop:42;"
        );
    }
}
