use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::keyfile::{escape_value, format_list, KeyFile};
use crate::mods::{self, Mod};

const PLAYLIST_FILE: &str = "playlists.properties";
const MOD_LIST_FILE: &str = "modlist.txt";
const STATE_GROUP: &str = "state";
const DEFAULT_PLAYLIST: &str = "Default";

#[derive(Clone, Debug)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub mods: Vec<String>,
}

impl Playlist {
    pub fn new(name: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            mods: Vec::new(),
        }
    }
}

pub fn playlists_find_index(playlists: &[Playlist], id: Option<&str>) -> Option<usize> {
    if playlists.is_empty() {
        return None;
    }
    if let Some(id) = id {
        if let Some(index) = playlists.iter().position(|playlist| playlist.id == id) {
            return Some(index);
        }
    }
    Some(0)
}

fn manager_dir(instance_path: &str) -> PathBuf {
    Path::new(instance_path).join(".finality/manager")
}

pub fn playlist_mod_list_path(instance_path: &str) -> PathBuf {
    manager_dir(instance_path).join(MOD_LIST_FILE)
}

fn storage_path(instance_path: &str) -> PathBuf {
    manager_dir(instance_path).join(PLAYLIST_FILE)
}

fn default_playlist(instance_path: &str, appid: &str, language: &str) -> Playlist {
    let mut playlist = Playlist::new(DEFAULT_PLAYLIST);
    let mods = mods::instance_mods(instance_path, appid, language);
    for mod_info in mods {
        if mod_info.enabled {
            playlist
                .mods
                .push(mods::mod_id_from_path(instance_path, &mod_info.path));
        }
    }
    playlist
}

pub fn playlists_load(
    instance_path: &str,
    appid: &str,
    language: &str,
) -> (Vec<Playlist>, String) {
    let mut playlists: Vec<Playlist> = Vec::new();
    let mut stored_active: Option<String> = None;
    let mut changed = false;
    let text = fs::read_to_string(storage_path(instance_path)).unwrap_or_default();
    if !text.is_empty() {
        let key_file = KeyFile::parse(&text);
        stored_active = key_file.get(STATE_GROUP, "active");
        for (group, _) in key_file.groups() {
            if group == STATE_GROUP {
                continue;
            }
            let name = key_file.get(group, "name");
            let ids = key_file.get_list_opt(group, "mods");
            if name.is_none() && ids.is_none() {
                continue;
            }
            let mut playlist = Playlist::new(name.as_deref().unwrap_or(""));
            if let Some(id) = key_file.get(group, "id") {
                if !id.is_empty() {
                    playlist.id = id;
                } else {
                    changed = true;
                }
            } else {
                changed = true;
            }
            if let Some(ids) = ids {
                playlist.mods = ids;
            }
            playlists.push(playlist);
        }
    }

    if playlists.is_empty() {
        playlists.push(default_playlist(instance_path, appid, language));
        changed = true;
    }
    let active_index = playlists_find_index(&playlists, stored_active.as_deref()).unwrap_or(0);
    let active_id = playlists[active_index].id.clone();
    if stored_active.as_deref() != Some(active_id.as_str()) {
        changed = true;
    }
    if changed {
        playlists_save(instance_path, &playlists, &active_id);
    }
    (playlists, active_id)
}

pub fn playlists_save(instance_path: &str, playlists: &[Playlist], active_id: &str) {
    let dir = manager_dir(instance_path);
    let _ = fs::create_dir_all(&dir);
    let mut out = String::new();
    out.push_str("[state]\nactive=");
    out.push_str(&escape_value(active_id, false));
    out.push('\n');
    for (index, playlist) in playlists.iter().enumerate() {
        out.push_str(&format!("\n[playlist-{index}]\n"));
        out.push_str("id=");
        out.push_str(&escape_value(&playlist.id, false));
        out.push('\n');
        out.push_str("name=");
        out.push_str(&escape_value(&playlist.name, false));
        out.push('\n');
        out.push_str("mods=");
        out.push_str(&format_list(&playlist.mods));
        out.push('\n');
    }
    let _ = fs::write(storage_path(instance_path), out);
}

fn g_strescape(path: &str) -> String {
    let mut out = String::new();
    for c in path.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\u{b}' => out.push_str("\\v"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                out.push_str(&format!("\\{:03o}", c as u32))
            }
            c => out.push(c),
        }
    }
    out
}

