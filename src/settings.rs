//! Application preference storage and small Qt platform helper wrappers.

use cxx_qt_lib::QString;

use crate::controller::ffi;

fn q(value: &str) -> QString {
    QString::from(value)
}

pub fn parse_bool(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "true" | "1")
}

pub fn get(key: &str, fallback: &str) -> String {
    ffi::finality_setting_get(&q(key), &q(fallback)).to_string()
}

pub fn has(key: &str) -> bool {
    ffi::finality_setting_has(&q(key))
}

pub fn set(key: &str, value: &str) {
    ffi::finality_setting_set(&q(key), &q(value));
}

pub fn remove(key: &str) {
    ffi::finality_setting_remove(&q(key));
}

pub fn sync() {
    ffi::finality_setting_sync();
}

pub fn theme_index() -> i32 {
    match get("appearance/theme", "").as_str() {
        "light" => 1,
        "dark" => 2,
        _ => 0,
    }
}

pub fn theme_name(index: i32) -> Option<&'static str> {
    match index {
        0 => Some("system"),
        1 => Some("light"),
        2 => Some("dark"),
        _ => None,
    }
}

pub fn set_theme(index: i32) {
    if let Some(name) = theme_name(index) {
        set("appearance/theme", name);
    }
}

pub fn animations() -> bool {
    parse_bool(&get("appearance/animations", "true"))
}

pub fn auto_open_log() -> bool {
    parse_bool(&get("log/autoOpen", "false"))
}

pub fn set_auto_open_log(enabled: bool) {
    set("log/autoOpen", if enabled { "true" } else { "false" });
}

pub fn set_animations(enabled: bool) {
    set("appearance/animations", if enabled { "true" } else { "false" });
}

pub fn background_path() -> String {
    get("appearance/background", "")
}

pub fn background_url(path: &str) -> String {
    if path.is_empty() {
        "qrc:/default-background.jpg".to_string()
    } else {
        ffi::finality_local_file_url(&q(path)).to_string()
    }
}

pub fn set_background_path(path: &str) {
    set("appearance/background", path);
}

pub fn remove_background() {
    remove("appearance/background");
}

pub fn sdk_path() -> String {
    get("android/sdkPath", "")
}

pub fn set_sdk_path_setting(path: &str) {
    set("android/sdkPath", path);
}

pub fn system_dark() -> bool {
    ffi::finality_system_dark()
}

pub fn apply_color_scheme(theme: i32) {
    ffi::finality_apply_color_scheme(theme);
}

pub fn install_locale(language: &str) {
    ffi::finality_set_locale(&q(language));
}

pub fn fixed_font_family() -> String {
    ffi::finality_fixed_font_family().to_string()
}

pub fn local_file_url(path: &str) -> String {
    ffi::finality_local_file_url(&q(path)).to_string()
}

pub fn open_path(path: &str) -> bool {
    ffi::finality_open_path(&q(path))
}

pub fn open_url(url: &str) -> bool {
    ffi::finality_open_url(&q(url))
}

pub fn image_readable(path: &str) -> bool {
    ffi::finality_image_readable(&q(path))
}

