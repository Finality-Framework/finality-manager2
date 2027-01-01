//! Rust QML controller for Finality Manager.
//!
//! The Qt Quick frontend talks to the `Manager` QML singleton. Complex list
//! payloads cross the boundary as JSON strings.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QUrl};
use serde_json::{json, Value};

use crate::config;
use crate::i18n::{self, label};
use crate::mods::{self, Mod};
use crate::platform;
use crate::playlists::{self, Playlist};
use crate::settings;
use crate::updater;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;

        include!("qt_helpers.h");
        #[rust_name = "finality_setting_get"]
        fn finalitySettingGet(key: &QString, fallback: &QString) -> QString;
        #[rust_name = "finality_setting_has"]
        fn finalitySettingHas(key: &QString) -> bool;
        #[rust_name = "finality_setting_set"]
        fn finalitySettingSet(key: &QString, value: &QString);
        #[rust_name = "finality_setting_remove"]
        fn finalitySettingRemove(key: &QString);
        #[rust_name = "finality_setting_sync"]
        fn finalitySettingSync();
        #[rust_name = "finality_open_path"]
        fn finalityOpenPath(path: &QString) -> bool;
        #[rust_name = "finality_open_url"]
        fn finalityOpenUrl(url: &QString) -> bool;
        #[rust_name = "finality_http_get"]
        fn finalityHttpGet(url: &QString, timeout_ms: i32) -> QString;
        #[rust_name = "finality_image_readable"]
        fn finalityImageReadable(path: &QString) -> bool;
        #[rust_name = "finality_set_locale"]
        fn finalitySetLocale(locale: &QString);
        #[rust_name = "finality_configure_application"]
        fn finalityConfigureApplication();
        #[rust_name = "finality_fixed_font_family"]
        fn finalityFixedFontFamily() -> QString;
        #[rust_name = "finality_local_file_url"]
        fn finalityLocalFileUrl(path: &QString) -> QString;
        #[rust_name = "finality_system_dark"]
        fn finalitySystemDark() -> bool;
        #[rust_name = "finality_apply_color_scheme"]
        fn finalityApplyColorScheme(theme: i32);
        #[rust_name = "finality_steam_registry_paths"]
        fn finalitySteamRegistryPaths() -> QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, language, READ, WRITE, NOTIFY)]
        #[qproperty(QString, version, READ, WRITE, NOTIFY)]
        #[qproperty(QString, loader_version, READ, WRITE, NOTIFY)]
        #[qproperty(QString, games_json, READ, WRITE, NOTIFY)]
        #[qproperty(i32, active_game, READ, WRITE, NOTIFY)]
        #[qproperty(QString, game_json, READ, WRITE, NOTIFY)]
        #[qproperty(QString, java_path, READ, WRITE, NOTIFY)]
        #[qproperty(bool, builtin_api_enabled, READ, WRITE, NOTIFY)]
        #[qproperty(bool, steam_disabled, READ, WRITE, NOTIFY)]
        #[qproperty(QString, java_arguments, READ, WRITE, NOTIFY)]
        #[qproperty(bool, debug_enabled, READ, WRITE, NOTIFY)]
        #[qproperty(QString, playlist_rows_json, READ, WRITE, NOTIFY)]
        #[qproperty(i32, active_playlist, READ, WRITE, NOTIFY)]
        #[qproperty(i32, enabled_mods, READ, WRITE, NOTIFY)]
        #[qproperty(QString, logs_json, READ, WRITE, NOTIFY)]
        #[qproperty(bool, running, READ, WRITE, NOTIFY)]
        #[qproperty(bool, dark, READ, WRITE, NOTIFY)]
        #[qproperty(i32, theme, READ, WRITE, NOTIFY)]
        #[qproperty(bool, animations, READ, WRITE, NOTIFY)]
        #[qproperty(bool, auto_open_log, READ, WRITE, NOTIFY)]
        #[qproperty(QString, background, READ, WRITE, NOTIFY)]
        #[qproperty(QString, background_url, READ, WRITE, NOTIFY)]
        #[qproperty(QString, sdk_path, READ, WRITE, NOTIFY)]
        #[qproperty(QString, fixed_font_family, READ, WRITE, NOTIFY)]
        #[qproperty(bool, fluent_style, READ, WRITE, NOTIFY)]
        type Manager = super::ManagerRust;

        #[qinvokable]
        fn text(&self, key: &QString, language: &QString) -> QString;

        #[qinvokable]
        fn select_language(self: Pin<&mut Manager>, language: &QString);

        #[qinvokable]
        fn select_theme(self: Pin<&mut Manager>, index: i32);

        #[qinvokable]
        fn toggle_animations(self: Pin<&mut Manager>, enabled: bool);

        #[qinvokable]
        fn toggle_auto_open_log(self: Pin<&mut Manager>, enabled: bool);

        #[qinvokable]
        fn choose_background(self: Pin<&mut Manager>, url: &QUrl);

        #[qinvokable]
        fn restore_background(self: Pin<&mut Manager>);

        #[qinvokable]
        fn reset_preferences(self: Pin<&mut Manager>);

        #[qinvokable]
        fn change_sdk_path(self: Pin<&mut Manager>, path: &QString);

        #[qinvokable]
        fn set_sdk_folder(self: Pin<&mut Manager>, url: &QUrl);

        #[qinvokable]
        fn select_game(self: Pin<&mut Manager>, row: i32);

        #[qinvokable]
        fn add_directory(self: Pin<&mut Manager>, url: &QUrl);

        #[qinvokable]
        fn add_manual_product(self: Pin<&mut Manager>, path: &QString, product: i32);

        #[qinvokable]
        fn scan_steam(self: Pin<&mut Manager>, announce: bool);

        #[qinvokable]
        fn remove_game(self: Pin<&mut Manager>);

        #[qinvokable]
        fn rename_game(self: Pin<&mut Manager>, name: &QString);

        #[qinvokable]
        fn set_debug(self: Pin<&mut Manager>, enabled: bool);

        #[qinvokable]
        fn change_java_path(self: Pin<&mut Manager>, path: &QString);

        #[qinvokable]
        fn set_java_file(self: Pin<&mut Manager>, url: &QUrl);

        #[qinvokable]
        fn set_builtin_api(self: Pin<&mut Manager>, enabled: bool);

        #[qinvokable]
        fn set_steam_api_disabled(self: Pin<&mut Manager>, disabled: bool);

        #[qinvokable]
        fn change_java_arguments(self: Pin<&mut Manager>, text: &QString);

        #[qinvokable]
        fn browse(self: Pin<&mut Manager>, child: &QString);

        #[qinvokable]
        fn select_playlist(self: Pin<&mut Manager>, row: i32);

        #[qinvokable]
        fn name_playlist(self: Pin<&mut Manager>, name: &QString, rename: bool);

        #[qinvokable]
        fn remove_playlist(self: Pin<&mut Manager>);

        #[qinvokable]
        fn mods_json(&self) -> QString;

        #[qinvokable]
        fn save_mods(self: Pin<&mut Manager>, installed_json: &QString, selected_json: &QString);

        #[qinvokable]
        fn refresh_history(self: Pin<&mut Manager>);

        #[qinvokable]
        fn open_log(self: Pin<&mut Manager>, path: &QString);

        #[qinvokable]
        fn open_path(self: Pin<&mut Manager>, path: &QString);

        #[qinvokable]
        fn open_url(self: Pin<&mut Manager>, url: &QString);

        #[qinvokable]
        fn add_mod(self: Pin<&mut Manager>, url: &QUrl);

        #[qinvokable]
        fn check_updates(self: Pin<&mut Manager>);

        #[qinvokable]
        fn export_mods(self: Pin<&mut Manager>, scripts: bool);

        #[qinvokable]
        fn launch(self: Pin<&mut Manager>, android: bool);

        #[qinvokable]
        fn stop_process(self: Pin<&mut Manager>);

        #[qinvokable]
        fn refresh_appearance(self: Pin<&mut Manager>);

        #[qsignal]
        fn notice(self: Pin<&mut Manager>, message: &QString);

        #[qsignal]
        fn product_requested(self: Pin<&mut Manager>, path: &QString);

        #[qsignal]
        fn log_opened(self: Pin<&mut Manager>, name: &QString);

        #[qsignal]
        fn log_output(self: Pin<&mut Manager>, text: &QString);

        #[qsignal]
        fn update_available(self: Pin<&mut Manager>, version: &QString, url: &QString);
    }

    impl cxx_qt::Threading for Manager {}
}

