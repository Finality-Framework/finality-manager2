use std::path::PathBuf;

use crate::keyfile::{escape_value, format_list, KeyFile};

#[derive(Default)]
pub struct Config {
    pub language: Option<String>,
    pub debug: bool,
    pub paths: Vec<String>,
}

fn parse_bool(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "true" | "1")
}

pub fn config_path() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(".finality-manager.properties")
}

pub fn config_exists() -> bool {
    config_path().is_file()
}

pub fn config_load() -> Config {
    let mut config = Config::default();
    let Ok(text) = std::fs::read_to_string(config_path()) else {
        return config;
    };
    let key_file = KeyFile::parse(&text);
    config.language = key_file.get("ui", "language");
    config.debug = key_file
        .get("loader", "debug")
        .as_deref()
        .map(parse_bool)
        .unwrap_or(false);
    config.paths = key_file.get_list("instances", "paths");
    config
}

pub fn config_save(language: &str, debug: bool, paths: &[String]) {
    let mut unique: Vec<String> = Vec::new();
    for path in paths {
        if !unique.iter().any(|existing| existing == path) {
            unique.push(path.clone());
        }
    }
    let mut out = String::new();
    if !unique.is_empty() {
        out.push_str("[instances]\npaths=");
        out.push_str(&format_list(&unique));
        out.push_str("\n\n");
    }
    out.push_str("[loader]\ndebug=");
    out.push_str(if debug { "true" } else { "false" });
    out.push_str("\n\n");
    out.push_str("[ui]\nlanguage=");
    let language = if language.is_empty() { "zh-CN" } else { language };
    out.push_str(&escape_value(language, false));
    out.push('\n');
    let _ = std::fs::write(config_path(), out);
}
