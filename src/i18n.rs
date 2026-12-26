use std::collections::HashMap;
use std::sync::OnceLock;

use crate::keyfile::KeyFile;

const EN_PROPERTIES: &str = include_str!("../res/en.properties");
const ZH_CN_PROPERTIES: &str = include_str!("../res/zh-CN.properties");
const ZH_TW_PROPERTIES: &str = include_str!("../res/zh-TW.properties");

fn catalog(language: &str) -> &'static HashMap<String, String> {
    static EN: OnceLock<HashMap<String, String>> = OnceLock::new();
    static ZH_CN: OnceLock<HashMap<String, String>> = OnceLock::new();
    static ZH_TW: OnceLock<HashMap<String, String>> = OnceLock::new();

    match supported_language(language) {
        "en" => EN.get_or_init(|| parse_catalog(EN_PROPERTIES)),
        "zh-TW" => ZH_TW.get_or_init(|| parse_catalog(ZH_TW_PROPERTIES)),
        _ => ZH_CN.get_or_init(|| parse_catalog(ZH_CN_PROPERTIES)),
    }
}

fn parse_catalog(text: &str) -> HashMap<String, String> {
    let key_file = KeyFile::parse(text);
    let mut entries = HashMap::new();
    for (group, values) in key_file.groups() {
        if group != "strings" {
            continue;
        }
        for (key, value) in values {
            entries.insert(key.clone(), value.clone());
        }
    }
    entries
}

pub fn supported_language(language: &str) -> &'static str {
    match language {
        "en" => "en",
        "zh-TW" => "zh-TW",
        _ => "zh-CN",
    }
}

pub fn label(language: &str, key: &str) -> String {
    catalog(language)
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

pub fn format_percent_s(template: &str, value: &str) -> String {
    template.replace("%s", value)
}

pub fn format_percent_u(template: &str, value: usize) -> String {
    template.replace("%u", &value.to_string())
}

pub fn format_arg1(template: &str, value: &str) -> String {
    template.replace("%1", value)
}