#[derive(Clone, Debug)]
struct Instance {
    name: String,
    path: String,
    appid: String,
    mp: bool,
}

#[derive(Clone, Debug)]
struct LogFile {
    name: String,
    path: String,
}

#[derive(Clone)]
struct ProcessControl {
    child: Arc<Mutex<Option<Child>>>,
    running: Arc<AtomicBool>,
    stopping: Arc<AtomicBool>,
}

impl Default for ProcessControl {
    fn default() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
            running: Arc::new(AtomicBool::new(false)),
            stopping: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl ProcessControl {
    fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    fn kill(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(child) = guard.as_mut() {
                let _ = child.kill();
            }
        }
    }
}

pub struct ManagerRust {
    language: QString,
    version: QString,
    loader_version: QString,
    games_json: QString,
    active_game: i32,
    game_json: QString,
    java_path: QString,
    builtin_api_enabled: bool,
    steam_disabled: bool,
    java_arguments: QString,
    debug_enabled: bool,
    playlist_rows_json: QString,
    active_playlist: i32,
    enabled_mods: i32,
    logs_json: QString,
    running: bool,
    dark: bool,
    theme: i32,
    animations: bool,
    auto_open_log: bool,
    background: QString,
    background_url: QString,
    sdk_path: QString,
    fixed_font_family: QString,
    fluent_style: bool,

    locale: String,
    debug: bool,
    instances: Vec<Instance>,
    game_index: i32,
    playlists: Vec<Playlist>,
    playlist_index: i32,
    mod_count: i32,
    log_files: Vec<LogFile>,
    process: ProcessControl,
    update_checked: bool,
}

impl Default for ManagerRust {
    fn default() -> Self {
        let version = env!("FINALITY_VERSION").to_string();
        let loader_version = env!("FINALITY_LOADER_VERSION").to_string();
        let fixed_font_family = settings::fixed_font_family();
        let theme = settings::theme_index();
        settings::apply_color_scheme(theme);
        let animations = settings::animations();
        let auto_open_log = settings::auto_open_log();
        let background = settings::background_path();
        let background_url = settings::background_url(&background);
        let sdk_path = settings::sdk_path();
        let config = config::config_load();
        let language =
            i18n::supported_language(config.language.as_deref().unwrap_or("")).to_string();
        settings::install_locale(&language);

        let mut state = ManagerRust {
            language: QString::from(language.as_str()),
            version: QString::from(version.as_str()),
            loader_version: QString::from(loader_version.as_str()),
            games_json: QString::default(),
            active_game: -1,
            game_json: QString::from("{}"),
            java_path: QString::default(),
            builtin_api_enabled: true,
            steam_disabled: false,
            java_arguments: QString::default(),
            debug_enabled: false,
            playlist_rows_json: QString::from("[]"),
            active_playlist: -1,
            enabled_mods: 0,
            logs_json: QString::from("[]"),
            running: false,
            dark: false,
            theme,
            animations,
            auto_open_log,
            background: QString::from(background.as_str()),
            background_url: QString::from(background_url.as_str()),
            sdk_path: QString::from(sdk_path.as_str()),
            fixed_font_family: QString::from(fixed_font_family.as_str()),
            fluent_style: crate::fluent_style(),
            locale: language,
            debug: config.debug,
            instances: Vec::new(),
            game_index: -1,
            playlists: Vec::new(),
            playlist_index: -1,
            mod_count: 0,
            log_files: Vec::new(),
            process: ProcessControl::default(),
            update_checked: false,
        };

        for path in config.paths {
            state.add_game(&path);
        }
        if state.instances.is_empty() && !config::config_exists() {
            let _ = state.scan_steam_internal(false);
        } else {
            let row = state.restored_instance();
            state.select_game_internal(row);
        }
        state.dark = state.compute_dark();
        state.refresh_json_fields();
        state
    }
}

impl ManagerRust {
    fn compute_dark(&self) -> bool {
        match self.theme {
            1 => false,
            2 => true,
            _ => settings::system_dark(),
        }
    }

    fn refresh_json_fields(&mut self) {
        self.games_json = QString::from(self.games_json_value().as_str());
        self.active_game = self.game_index;
        self.game_json = QString::from(self.game_json_value().as_str());
        self.java_path = QString::from(self.java_path_value().as_str());
        self.builtin_api_enabled = self.builtin_api_enabled_value();
        self.steam_disabled = self.steam_disabled_value();
        self.java_arguments = QString::from(self.java_arguments_value().as_str());
        self.debug_enabled = self.debug_enabled_value();
        self.playlist_rows_json = QString::from(self.playlist_rows_json_value().as_str());
        self.active_playlist = self.playlist_index;
        self.enabled_mods = self.mod_count;
        self.logs_json = QString::from(self.logs_json_value().as_str());
    }

    fn current_game(&self) -> Option<&Instance> {
        if self.game_index < 0 {
            return None;
        }
        self.instances.get(self.game_index as usize)
    }

    fn current_playlist(&self) -> Option<&Playlist> {
        if self.playlist_index < 0 {
            return None;
        }
        self.playlists.get(self.playlist_index as usize)
    }

    fn save_config(&self) {
        let paths: Vec<String> = self.instances.iter().map(|game| game.path.clone()).collect();
        config::config_save(&self.locale, self.debug, &paths);
    }

    fn save_playlists(&self) {
        if let (Some(game), Some(current)) = (self.current_game(), self.current_playlist()) {
            playlists::playlists_save(&game.path, &self.playlists, &current.id);
        }
    }