pub fn steam_registry_paths() -> Vec<String> {
    ffi::finality_steam_registry_paths()
        .to_string()
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

pub fn hex_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len() * 2);
    for byte in path.as_bytes() {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn instance_name_key(path: &str, multiplayer: bool) -> String {
    format!(
        "instances/names/{}-{}",
        hex_path(path),
        if multiplayer { "mp" } else { "sp" }
    )
}

pub fn instance_debug_key(path: &str, multiplayer: bool) -> String {
    format!(
        "instances/debug/{}-{}",
        hex_path(path),
        if multiplayer { "mp" } else { "sp" }
    )
}

pub fn instance_java_key(path: &str, multiplayer: bool) -> String {
    format!(
        "instances/java/{}-{}",
        hex_path(path),
        if multiplayer { "mp" } else { "sp" }
    )
}

pub fn instance_builtin_api_key(path: &str, multiplayer: bool) -> String {
    format!(
        "instances/builtinApi/{}-{}",
        hex_path(path),
        if multiplayer { "mp" } else { "sp" }
    )
}

pub fn instance_steam_disabled_key(path: &str, multiplayer: bool) -> String {
    format!(
        "instances/steamDisabled/{}-{}",
        hex_path(path),
        if multiplayer { "mp" } else { "sp" }
    )
}

pub fn instance_java_args_key(path: &str, multiplayer: bool) -> String {
    format!(
        "instances/javaArgs/{}-{}",
        hex_path(path),
        if multiplayer { "mp" } else { "sp" }
    )
}

pub fn manual_product_key(path: &str) -> String {
    format!("instances/products/{}", hex_path(path))
}

pub fn instance_name(path: &str, multiplayer: bool, fallback: &str) -> String {
    get(&instance_name_key(path, multiplayer), fallback)
}

pub fn set_instance_name(path: &str, multiplayer: bool, name: &str) {
    set(&instance_name_key(path, multiplayer), name);
}

pub fn instance_debug(path: &str, multiplayer: bool, fallback: bool) -> bool {
    let key = instance_debug_key(path, multiplayer);
    parse_bool(&get(&key, if fallback { "true" } else { "false" }))
}

pub fn set_instance_debug(path: &str, multiplayer: bool, enabled: bool) {
    set(
        &instance_debug_key(path, multiplayer),
        if enabled { "true" } else { "false" },
    );
}

pub fn instance_java(path: &str, multiplayer: bool) -> String {
    get(&instance_java_key(path, multiplayer), "")
}

pub fn set_instance_java(path: &str, multiplayer: bool, java_path: &str) {
    let key = instance_java_key(path, multiplayer);
    let trimmed = java_path.trim();
    if trimmed.is_empty() {
        remove(&key);
    } else {
        set(&key, trimmed);
    }
}

pub fn instance_builtin_api(path: &str, multiplayer: bool) -> bool {
    parse_bool(&get(&instance_builtin_api_key(path, multiplayer), "true"))
}

pub fn set_instance_builtin_api(path: &str, multiplayer: bool, enabled: bool) {
    set(
        &instance_builtin_api_key(path, multiplayer),
        if enabled { "true" } else { "false" },
    );
}

pub fn instance_steam_disabled(path: &str, multiplayer: bool) -> bool {
    parse_bool(&get(&instance_steam_disabled_key(path, multiplayer), "false"))
}

pub fn set_instance_steam_disabled(path: &str, multiplayer: bool, disabled: bool) {
    set(
        &instance_steam_disabled_key(path, multiplayer),
        if disabled { "true" } else { "false" },
    );
}

pub fn instance_java_args(path: &str, multiplayer: bool) -> String {
    get(&instance_java_args_key(path, multiplayer), "")
}

pub fn set_instance_java_args(path: &str, multiplayer: bool, arguments: &str) {
    let key = instance_java_args_key(path, multiplayer);
    if arguments.trim().is_empty() {
        remove(&key);
    } else {
        set(&key, arguments);
    }
}

pub fn manual_product(path: &str) -> String {
    get(&manual_product_key(path), "")
}

pub fn has_manual_product(path: &str) -> bool {
    has(&manual_product_key(path))
}

pub fn set_manual_product(path: &str, product: i32) {
    set(
        &manual_product_key(path),
        if product == 0 { "2772750" } else { "3381680" },
    );
}

pub fn remove_manual_product(path: &str) {
    remove(&manual_product_key(path));
}

pub fn active_path() -> String {
    get("instances/activePath", "")
}

pub fn active_multiplayer() -> bool {
    parse_bool(&get("instances/activeMultiplayer", "false"))
}

pub fn set_active(path: &str, multiplayer: bool) {
    set("instances/activePath", path);
    set(
        "instances/activeMultiplayer",
        if multiplayer { "true" } else { "false" },
    );
}