fn build_mod_list(
    instance_path: &str,
    playlist: &Playlist,
    mods: &[Mod],
    mut enabled_paths: Option<&mut HashSet<String>>,
    extra_mod_dir: Option<&str>,
) -> String {
    let wanted: HashSet<&str> = playlist.mods.iter().map(String::as_str).collect();
    let mut list = String::from("[\n");
    let mut first = true;
    for mod_info in mods {
        let id = mods::mod_id_from_path(instance_path, &mod_info.path);
        if wanted.contains(id.as_str()) {
            if let Some(enabled) = enabled_paths.as_deref_mut() {
                enabled.insert(mod_info.path.clone());
            }
            if !first {
                list.push_str(",\n");
            }
            list.push('"');
            list.push_str(&g_strescape(&mod_info.path));
            list.push('"');
            first = false;
        }
    }
    if let Some(extra) = extra_mod_dir.filter(|path| !path.is_empty()) {
        if !first {
            list.push_str(",\n");
        }
        list.push('"');
        list.push_str(&g_strescape(extra));
        list.push('"');
    }
    list.push_str("\n]\n");
    list
}

fn write_mod_list_file(instance_path: &str, list: &str) -> Result<String, String> {
    let dir = manager_dir(instance_path);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let file = dir.join(MOD_LIST_FILE);
    fs::write(&file, list.as_bytes()).map_err(|error| error.to_string())?;
    Ok(file.to_string_lossy().into_owned())
}

pub fn playlist_apply(
    instance_path: &str,
    appid: &str,
    language: &str,
    playlist: &Playlist,
    builtin_api: Option<&str>,
) -> Result<String, String> {
    let mods = mods::instance_mods(instance_path, appid, language);
    let mut enabled = HashSet::new();
    let list = build_mod_list(instance_path, playlist, &mods, Some(&mut enabled), builtin_api);
    mods::mods_apply_enabled_set(instance_path, appid, &mods, &enabled);
    write_mod_list_file(instance_path, &list)
}

pub fn playlist_write_mod_list(
    instance_path: &str,
    appid: &str,
    language: &str,
    playlist: &Playlist,
    builtin_api: Option<&str>,
) -> Result<String, String> {
    let mods = mods::instance_mods(instance_path, appid, language);
    let list = build_mod_list(instance_path, playlist, &mods, None, builtin_api);
    write_mod_list_file(instance_path, &list)
}

pub fn playlist_write_mod_list_to(
    instance_path: &str,
    appid: &str,
    language: &str,
    playlist: &Playlist,
    path: &Path,
    builtin_api: Option<&str>,
) -> Result<(), String> {
    let mods = mods::instance_mods(instance_path, appid, language);
    let list = build_mod_list(instance_path, playlist, &mods, None, builtin_api);
    fs::write(path, list.as_bytes()).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_instance() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "finality-manager-test-{}-{stamp}",
            std::process::id()
        ));
        let game = root.join("steamapps/common/Game");
        fs::create_dir_all(game.join("mods/ModA")).unwrap();
        fs::create_dir_all(game.join("mods/ModB")).unwrap();
        fs::write(
            game.join("mods/ModA/mod.txt"),
            "Name: Alpha\nDescription: \"First mod\"\n",
        )
        .unwrap();
        fs::write(game.join("game.jar"), b"jar").unwrap();
        fs::create_dir_all(game.join("settings")).unwrap();
        fs::write(game.join("settings/ModsOff.txt"), "mods/ModB/").unwrap();
        game
    }

    #[test]
    fn default_playlist_and_apply_tracks_mods_off() {
        let game = temp_instance();
        let game_path = game.to_string_lossy().into_owned();
        let (mut playlists, active_id) = playlists_load(&game_path, "2772750", "en");
        assert_eq!(playlists.len(), 1);
        assert_eq!(playlists[0].id, active_id);
        assert_eq!(playlists[0].name, "Default");
        assert_eq!(playlists[0].mods, vec!["local:ModA".to_string()]);

        let mods = mods::instance_mods(&game_path, "2772750", "en");
        assert_eq!(mods.len(), 2);
        let alpha = mods.iter().find(|entry| entry.name == "Alpha").unwrap();
        assert_eq!(alpha.description, "First mod");
        assert!(alpha.enabled);

        playlists[0].mods = vec!["local:ModB".to_string(), "local:ModA".to_string()];
        playlists_save(&game_path, &playlists, &active_id);
        let (loaded, loaded_active) = playlists_load(&game_path, "2772750", "en");
        assert_eq!(loaded_active, active_id);
        assert_eq!(loaded[0].mods.len(), 2);

        let mod_list = playlist_apply(&game_path, "2772750", "en", &loaded[0], None).unwrap();
        let list_text = fs::read_to_string(&mod_list).unwrap();
        assert!(list_text.contains("ModA"));
        assert!(list_text.contains("ModB"));
        let off = fs::read_to_string(game.join("settings/ModsOff.txt")).unwrap();
        assert!(off.is_empty(), "all mods enabled, got {off:?}");
        let _ = fs::remove_dir_all(game.parent().unwrap().parent().unwrap().parent().unwrap());
    }
}