    fn default_instance_name(appid: &str, multiplayer: bool) -> &'static str {
        if multiplayer {
            "Age of History 3 MP"
        } else if appid == "2772750" {
            "Age of History 3"
        } else {
            "Age of History 2 DE"
        }
    }

    fn add_instance(&mut self, path: &str, id: &str, multiplayer: bool) {
        if self
            .instances
            .iter()
            .any(|saved| saved.mp == multiplayer && saved.path == path)
        {
            return;
        }
        let default_name = Self::default_instance_name(id, multiplayer);
        let name = settings::instance_name(path, multiplayer, default_name);
        self.instances.push(Instance {
            name,
            path: path.to_string(),
            appid: id.to_string(),
            mp: multiplayer,
        });
    }

    fn add_game(&mut self, directory: &str) {
        let Ok(canonical) = platform::canonicalize(Path::new(directory)) else {
            return;
        };
        let path = canonical.to_string_lossy().into_owned();
        if path.is_empty() {
            return;
        }
        let root = Path::new(&path);
        if !root.join("game.jar").is_file() {
            return;
        }
        let id = platform::steam_app_id(&path).or_else(|| {
            let manual = settings::manual_product(&path);
            if manual.is_empty() {
                None
            } else {
                Some(manual)
            }
        });
        let Some(id) = id else {
            return;
        };
        self.add_instance(&path, &id, false);
        if id == "2772750" && root.join("multi.jar").is_file() {
            self.add_instance(&path, &id, true);
        }
    }

    fn scan_directory(&mut self, directory: &str) {
        self.add_game(directory);
        let root = Path::new(directory);
        let common = root.join("steamapps/common");
        let games = if common.is_dir() { common } else { root.to_path_buf() };
        let Ok(read_dir) = fs::read_dir(&games) else {
            return;
        };
        let mut names: Vec<PathBuf> = read_dir.flatten().map(|entry| entry.path()).collect();
        names.sort();
        for path in names {
            if path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with('.'))
                .unwrap_or(false)
            {
                continue;
            }
            if path.is_dir() {
                self.add_game(&path.to_string_lossy());
            }
        }
    }

    fn restored_instance(&self) -> i32 {
        let path = platform::strip_verbatim_prefix(&settings::active_path());
        let multiplayer = settings::active_multiplayer();
        for (index, game) in self.instances.iter().enumerate() {
            if game.path == path && game.mp == multiplayer {
                return index as i32;
            }
        }
        0
    }

    fn finish_scan_internal(&mut self, before: usize, announce: bool) -> Option<String> {
        let added = self.instances.len().saturating_sub(before);
        if added > 0 {
            self.save_config();
        }
        let row = if self.game_index < 0 {
            0
        } else {
            self.game_index
        };
        self.select_game_internal(row);
        if announce {
            if added > 0 {
                Some(i18n::format_percent_u(
                    &label(&self.locale, "status.detected"),
                    added,
                ))
            } else {
                Some(label(&self.locale, "status.detect_none"))
            }
        } else {
            None
        }
    }

    fn add_directory_internal(&mut self, path: &str) -> Result<Option<String>, String> {
        let canonical = platform::canonicalize(Path::new(path)).map_err(|error| error.to_string())?;
        let path = canonical.to_string_lossy().into_owned();
        if path.is_empty() {
            return Ok(None);
        }
        let before = self.instances.len();
        self.scan_directory(&path);
        let root = Path::new(&path);
        if self.instances.len() == before
            && root.join("game.jar").is_file()
            && platform::steam_app_id(&path).is_none()
            && !settings::has_manual_product(&path)
        {
            return Ok(Some(format!("\u{0}product:{path}")));
        }
        Ok(self.finish_scan_internal(before, true))
    }

    fn add_manual_product_internal(&mut self, path: &str, product: i32) -> Option<String> {
        let before = self.instances.len();
        settings::set_manual_product(path, product);
        self.add_game(path);
        self.finish_scan_internal(before, true)
    }

    fn scan_steam_internal(&mut self, announce: bool) -> Option<String> {
        let before = self.instances.len();
        for library in platform::steam_libraries() {
            let common = Path::new(&library).join("steamapps/common");
            if common.is_dir() {
                self.scan_directory(&common.to_string_lossy());
            }
        }
        self.finish_scan_internal(before, announce)
    }

    fn remove_game_internal(&mut self) {
        let Some(game) = self.current_game().cloned() else {
            return;
        };
        let row = self.game_index;
        self.instances.retain(|entry| entry.path != game.path);
        settings::remove_manual_product(&game.path);
        self.save_config();
        let next = row.min(self.instances.len() as i32 - 1);
        self.select_game_internal(next);
    }

    fn select_game_internal(&mut self, row: i32) {
        let mut row = row;
        if row < 0 || row as usize >= self.instances.len() {
            row = -1;
        }
        self.game_index = row;
        let game = if row >= 0 {
            self.instances.get(row as usize).cloned()
        } else {
            None
        };
        if let Some(game) = &game {
            settings::set_active(&game.path, game.mp);
        } else {
            settings::set_active("", false);
        }
        if let Some(game) = &game {
            let (playlists, active_id) =
                playlists::playlists_load(&game.path, &game.appid, &self.locale);
            self.playlists = playlists;
            self.playlist_index = if self.playlists.is_empty() {
                -1
            } else {
                playlists::playlists_find_index(&self.playlists, Some(&active_id))
                    .map(|index| index as i32)
                    .unwrap_or(0)
            };
        } else {
            self.playlists.clear();
            self.playlist_index = -1;
        }
        self.update_playlists();
        self.refresh_history_internal();
    }

    fn update_playlists(&mut self) {
        let count = self.selected_mod_count();
        self.mod_count = count as i32;
    }

    fn selected_mod_count(&self) -> usize {
        let Some(game) = self.current_game() else {
            return 0;
        };
        let Some(playlist) = self.current_playlist() else {
            return 0;
        };
        let installed = mods::instance_mods(&game.path, &game.appid, &self.locale);
        let installed_ids: HashSet<String> = installed
            .iter()
            .map(|mod_info| mods::mod_id_from_path(&game.path, &mod_info.path))
            .collect();
        let enabled: HashSet<&str> = playlist.mods.iter().map(String::as_str).collect();
        enabled
            .into_iter()
            .filter(|id| installed_ids.contains(*id))
            .count()
    }

    fn mods_rows(&self) -> Vec<Value> {
        let Some(game) = self.current_game() else {
            return Vec::new();
        };
        let Some(playlist) = self.current_playlist() else {
            return Vec::new();
        };
        let installed: Vec<Mod> = mods::instance_mods(&game.path, &game.appid, &self.locale);
        let enabled: HashSet<&str> = playlist.mods.iter().map(String::as_str).collect();
        let mut name_counts: HashMap<&str, usize> = HashMap::new();
        for mod_info in &installed {
            *name_counts.entry(mod_info.name.as_str()).or_insert(0) += 1;
        }
        let mut rows = Vec::with_capacity(installed.len());
        for mod_info in &installed {
            let identifier = mods::mod_id_from_path(&game.path, &mod_info.path);
            let icon = mod_icon_url(&mod_info.path);
            rows.push(json!({
                "name": mod_info.name,
                "identifier": identifier,
                "duplicate": name_counts.get(mod_info.name.as_str()).copied().unwrap_or(0) > 1,
                "source": mod_info.source,
                "description": mod_info.description,
                "workshop": mod_info.kind == mods::MOD_KIND_WORKSHOP,
                "selected": enabled.contains(identifier.as_str()),
                "path": platform::native_path(&mod_info.path),
                "version": mod_info.version,
                "author": mod_info.author,
                "icon": icon,
            }));
        }
        rows
    }

    fn mods_json_value(&self) -> String {
        Value::Array(self.mods_rows()).to_string()
    }

    fn refresh_history_internal(&mut self) {
        self.log_files.clear();
        if let Some(game) = self.current_game() {
            let logs = Path::new(&game.path).join(".finality/logs");
            if let Ok(read_dir) = fs::read_dir(&logs) {
                let mut entries: Vec<(std::time::SystemTime, String, String)> = Vec::new();
                for entry in read_dir.flatten() {
                    let path = entry.path();
                    let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned())
                    else {
                        continue;
                    };
                    if !name.ends_with(".log") {
                        continue;
                    }
                    let Ok(metadata) = entry.metadata() else {
                        continue;
                    };
                    if !metadata.is_file() {
                        continue;
                    }
                    let modified = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
                    entries.push((
                        modified,
                        name,
                        path.to_string_lossy().into_owned(),
                    ));
                }
                entries.sort_by(|left, right| {
                    right
                        .0
                        .cmp(&left.0)
                        .then_with(|| right.1.cmp(&left.1))
                });
                for (_, name, path) in entries {
                    self.log_files.push(LogFile { name, path });
                }
            }
        }
    }

    fn games_json_value(&self) -> String {
        let rows: Vec<Value> = self
            .instances
            .iter()
            .map(|game| {
                json!({
                    "name": game.name,
                    "path": platform::native_path(&game.path),
                    "icon": if game.appid == "2772750" { "qrc:/aoh3.png" } else { "qrc:/aoh2de.png" },
                })
            })
            .collect();
        Value::Array(rows).to_string()
    }

    fn game_json_value(&self) -> String {
        let Some(game) = self.current_game() else {
            return "{}".to_string();
        };
        json!({
            "name": game.name,
            "path": platform::native_path(&game.path),
            "icon": if game.appid == "2772750" { "qrc:/aoh3.png" } else { "qrc:/aoh2de.png" },
        })
        .to_string()
    }

    fn playlist_rows_json_value(&self) -> String {
        let rows: Vec<Value> = self
            .playlists
            .iter()
            .map(|entry| json!({"name": entry.name, "count": entry.mods.len()}))
            .collect();
        Value::Array(rows).to_string()
    }

    fn logs_json_value(&self) -> String {
        let rows: Vec<Value> = self
            .log_files
            .iter()
            .map(|entry| json!({"name": entry.name, "path": entry.path}))
            .collect();
        Value::Array(rows).to_string()
    }

    fn debug_enabled_value(&self) -> bool {
        match self.current_game() {
            Some(game) => settings::instance_debug(&game.path, game.mp, self.debug),
            None => false,
        }
    }

    fn java_path_value(&self) -> String {
        match self.current_game() {
            Some(game) => settings::instance_java(&game.path, game.mp),
            None => String::new(),
        }
    }

    fn builtin_api_enabled_value(&self) -> bool {
        match self.current_game() {
            Some(game) => settings::instance_builtin_api(&game.path, game.mp),
            None => false,
        }
    }

    fn steam_disabled_value(&self) -> bool {
        match self.current_game() {
            Some(game) => settings::instance_steam_disabled(&game.path, game.mp),
            None => false,
        }
    }

    fn java_arguments_value(&self) -> String {
        match self.current_game() {
            Some(game) => settings::instance_java_args(&game.path, game.mp),
            None => String::new(),
        }
    }

    fn select_playlist_internal(&mut self, row: i32) {
        if row < 0 || row as usize >= self.playlists.len() {
            return;
        }
        self.playlist_index = row;
        self.save_playlists();
        self.update_playlists();
    }

    fn name_playlist_internal(&mut self, input: &str, rename: bool) {
        let name = input.trim();
        if self.current_playlist().is_none() || name.is_empty() {
            return;
        }
        if rename {
            if let Some(current) = self.playlists.get_mut(self.playlist_index as usize) {
                current.name = name.to_string();
            }
        } else {
            self.playlists.push(Playlist::new(name));
            self.playlist_index = self.playlists.len() as i32 - 1;
        }
        self.save_playlists();
        self.update_playlists();
    }

    fn remove_playlist_internal(&mut self) -> Option<String> {
        if self.playlists.len() < 2 {
            return Some(label(&self.locale, "playlists.keep_one"));
        }
        if self.playlist_index < 0 || self.playlist_index as usize >= self.playlists.len() {
            return Some(label(&self.locale, "playlists.keep_one"));
        }
        self.playlists.remove(self.playlist_index as usize);
        self.playlist_index = 0;
        self.save_playlists();
        self.update_playlists();
        None
    }

    fn save_mods_internal(&mut self, installed: &[String], selected: &[String]) {
        let Some(current_index) = self.current_playlist().map(|_| self.playlist_index as usize)
        else {
            return;
        };
        let known: HashSet<&str> = installed.iter().map(String::as_str).collect();
        let mut enabled: Vec<String> = selected.to_vec();
        if let Some(current) = self.playlists.get(current_index) {
            for id in &current.mods {
                if !known.contains(id.as_str()) {
                    enabled.push(id.clone());
                }
            }
        }
        if let Some(current) = self.playlists.get_mut(current_index) {
            current.mods = enabled;
        }
        self.save_playlists();
        self.update_playlists();
    }

    fn add_mod_internal(&mut self, source: &str) -> Option<String> {
        let Some(game) = self.current_game().cloned() else {
            return Some(label(&self.locale, "instance.none"));
        };
        let source_path = Path::new(source);
        if !source_path.is_dir() {
            return Some(label(&self.locale, "mods.add_failed"));
        }
        let Some(name) = source_path
            .file_name()
            .and_then(|value| value.to_str())
            .map(str::to_string)
        else {
            return Some(label(&self.locale, "mods.add_failed"));
        };
        if name == "mods" {
            return Some(label(&self.locale, "mods.add_failed"));
        }
        let mods_dir = Path::new(&game.path).join("mods");
        if fs::create_dir_all(&mods_dir).is_err() {
            return Some(label(&self.locale, "mods.add_failed"));
        }
        let target = mods_dir.join(&name);
        if target.exists() {
            return Some(i18n::format_percent_s(
                &label(&self.locale, "mods.add_exists"),
                &name,
            ));
        }
        if let (Ok(canonical_source), Ok(canonical_mods)) = (
            platform::canonicalize(source_path),
            platform::canonicalize(&mods_dir),
        ) {
            if canonical_source.starts_with(&canonical_mods) {
                return Some(i18n::format_percent_s(
                    &label(&self.locale, "mods.add_exists"),
                    &name,
                ));
            }
        }
        if copy_dir_recursive(source_path, &target).is_err() {
            let _ = fs::remove_dir_all(&target);
            return Some(label(&self.locale, "mods.add_failed"));
        }
        Some(i18n::format_percent_s(
            &label(&self.locale, "mods.added"),
            &name,
        ))
    }

    fn rename_game_internal(&mut self, input: &str) -> Option<String> {
        let name = input.trim();
        let Some(game) = self.current_game().cloned() else {
            return None;
        };
        if name.is_empty() {
            return Some(label(&self.locale, "instance.name_required"));
        }
        settings::set_instance_name(&game.path, game.mp, name);
        if let Some(entry) = self.instances.get_mut(self.game_index as usize) {
            entry.name = name.to_string();
        }
        None
    }

    fn set_debug_internal(&mut self, enabled: bool) {
        if let Some(game) = self.current_game().cloned() {
            settings::set_instance_debug(&game.path, game.mp, enabled);
        }
    }

    fn set_builtin_api_internal(&mut self, enabled: bool) {
        if let Some(game) = self.current_game().cloned() {
            settings::set_instance_builtin_api(&game.path, game.mp, enabled);
        }
    }

    fn set_steam_disabled_internal(&mut self, disabled: bool) {
        if let Some(game) = self.current_game().cloned() {
            settings::set_instance_steam_disabled(&game.path, game.mp, disabled);
        }
    }

    fn set_java_arguments_internal(&mut self, text: &str) {
        if let Some(game) = self.current_game().cloned() {
            settings::set_instance_java_args(&game.path, game.mp, text);
        }
    }

    fn browse_internal(&self, child: &str) -> Option<String> {
        let game = self.current_game()?;
        let root = Path::new(&game.path);
        let path = if child.is_empty() {
            root.to_path_buf()
        } else {
            root.join(child)
        };
        let path_string = path.to_string_lossy().into_owned();
        if !path.is_dir() || !settings::open_path(&path_string) {
            let template = label(&self.locale, "status.folder_open_failed");
            return Some(i18n::format_arg1(&template, &path_string));
        }
        None
    }

    fn export_mods_internal(&mut self, scripts: bool) -> Option<String> {
        let game = self.current_game()?.clone();
        let current = self.current_playlist()?.clone();
        let language = self.locale.clone();
        let root = Path::new(&game.path);
        let output = root.join(".finality");
        let builtin_api = if settings::instance_builtin_api(&game.path, game.mp) {
            match platform::install_builtin_api(&game.path, &game.appid) {
                Ok(path) => path,
                Err(error) => return Some(error),
            }
        } else {
            None
        };

        if scripts {
            let loader = match platform::install_loader(root.to_string_lossy().as_ref()) {
                Some(loader) => loader,
                None => return Some(label(&language, "status.generate_failed")),
            };
            let result: Result<String, String> = (|| {
                fs::create_dir_all(&output).map_err(|error| error.to_string())?;
                playlists::playlist_write_mod_list_to(
                    &game.path,
                    &game.appid,
                    &language,
                    &current,
                    &output.join("modlist.json"),
                    builtin_api.as_deref(),
                )?;
                platform::export_launchers(
                    &output,
                    &loader,
                    game.mp,
                    self.debug_enabled_value(),
                )?;
                Ok(output.to_string_lossy().into_owned())
            })();
            match result {
                Ok(path) => Some(i18n::format_percent_s(
                    &label(&language, "status.launch_scripts_generated"),
                    &path,
                )),
                Err(error) => Some(if error.is_empty() {
                    label(&language, "status.generate_failed")
                } else {
                    error
                }),
            }
        } else {
            match playlists::playlist_write_mod_list(
                &game.path,
                &game.appid,
                &language,
                &current,
                builtin_api.as_deref(),
            ) {
                Ok(path) => Some(i18n::format_percent_s(
                    &label(&language, "status.mod_list_generated"),
                    &path,
                )),
                Err(error) => Some(if error.is_empty() {
                    label(&language, "status.generate_failed")
                } else {
                    error
                }),
            }
        }
    }

    fn refresh_appearance_internal(&mut self) {
        self.theme = settings::theme_index();
        self.animations = settings::animations();
        let background = settings::background_path();
        self.background = QString::from(background.as_str());
        self.background_url = QString::from(settings::background_url(&background).as_str());
        self.dark = self.compute_dark();
        settings::apply_color_scheme(self.theme);
    }

}

