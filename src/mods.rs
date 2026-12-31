use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n;

pub const MOD_KIND_LOCAL: &str = "local";
pub const MOD_KIND_WORKSHOP: &str = "workshop";

#[derive(Clone, Debug)]
pub struct Mod {
    pub name: String,
    pub path: String,
    pub description: String,
    pub source: String,
    pub kind: String,
    pub version: String,
    pub author: String,
    pub enabled: bool,
}

pub fn basename(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn instance_mods_dir(instance_path: &str) -> Option<PathBuf> {
    if instance_path.is_empty() {
        None
    } else {
        Some(Path::new(instance_path).join("mods"))
    }
}

pub fn instance_workshop_dir(instance_path: &str, appid: &str) -> Option<PathBuf> {
    if instance_path.is_empty() || appid.is_empty() {
        return None;
    }
    let path = Path::new(instance_path);
    let common = path.parent()?;
    let steamapps = common.parent()?;
    Some(steamapps.join("workshop").join("content").join(appid))
}

fn normalized(path: &str) -> String {
    let mut out = path.replace('\\', "/");
    while out.len() > 1 && out.ends_with('/') {
        out.pop();
    }
    out
}

fn mod_kind_for_path(instance_path: &str, path: &str) -> &'static str {
    if let Some(dir) = instance_mods_dir(instance_path) {
        let normalized_dir = normalized(&dir.to_string_lossy());
        let normalized_path = normalized(path);
        let prefix = format!("{normalized_dir}/");
        if normalized_path.starts_with(&prefix) {
            return MOD_KIND_LOCAL;
        }
    }
    MOD_KIND_WORKSHOP
}

fn mods_off_path(instance_path: &str) -> PathBuf {
    Path::new(instance_path).join("settings/ModsOff.txt")
}

fn mods_off_entries(instance_path: &str) -> Vec<String> {
    let contents = fs::read_to_string(mods_off_path(instance_path)).unwrap_or_default();
    contents
        .split(';')
        .map(|entry| entry.trim().to_string())
        .filter(|entry| !entry.is_empty())
        .collect()
}

fn mod_field(text: &str, field: &str) -> Option<String> {
    let needle = format!("{field}:");
    let position = text.find(&needle)?;
    let mut rest = &text[position + needle.len()..];
    rest = rest.trim_start_matches([' ', '\t']);
    if let Some(stripped) = rest.strip_prefix('"') {
        if let Some(end) = stripped.find('"') {
            return Some(stripped[..end].to_string());
        }
        return Some(stripped.to_string());
    }
    let end = rest
        .find(|c| matches!(c, ',' | '\n' | '\r' | '}'))
        .unwrap_or(rest.len());
    Some(rest[..end].to_string())
}

pub fn mod_valid_path(path: &Path) -> bool {
    path.is_dir()
}

fn entry_matches(entry: &str, instance_path: &str, appid: &str, kind: &str, mod_path: &str) -> bool {
    let e = normalized(entry);
    let path = normalized(mod_path);
    let base = basename(&path);
    let mut matched = e == path;
    if !matched && kind == MOD_KIND_LOCAL {
        let rel = format!("mods/{base}");
        let suffix = format!("/mods/{base}");
        matched = e == rel || e.ends_with(&suffix);
    } else if !matched {
        let rel = format!("workshop/content/{appid}/{base}");
        let suffix = format!("/workshop/content/{appid}/{base}");
        matched = e == rel || e.ends_with(&suffix);
    }
    let _ = instance_path;
    matched
}

pub fn mod_disabled(instance_path: &str, appid: &str, mod_path: &str) -> bool {
    let entries = mods_off_entries(instance_path);
    let kind = mod_kind_for_path(instance_path, mod_path);
    entries
        .iter()
        .any(|entry| entry_matches(entry, instance_path, appid, kind, mod_path))
}