fn mod_icon_url(path: &str) -> String {
    let root = Path::new(path);
    for name in ["logo.png", "icon.png", "logo.jpg", "icon.jpg"] {
        let candidate = root.join(name);
        if candidate.is_file() {
            return settings::local_file_url(&candidate.to_string_lossy());
        }
    }
    String::new()
}

fn copy_dir_recursive(source: &Path, target: &Path) -> std::io::Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let target_path = target.join(entry.file_name());
        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            copy_dir_recursive(&source_path, &target_path)?;
        } else if metadata.is_file() {
            fs::copy(&source_path, &target_path)?;
        }
    }
    Ok(())
}

fn parse_java_arguments(text: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut in_argument = false;
    for character in text.chars() {
        match quote {
            Some(active) => {
                if character == active {
                    quote = None;
                } else {
                    current.push(character);
                }
                in_argument = true;
            }
            None => {
                if character == '"' || character == '\'' {
                    quote = Some(character);
                    in_argument = true;
                } else if character.is_whitespace() {
                    if in_argument {
                        arguments.push(std::mem::take(&mut current));
                        in_argument = false;
                    }
                } else {
                    current.push(character);
                    in_argument = true;
                }
            }
        }
    }
    if in_argument {
        arguments.push(current);
    }
    arguments
}

fn decode_stream(pending: &mut Vec<u8>, chunk: &[u8], eof: bool) -> String {
    pending.extend_from_slice(chunk);
    let mut out = String::new();
    loop {
        match std::str::from_utf8(pending) {
            Ok(valid) => {
                out.push_str(valid);
                pending.clear();
                break;
            }
            Err(error) => {
                let valid = error.valid_up_to();
                if valid > 0 {
                    out.push_str(std::str::from_utf8(&pending[..valid]).unwrap_or_default());
                }
                match error.error_len() {
                    Some(length) => {
                        out.push('\u{FFFD}');
                        pending.drain(..valid + length);
                    }
                    None => {
                        if eof {
                            out.push('\u{FFFD}');
                            pending.clear();
                        } else {
                            pending.drain(..valid);
                        }
                        break;
                    }
                }
            }
        }
    }
    out
}

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '\u{1b}' && index + 1 < chars.len() && chars[index + 1] == '[' {
            let mut cursor = index + 2;
            while cursor < chars.len() && (chars[cursor].is_ascii_digit() || chars[cursor] == ';') {
                cursor += 1;
            }
            if cursor < chars.len() && chars[cursor] == 'm' {
                index = cursor + 1;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

fn spawn_log_reader<R: Read + Send + 'static>(
    mut reader: R,
    qt_thread: cxx_qt::CxxQtThread<ffi::Manager>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut pending: Vec<u8> = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    let decoded = decode_stream(&mut pending, &buffer[..count], false);
                    let cleaned = strip_ansi(&decoded);
                    if !cleaned.is_empty() {
                        let text = cleaned;
                        let _ = qt_thread.queue(move |mut app| {
                            app.as_mut().log_output(&QString::from(text.as_str()));
                        });
                    }
                }
                Err(_) => break,
            }
        }
        let decoded = decode_stream(&mut pending, &[], true);
        let cleaned = strip_ansi(&decoded);
        if !cleaned.is_empty() {
            let _ = qt_thread.queue(move |mut app| {
                app.as_mut().log_output(&QString::from(cleaned.as_str()));
            });
        }
    })
}