fn mod_field_any(text: &str, fields: &[&str]) -> String {
    for field in fields {
        if let Some(value) = mod_field(text, field) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    String::new()
}

fn mod_new(instance_path: &str, appid: &str, path: &str, source: &str) -> Mod {
    let kind = mod_kind_for_path(instance_path, path).to_string();
    let mut name = basename(path);
    let mut description = String::new();
    let mut version = String::new();
    let mut author = String::new();
    let enabled = !mod_disabled(instance_path, appid, path);
    let path_buf = Path::new(path);
    if path_buf.is_dir() {
        if let Ok(meta) = fs::read_to_string(path_buf.join("mod.txt")) {
            if let Some(found) = mod_field(&meta, "Name") {
                if !found.is_empty() {
                    name = found;
                }
            }
            description = mod_field(&meta, "Description").unwrap_or_default();
            version = mod_field_any(&meta, &["Version", "version"]);
            author = mod_field_any(&meta, &["Author", "author"]);
        }
    }
    Mod {
        name,
        path: path.to_string(),
        description,
        source: source.to_string(),
        kind,
        version,
        author,
        enabled,
    }
}

fn collect_mods(mods: &mut Vec<Mod>, instance_path: &str, appid: &str, dir: Option<&Path>, source: &str) {
    let Some(dir) = dir else {
        return;
    };
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read_dir.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        if mod_valid_path(&path) {
            mods.push(mod_new(
                instance_path,
                appid,
                &path.to_string_lossy(),
                source,
            ));
        }
    }
}

pub fn instance_mods(instance_path: &str, appid: &str, language: &str) -> Vec<Mod> {
    let mut mods = Vec::new();
    let local_source = i18n::label(language, "mods.local");
    let local_dir = instance_mods_dir(instance_path);
    collect_mods(
        &mut mods,
        instance_path,
        appid,
        local_dir.as_deref(),
        &local_source,
    );
    let workshop_source = i18n::label(language, "mods.steam");
    let workshop_dir = instance_workshop_dir(instance_path, appid);
    collect_mods(
        &mut mods,
        instance_path,
        appid,
        workshop_dir.as_deref(),
        &workshop_source,
    );
    mods
}

fn canonical_entry(mod_info: &Mod) -> String {
    if mod_info.kind == MOD_KIND_LOCAL {
        format!("mods/{}/", basename(&mod_info.path))
    } else {
        mod_info.path.clone()
    }
}

pub fn mods_apply_enabled_set(
    instance_path: &str,
    appid: &str,
    mods: &[Mod],
    enabled_paths: &HashSet<String>,
) {
    let entries = mods_off_entries(instance_path);
    let mut out: Vec<String> = Vec::new();
    let mut handled: HashSet<usize> = HashSet::new();
    for entry in &entries {
        let mut matched: Option<usize> = None;
        for (index, mod_info) in mods.iter().enumerate() {
            if entry_matches(
                entry,
                instance_path,
                appid,
                &mod_info.kind,
                &mod_info.path,
            ) {
                matched = Some(index);
                break;
            }
        }
        let Some(index) = matched else {
            out.push(entry.clone());
            continue;
        };
        let mod_info = &mods[index];
        if enabled_paths.contains(&mod_info.path) {
            continue;
        }
        if handled.contains(&index) {
            continue;
        }
        handled.insert(index);
        out.push(entry.clone());
    }
    for (index, mod_info) in mods.iter().enumerate() {
        if enabled_paths.contains(&mod_info.path) || handled.contains(&index) {
            continue;
        }
        out.push(canonical_entry(mod_info));
    }
    let text = out.join(";");
    let settings_dir = Path::new(instance_path).join("settings");
    let _ = fs::create_dir_all(&settings_dir);
    let _ = fs::write(settings_dir.join("ModsOff.txt"), text);
}

pub fn mod_id_from_path(instance_path: &str, path: &str) -> String {
    let kind = mod_kind_for_path(instance_path, path);
    format!("{kind}:{}", basename(path))
}

pub fn mod_path_from_id(instance_path: &str, appid: &str, id: &str) -> Option<String> {
    let (kind, name) = id.split_once(':')?;
    let dir = if kind == MOD_KIND_LOCAL {
        instance_mods_dir(instance_path)?
    } else if kind == MOD_KIND_WORKSHOP {
        instance_workshop_dir(instance_path, appid)?
    } else {
        return None;
    };
    Some(dir.join(name).to_string_lossy().into_owned())
}

// Silence unused warning for helper kept for completeness with the C API.
#[allow(dead_code)]
pub fn mod_set_enabled(instance_path: &str, appid: &str, mod_path: &str, enabled: bool) {
    let kind = mod_kind_for_path(instance_path, mod_path).to_string();
    let mod_info = Mod {
        name: basename(mod_path),
        path: mod_path.to_string(),
        description: String::new(),
        source: String::new(),
        kind,
        version: String::new(),
        author: String::new(),
        enabled,
    };
    let mods = vec![mod_info];
    let mut enabled_paths = HashSet::new();
    if enabled {
        enabled_paths.insert(mod_path.to_string());
    }
    mods_apply_enabled_set(instance_path, appid, &mods, &enabled_paths);
}