impl ffi::Manager {
    fn apply_loaded_properties(mut self: Pin<&mut Self>) {
        let (
            games_json,
            active_game,
            game_json,
            java_path,
            builtin_api_enabled,
            steam_disabled,
            java_arguments,
            debug_enabled,
            playlist_rows_json,
            active_playlist,
            enabled_mods,
            logs_json,
        ) = {
            let state = self.as_mut().rust_mut();
            (
                state.games_json_value(),
                state.game_index,
                state.game_json_value(),
                state.java_path_value(),
                state.builtin_api_enabled_value(),
                state.steam_disabled_value(),
                state.java_arguments_value(),
                state.debug_enabled_value(),
                state.playlist_rows_json_value(),
                state.playlist_index,
                state.mod_count,
                state.logs_json_value(),
            )
        };
        self.as_mut().set_games_json(QString::from(games_json.as_str()));
        self.as_mut().set_active_game(active_game);
        self.as_mut().set_game_json(QString::from(game_json.as_str()));
        self.as_mut().set_java_path(QString::from(java_path.as_str()));
        self.as_mut().set_builtin_api_enabled(builtin_api_enabled);
        self.as_mut().set_steam_disabled(steam_disabled);
        self.as_mut()
            .set_java_arguments(QString::from(java_arguments.as_str()));
        self.as_mut().set_debug_enabled(debug_enabled);
        self.as_mut()
            .set_playlist_rows_json(QString::from(playlist_rows_json.as_str()));
        self.as_mut().set_active_playlist(active_playlist);
        self.as_mut().set_enabled_mods(enabled_mods);
        self.as_mut().set_logs_json(QString::from(logs_json.as_str()));
    }

    fn apply_playlist_properties(mut self: Pin<&mut Self>) {
        let (rows, active, enabled) = {
            let state = self.as_mut().rust_mut();
            (
                state.playlist_rows_json_value(),
                state.playlist_index,
                state.mod_count,
            )
        };
        self.as_mut().set_playlist_rows_json(QString::from(rows.as_str()));
        self.as_mut().set_active_playlist(active);
        self.as_mut().set_enabled_mods(enabled);
    }

    fn text(&self, key: &QString, _language: &QString) -> QString {
        QString::from(label(&self.locale, &key.to_string()).as_str())
    }

    fn select_language(mut self: Pin<&mut Self>, language: &QString) {
        let next = i18n::supported_language(&language.to_string()).to_string();
        if self.locale == next {
            return;
        }
        self.as_mut().set_language(QString::from(next.as_str()));
        self.as_mut().rust_mut().locale = next.clone();
        settings::install_locale(&next);
        self.as_mut().rust_mut().save_config();
    }

    fn select_theme(mut self: Pin<&mut Self>, index: i32) {
        if settings::theme_name(index).is_none() {
            return;
        }
        settings::set_theme(index);
        settings::apply_color_scheme(index);
        let dark = {
            let mut state = self.as_mut().rust_mut();
            state.theme = index;
            state.dark = state.compute_dark();
            state.dark
        };
        self.as_mut().set_theme(index);
        self.as_mut().set_dark(dark);
    }

    fn toggle_animations(mut self: Pin<&mut Self>, enabled: bool) {
        settings::set_animations(enabled);
        self.as_mut().rust_mut().animations = enabled;
        self.as_mut().set_animations(enabled);
    }

    fn toggle_auto_open_log(mut self: Pin<&mut Self>, enabled: bool) {
        settings::set_auto_open_log(enabled);
        self.as_mut().rust_mut().auto_open_log = enabled;
        self.as_mut().set_auto_open_log(enabled);
    }

    fn choose_background(mut self: Pin<&mut Self>, url: &QUrl) {
        let path = url.to_local_file().map(|value| value.to_string()).unwrap_or_default();
        if !settings::image_readable(&path) {
            let message = label(&self.locale, "status.image_read_failed");
            self.as_mut().notice(&QString::from(message.as_str()));
            return;
        }
        settings::set_background_path(&path);
        let background_url = settings::background_url(&path);
        {
            let mut state = self.as_mut().rust_mut();
            state.background = QString::from(path.as_str());
            state.background_url = QString::from(background_url.as_str());
        }
        self.as_mut().set_background(QString::from(path.as_str()));
        self.as_mut().set_background_url(QString::from(background_url.as_str()));
    }

    fn restore_background(mut self: Pin<&mut Self>) {
        settings::remove_background();
        let background_url = settings::background_url("");
        {
            let mut state = self.as_mut().rust_mut();
            state.background = QString::default();
            state.background_url = QString::from(background_url.as_str());
        }
        self.as_mut().set_background(QString::default());
        self.as_mut().set_background_url(QString::from(background_url.as_str()));
    }

    fn reset_preferences(mut self: Pin<&mut Self>) {
        settings::remove("appearance/theme");
        settings::remove("appearance/animations");
        settings::remove("appearance/background");
        settings::remove("log/autoOpen");
        settings::remove("android/sdkPath");
        settings::sync();

        let default_language = i18n::supported_language("").to_string();
        if self.locale != default_language {
            self.as_mut()
                .set_language(QString::from(default_language.as_str()));
            self.as_mut().rust_mut().locale = default_language.clone();
            settings::install_locale(&default_language);
            self.as_mut().rust_mut().save_config();
        }

        let (theme, animations, auto_open_log, background_url, dark) = {
            let mut state = self.as_mut().rust_mut();
            state.theme = 0;
            state.animations = true;
            state.auto_open_log = false;
            state.sdk_path = QString::default();
            state.background = QString::default();
            state.background_url = QString::from(settings::background_url("").as_str());
            state.dark = state.compute_dark();
            (
                state.theme,
                state.animations,
                state.auto_open_log,
                state.background_url.to_string(),
                state.dark,
            )
        };
        settings::apply_color_scheme(0);
        self.as_mut().set_theme(theme);
        self.as_mut().set_animations(animations);
        self.as_mut().set_auto_open_log(auto_open_log);
        self.as_mut().set_dark(dark);
        self.as_mut().set_background(QString::default());
        self.as_mut()
            .set_background_url(QString::from(background_url.as_str()));
        self.as_mut().set_sdk_path(QString::default());
    }

    fn change_sdk_path(mut self: Pin<&mut Self>, path: &QString) {
        let trimmed = path.to_string().trim().to_string();
        if trimmed == self.sdk_path.to_string() {
            return;
        }
        settings::set_sdk_path_setting(&trimmed);
        self.as_mut().rust_mut().sdk_path = QString::from(trimmed.as_str());
        self.as_mut().set_sdk_path(QString::from(trimmed.as_str()));
    }

    fn set_sdk_folder(mut self: Pin<&mut Self>, url: &QUrl) {
        let path = url.to_local_file().map(|value| value.to_string()).unwrap_or_default();
        self.as_mut().set_sdk_path(QString::from(path.as_str()));
    }

    fn select_game(mut self: Pin<&mut Self>, row: i32) {
        self.as_mut().rust_mut().select_game_internal(row);
        self.as_mut().apply_loaded_properties();
    }

    fn add_directory(mut self: Pin<&mut Self>, url: &QUrl) {
        let path = url.to_local_file().map(|value| value.to_string()).unwrap_or_default();
        if path.is_empty() {
            return;
        }
        let outcome = self.as_mut().rust_mut().add_directory_internal(&path);
        match outcome {
            Ok(Some(message)) if message.starts_with("\0product:") => {
                let resolved = message.trim_start_matches("\0product:").to_string();
                self.as_mut().apply_loaded_properties();
                self.as_mut().product_requested(&QString::from(resolved.as_str()));
            }
            Ok(Some(message)) => {
                self.as_mut().apply_loaded_properties();
                self.as_mut().notice(&QString::from(message.as_str()));
            }
            Ok(None) | Err(_) => {
                self.as_mut().apply_loaded_properties();
            }
        }
    }

    fn add_manual_product(mut self: Pin<&mut Self>, path: &QString, product: i32) {
        let path_string = path.to_string();
        let notice = self
            .as_mut()
            .rust_mut()
            .add_manual_product_internal(&path_string, product);
        self.as_mut().apply_loaded_properties();
        if let Some(message) = notice {
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn scan_steam(mut self: Pin<&mut Self>, announce: bool) {
        let notice = self.as_mut().rust_mut().scan_steam_internal(announce);
        self.as_mut().apply_loaded_properties();
        if let Some(message) = notice {
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn remove_game(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().remove_game_internal();
        self.as_mut().apply_loaded_properties();
    }

    fn rename_game(mut self: Pin<&mut Self>, name: &QString) {
        let notice = self
            .as_mut()
            .rust_mut()
            .rename_game_internal(&name.to_string());
        self.as_mut().apply_loaded_properties();
        if let Some(message) = notice {
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn set_debug(mut self: Pin<&mut Self>, enabled: bool) {
        {
            let mut state = self.as_mut().rust_mut();
            state.set_debug_internal(enabled);
        }
        let debug_enabled = self.as_mut().rust().debug_enabled_value();
        self.as_mut().set_debug_enabled(debug_enabled);
    }

    fn change_java_path(mut self: Pin<&mut Self>, path: &QString) {
        let trimmed = path.to_string().trim().to_string();
        {
            let state = self.as_mut().rust_mut();
            if let Some(game) = state.current_game().cloned() {
                settings::set_instance_java(&game.path, game.mp, &trimmed);
            }
        }
        let java_path = self.as_mut().rust().java_path_value();
        self.as_mut().set_java_path(QString::from(java_path.as_str()));
    }

    fn set_java_file(mut self: Pin<&mut Self>, url: &QUrl) {
        let path = url.to_local_file().map(|value| value.to_string()).unwrap_or_default();
        self.as_mut().change_java_path(&QString::from(path.as_str()));
    }

    fn set_builtin_api(mut self: Pin<&mut Self>, enabled: bool) {
        {
            let mut state = self.as_mut().rust_mut();
            state.set_builtin_api_internal(enabled);
        }
        let value = self.as_mut().rust().builtin_api_enabled_value();
        self.as_mut().set_builtin_api_enabled(value);
    }

    fn set_steam_api_disabled(mut self: Pin<&mut Self>, disabled: bool) {
        {
            let mut state = self.as_mut().rust_mut();
            state.set_steam_disabled_internal(disabled);
        }
        let value = self.as_mut().rust().steam_disabled_value();
        self.as_mut().set_steam_disabled(value);
    }

    fn change_java_arguments(mut self: Pin<&mut Self>, text: &QString) {
        let value = text.to_string();
        {
            let mut state = self.as_mut().rust_mut();
            state.set_java_arguments_internal(&value);
        }
        let saved = self.as_mut().rust().java_arguments_value();
        self.as_mut()
            .set_java_arguments(QString::from(saved.as_str()));
    }

    fn browse(mut self: Pin<&mut Self>, child: &QString) {
        let notice = self
            .as_mut()
            .rust()
            .browse_internal(&child.to_string());
        if let Some(message) = notice {
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn select_playlist(mut self: Pin<&mut Self>, row: i32) {
        self.as_mut().rust_mut().select_playlist_internal(row);
        self.as_mut().apply_playlist_properties();
    }

    fn name_playlist(mut self: Pin<&mut Self>, name: &QString, rename: bool) {
        self.as_mut()
            .rust_mut()
            .name_playlist_internal(&name.to_string(), rename);
        self.as_mut().apply_playlist_properties();
    }

    fn remove_playlist(mut self: Pin<&mut Self>) {
        let notice = self.as_mut().rust_mut().remove_playlist_internal();
        self.as_mut().apply_playlist_properties();
        if let Some(message) = notice {
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn mods_json(&self) -> QString {
        QString::from(self.mods_json_value().as_str())
    }

    fn save_mods(mut self: Pin<&mut Self>, installed_json: &QString, selected_json: &QString) {
        let installed: Vec<String> =
            serde_json::from_str(&installed_json.to_string()).unwrap_or_default();
        let selected: Vec<String> =
            serde_json::from_str(&selected_json.to_string()).unwrap_or_default();
        self.as_mut()
            .rust_mut()
            .save_mods_internal(&installed, &selected);
        self.as_mut().apply_playlist_properties();
    }

    fn refresh_history(mut self: Pin<&mut Self>) {
        let logs = {
            let mut state = self.as_mut().rust_mut();
            state.refresh_history_internal();
            state.logs_json_value()
        };
        self.as_mut().set_logs_json(QString::from(logs.as_str()));
    }

    fn open_log(mut self: Pin<&mut Self>, path: &QString) {
        let path_string = path.to_string();
        if !settings::open_path(&path_string) {
            let template = label(&self.locale, "log.open_failed");
            let message = i18n::format_arg1(&template, &path_string);
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn open_path(mut self: Pin<&mut Self>, path: &QString) {
        let path_string = path.to_string();
        if path_string.is_empty() {
            return;
        }
        if !settings::open_path(&path_string) {
            let template = label(&self.locale, "status.folder_open_failed");
            let message = i18n::format_arg1(&template, &path_string);
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn open_url(self: Pin<&mut Self>, url: &QString) {
        settings::open_url(&url.to_string());
    }

    fn add_mod(mut self: Pin<&mut Self>, url: &QUrl) {
        let path = url
            .to_local_file()
            .map(|value| value.to_string())
            .unwrap_or_default();
        if path.is_empty() {
            return;
        }
        let notice = self.as_mut().rust_mut().add_mod_internal(&path);
        if let Some(message) = notice {
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn check_updates(mut self: Pin<&mut Self>) {
        {
            let mut state = self.as_mut().rust_mut();
            if state.update_checked {
                return;
            }
            state.update_checked = true;
        }
        let current = self.version.to_string();
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            let body = ffi::finality_http_get(&QString::from(updater::CONFIG_URL), 8000)
                .to_string();
            let Some(remote) = updater::manager_version(&body) else {
                return;
            };
            if !updater::is_newer(&remote, &current) {
                return;
            }
            let _ = qt_thread.queue(move |mut app| {
                app.as_mut().update_available(
                    &QString::from(remote.as_str()),
                    &QString::from(updater::WEBSITE_URL),
                );
            });
        });
    }

    fn export_mods(mut self: Pin<&mut Self>, scripts: bool) {
        let notice = self.as_mut().rust_mut().export_mods_internal(scripts);
        if let Some(message) = notice {
            self.as_mut().notice(&QString::from(message.as_str()));
        }
    }

    fn launch(mut self: Pin<&mut Self>, android: bool) {
        if self.running || self.process.is_running() {
            return;
        }
        let (game, playlist, locale, debug_enabled, sdk_path) = {
            let state = self.as_mut().rust_mut();
            let Some(game) = state.current_game().cloned() else {
                return;
            };
            let Some(playlist) = state.current_playlist().cloned() else {
                return;
            };
            (
                game,
                playlist,
                state.locale.clone(),
                state.debug_enabled_value(),
                state.sdk_path.to_string(),
            )
        };

        let mut environment: Vec<(String, String)> = Vec::new();
        if android && !sdk_path.is_empty() {
            let sdk = Path::new(&sdk_path);
            if !sdk.join("build-tools").is_dir() {
                let message = label(&locale, "status.android_build_tools_missing");
                self.as_mut().notice(&QString::from(message.as_str()));
                return;
            }
            let absolute = platform::absolute_native_path(&sdk_path);
            environment.push(("ANDROID_HOME".to_string(), absolute.clone()));
            environment.push(("ANDROID_SDK_ROOT".to_string(), absolute));
        }
        let Some(loader) = platform::install_loader(&game.path) else {
            let message = label(&locale, "status.loader_missing");
            self.as_mut().notice(&QString::from(message.as_str()));
            return;
        };
        let builtin_api = if settings::instance_builtin_api(&game.path, game.mp) {
            match platform::install_builtin_api(&game.path, &game.appid) {
                Ok(path) => path,
                Err(error) => {
                    self.as_mut().notice(&QString::from(error.as_str()));
                    return;
                }
            }
        } else {
            None
        };

        let prepared = if android {
            playlists::playlist_write_mod_list(
                &game.path,
                &game.appid,
                &locale,
                &playlist,
                builtin_api.as_deref(),
            )
        } else {
            playlists::playlist_apply(
                &game.path,
                &game.appid,
                &locale,
                &playlist,
                builtin_api.as_deref(),
            )
        };
        let mod_path = match prepared {
            Ok(path) => path,
            Err(error) => {
                let message = if error.is_empty() {
                    label(&locale, "status.generate_failed")
                } else {
                    error
                };
                self.as_mut().notice(&QString::from(message.as_str()));
                return;
            }
        };

        self.as_mut()
            .log_opened(&QString::from(game.name.as_str()));

        let mut arguments = vec![
            if debug_enabled {
                "-Dfinality.debug=true".to_string()
            } else {
                "-Dfinality.debug=false".to_string()
            },
            "-Dfile.encoding=UTF-8".to_string(),
            "-Dsun.stdout.encoding=UTF-8".to_string(),
            "-Dsun.stderr.encoding=UTF-8".to_string(),
        ];
        arguments.extend(parse_java_arguments(&settings::instance_java_args(
            &game.path, game.mp,
        )));
        if settings::instance_steam_disabled(&game.path, game.mp) {
            arguments.push("-Dfinality.disableSteamAPI=true".to_string());
        }
        arguments.extend([
            "-jar".to_string(),
            loader,
            "--core".to_string(),
            if game.mp {
                "multi.jar".to_string()
            } else {
                "game.jar".to_string()
            },
            "--mods".to_string(),
            mod_path,
        ]);
        let mut android_output = String::new();
        if android {
            arguments.push("--build-for-android".to_string());
            android_output = Path::new(&game.path)
                .join(if game.mp {
                    "multi-android"
                } else {
                    "game-android"
                })
                .to_string_lossy()
                .into_owned();
        }

        let custom_java = settings::instance_java(&game.path, game.mp);
        let program = platform::java_program(&game.path, game.mp, &custom_java);
        let spawned = Command::new(program)
            .args(&arguments)
            .current_dir(&game.path)
            .envs(environment.iter().map(|(key, value)| (key.as_str(), value.as_str())))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let child = match spawned {
            Ok(child) => child,
            Err(error) => {
                let message = error.to_string();
                self.as_mut()
                    .log_output(&QString::from(format!("{message}\n").as_str()));
                self.as_mut().notice(&QString::from(message.as_str()));
                return;
            }
        };

        let control = self.process.clone();
        control.stopping.store(false, Ordering::SeqCst);
        control.running.store(true, Ordering::SeqCst);
        {
            let mut guard = control.child.lock().unwrap();
            *guard = Some(child);
        }
        {
            // Re-borrow the child stdout/stderr through the stored child handle.
            let mut guard = control.child.lock().unwrap();
            let stored = guard.as_mut().expect("child process stored");
            let stdout = stored.stdout.take();
            let stderr = stored.stderr.take();
            drop(guard);
            let qt_thread = self.qt_thread();
            let mut readers: Vec<thread::JoinHandle<()>> = Vec::new();
            if let Some(stdout) = stdout {
                readers.push(spawn_log_reader(stdout, qt_thread.clone()));
            }
            if let Some(stderr) = stderr {
                readers.push(spawn_log_reader(stderr, qt_thread.clone()));
            }
            let waiter_thread = self.qt_thread();
            let waiter_control = control.clone();
            let waiter_android_output = android_output.clone();
            thread::spawn(move || {
                let status = loop {
                    let mut guard = waiter_control.child.lock().unwrap();
                    let result: Option<Result<ExitStatus, ()>> = match guard.as_mut() {
                        Some(child) => match child.try_wait() {
                            Ok(Some(status)) => Some(Ok(status)),
                            Ok(None) => None,
                            Err(_) => Some(Err(())),
                        },
                        None => Some(Err(())),
                    };
                    if let Some(result) = result {
                        *guard = None;
                        break result.ok();
                    }
                    drop(guard);
                    thread::sleep(Duration::from_millis(25));
                };
                for reader in readers {
                    let _ = reader.join();
                }
                waiter_control.running.store(false, Ordering::SeqCst);
                let stopping = waiter_control.stopping.load(Ordering::SeqCst);
                let _ = waiter_thread.queue(move |mut app| {
                    let _ = app.as_mut().set_running(false);
                    app.as_mut().refresh_history();
                    if stopping {
                        return;
                    }
                    let success = status.map(|value| value.success()).unwrap_or(false);
                    let code = status.and_then(|value| value.code());
                    let language = app.locale.clone();
                    let result = if !waiter_android_output.is_empty() && success {
                        i18n::format_arg1(
                            &label(&language, "status.android_complete"),
                            &waiter_android_output,
                        )
                    } else {
                        let detail = match code {
                            Some(code) => code.to_string(),
                            None => label(&language, "log.crash"),
                        };
                        format!("{} ({})", label(&language, "log.process_closed"), detail)
                    };
                    app.as_mut()
                        .log_output(&QString::from(format!("{result}\n").as_str()));
                    if !waiter_android_output.is_empty() || !success {
                        app.as_mut().notice(&QString::from(result.as_str()));
                    }
                });
            });
        }
        self.as_mut().rust_mut().running = true;
        self.as_mut().set_running(true);
    }

    fn stop_process(self: Pin<&mut Self>) {
        if self.running || self.process.is_running() {
            self.process.stopping.store(true, Ordering::SeqCst);
            self.process.kill();
        }
    }

    fn refresh_appearance(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().refresh_appearance_internal();
        let (theme, animations, background, background_url, dark) = {
            let state = self.as_mut().rust_mut();
            (
                state.theme,
                state.animations,
                state.background.to_string(),
                state.background_url.to_string(),
                state.dark,
            )
        };
        self.as_mut().set_theme(theme);
        self.as_mut().set_animations(animations);
        self.as_mut().set_dark(dark);
        self.as_mut().set_background(QString::from(background.as_str()));
        self.as_mut()
            .set_background_url(QString::from(background_url.as_str()));
    }
}

pub fn configure_application() {
    ffi::finality_configure_application();
}

#[cfg(test)]
mod tests {
    use super::parse_java_arguments;

    #[test]
    fn parses_java_arguments_with_whitespace_and_quotes() {
        assert_eq!(
            parse_java_arguments("-Dfoo=bar -Xmx2G\n-Dpath=\"C:\\Program Files\\Java\""),
            vec![
                "-Dfoo=bar".to_string(),
                "-Xmx2G".to_string(),
                "-Dpath=C:\\Program Files\\Java".to_string()
            ]
        );
    }
}
