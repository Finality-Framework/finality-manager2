use std::fs;
use std::path::{Path, PathBuf};

use crate::settings;
use crate::LOADER_JAR;

pub fn read_text(path: &Path) -> String {
    fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

pub fn home_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(value) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
            return PathBuf::from(value);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(value) = std::env::var_os("HOME") {
            return PathBuf::from(value);
        }
    }
    PathBuf::new()
}

pub fn native_path(path: &str) -> String {
    #[cfg(target_os = "windows")]
    {
        strip_verbatim_prefix(&path.replace('/', "\\"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        path.to_string()
    }
}

/// Removes the Windows verbatim prefix (`\\?\`) returned by `canonicalize`.
/// Java's `Path` parser rejects `?` in paths, so the prefix must not be
/// persisted or passed to the loader.
pub fn strip_verbatim_prefix(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(r"\\?\") {
        if rest.len() >= 4 && rest.as_bytes()[..4].eq_ignore_ascii_case(b"UNC\\") {
            return format!(r"\\{}", &rest[4..]);
        }
        let bytes = rest.as_bytes();
        if bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'\\' || bytes[2] == b'/')
        {
            return rest.to_string();
        }
    }
    path.to_string()
}

/// Resolves a path to a canonical absolute path without a Windows verbatim
/// prefix, so the result is safe to pass to Java and store in config files.
pub fn canonicalize(path: &Path) -> std::io::Result<PathBuf> {
    let canonical = fs::canonicalize(path)?;
    #[cfg(target_os = "windows")]
    {
        let text = canonical.to_string_lossy();
        return Ok(PathBuf::from(strip_verbatim_prefix(&text)));
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(canonical)
    }
}

fn is_absolute_path(path: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        let bytes = path.as_bytes();
        if path.starts_with('/') || path.starts_with('\\') {
            return true;
        }
        bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'/' || bytes[2] == b'\\')
    }
    #[cfg(not(target_os = "windows"))]
    {
        path.starts_with('/')
    }
}

fn next_quoted(text: &str, mut index: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    while index < bytes.len() && bytes[index] != b'"' {
        index += 1;
    }
    if index >= bytes.len() {
        return None;
    }
    index += 1;
    let mut value = String::new();
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\\' && index + 1 < bytes.len() {
            value.push('\\');
            // Copy the next UTF-8 character together with the backslash.
            let rest = &text[index + 1..];
            if let Some(ch) = rest.chars().next() {
                value.push(ch);
                index += 1 + ch.len_utf8();
            } else {
                index += 1;
            }
            continue;
        }
        if byte == b'"' {
            return Some((value, index + 1));
        }
        let rest = &text[index..];
        if let Some(ch) = rest.chars().next() {
            value.push(ch);
            index += ch.len_utf8();
        } else {
            break;
        }
    }
    Some((value, index))
}

fn vdf_paths(text: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut index = 0usize;
    let bytes = text.as_bytes();
    loop {
        let Some((key, next)) = next_quoted(text, index) else {
            break;
        };
        index = next;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() || bytes[index] != b'"' {
            continue;
        }
        let Some((value, next_value)) = next_quoted(text, index) else {
            break;
        };
        index = next_value;
        let numeric = !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_digit());
        if key == "path" || numeric {
            values.push(value.replace("\\\\", "\\"));
        }
    }
    values
}

pub fn steam_libraries() -> Vec<String> {
    let home = home_dir();
    let mut roots: Vec<String> = Vec::new();
    if cfg!(target_os = "windows") {
        roots.extend(settings::steam_registry_paths());
    } else {
        for relative in [
            ".local/share/Steam",
            ".steam/steam",
            ".steam/root",
            ".var/app/com.valvesoftware.Steam/data/Steam",
            "snap/steam/common/.local/share/Steam",
        ] {
            roots.push(home.join(relative).to_string_lossy().into_owned());
        }
    }

    let mut libraries: Vec<String> = Vec::new();
    for root in roots {
        if root.is_empty() {
            continue;
        }
        if !libraries.iter().any(|existing| existing == &root) {
            libraries.push(root.clone());
        }
        let vdf = Path::new(&root).join("steamapps/libraryfolders.vdf");
        for path in vdf_paths(&read_text(&vdf)) {
            if is_absolute_path(&path) && !libraries.iter().any(|existing| existing == &path) {
                libraries.push(path);
            }
        }
    }
    libraries
}

fn acf_install_dir(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let needle = "\"installdir\"";
    let mut from = 0usize;
    while let Some(position) = lower[from..].find(needle) {
        let mut index = from + position + needle.len();
        let bytes = text.as_bytes();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index < bytes.len() && bytes[index] == b'"' {
            index += 1;
            let start = index;
            while index < bytes.len() && bytes[index] != b'"' {
                index += 1;
            }
            if index <= bytes.len() {
                return Some(text[start..index].to_string());
            }
        }
        from = from + position + needle.len();
    }
    None
}

pub fn steam_app_id(directory: &str) -> Option<String> {
    let game = Path::new(directory);
    let dir_name = game.file_name()?.to_string_lossy().into_owned();
    let steamapps = game.join("../..");
    for id in ["2772750", "3381680"] {
        let text = read_text(&steamapps.join(format!("appmanifest_{id}.acf")));
        if acf_install_dir(&text).as_deref() == Some(dir_name.as_str()) {
            return Some(id.to_string());
        }
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn java_program(directory: &str, multiplayer: bool, configured: &str) -> String {
    #[cfg(target_os = "windows")]
    let executable = "java.exe";
    #[cfg(not(target_os = "windows"))]
    let executable = "java";

    let configured = configured.trim();
    if !configured.is_empty() {
        let configured_path = Path::new(configured);
        if configured_path.is_dir() {
            for candidate in [
                configured_path.join(executable),
                configured_path.join("bin").join(executable),
            ] {
                if is_executable_file(&candidate) {
                    return absolute_native_path(&candidate.to_string_lossy());
                }
            }
        }
        return absolute_native_path(configured);
    }

    let runtimes: [&str; 2] = if multiplayer {
        ["jdk", "jre"]
    } else {
        ["jre", "jdk"]
    };
    let game = Path::new(directory);
    for runtime in runtimes {
        let candidate = game.join(runtime).join("bin").join(executable);
        if is_executable_file(&candidate) {
            let absolute = if candidate.is_absolute() {
                candidate
            } else {
                std::env::current_dir()
                    .unwrap_or_default()
                    .join(candidate)
            };
            return absolute.to_string_lossy().into_owned();
        }
    }
    executable.to_string()
}

pub fn write_file(path: &Path, contents: &[u8]) -> Result<(), String> {
    fs::write(path, contents).map_err(|error| error.to_string())
}

pub fn set_shell_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = fs::metadata(path) {
            let mut permissions = metadata.permissions();
            permissions.set_mode(0o755);
            let _ = fs::set_permissions(path, permissions);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

pub fn install_loader(directory: &str) -> Option<String> {
    let filename = format!("finality-loader-{}.jar", env!("FINALITY_VERSION"));
    let target = Path::new(directory).join(&filename);
    write_file(&target, LOADER_JAR).ok()?;
    Some(filename)
}

pub fn install_builtin_api(instance_path: &str, appid: &str) -> Result<Option<String>, String> {
    let (file_name, bytes): (&str, &[u8]) = match appid {
        "2772750" => ("aoh3-api.jar", crate::API_AOH3_JAR),
        "3381680" => ("aoh2de-api.jar", crate::API_AOH2DE_JAR),
        _ => return Ok(None),
    };
    let mod_dir = Path::new(instance_path).join(".finality/manager/builtin-api");
    let plugins = mod_dir.join("plugins");
    fs::create_dir_all(&plugins).map_err(|error| error.to_string())?;
    if let Ok(entries) = fs::read_dir(&plugins) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.file_name().and_then(|name| name.to_str()) != Some(file_name) {
                let _ = fs::remove_file(path);
            }
        }
    }
    write_file(&plugins.join(file_name), bytes)?;
    Ok(Some(mod_dir.to_string_lossy().into_owned()))
}

pub fn export_launchers(
    directory: &Path,
    loader: &str,
    multiplayer: bool,
    debug: bool,
) -> Result<(), String> {
    let options = format!(
        "-Dfinality.debug={} -Dfile.encoding=UTF-8 -Dsun.stdout.encoding=UTF-8 -Dsun.stderr.encoding=UTF-8 -jar \"{}\" --core \"{}\"",
        if debug { "true" } else { "false" },
        loader,
        if multiplayer { "multi.jar" } else { "game.jar" }
    );
    let first = if multiplayer { "jdk" } else { "jre" };
    let second = if multiplayer { "jre" } else { "jdk" };

    let shell = r#"#!/bin/sh
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd) || exit 1
cd "$SCRIPT_DIR/.." || exit 1
JAVA=java
if [ -x "%1/bin/java" ]; then JAVA="./%1/bin/java"
elif [ -x "%2/bin/java" ]; then JAVA="./%2/bin/java"
fi
exec "$JAVA" %3 --mods "$SCRIPT_DIR/modlist.json" "$@"
"#
    .replace("%1", first)
    .replace("%2", second)
    .replace("%3", &options);

    let batch = r#"@echo off
setlocal
cd /d "%~dp0.." || exit /b 1
set "JAVA=java.exe"
if exist "%2\bin\java.exe" set "JAVA=%2\bin\java.exe"
if exist "%1\bin\java.exe" set "JAVA=%1\bin\java.exe"
"%JAVA%" %3 --mods "%~dp0modlist.json" %*
exit /b %ERRORLEVEL%
"#
    .replace("%1", first)
    .replace("%2", second)
    .replace("%3", &options)
    .replace('\n', "\r\n");

    let powershell = r#"Set-Location (Join-Path $PSScriptRoot '..') -ErrorAction Stop
$Java = 'java.exe'
if (Test-Path '.\%1\bin\java.exe') { $Java = '.\%1\bin\java.exe' }
elseif (Test-Path '.\%2\bin\java.exe') { $Java = '.\%2\bin\java.exe' }
& $Java %3 --mods (Join-Path $PSScriptRoot 'modlist.json') @args
exit $LASTEXITCODE
"#
    .replace("%1", first)
    .replace("%2", second)
    .replace("%3", &options)
    .replace('\n', "\r\n");

    let shell_path = directory.join("launch.sh");
    write_file(&shell_path, shell.as_bytes())?;
    set_shell_executable(&shell_path);
    write_file(&directory.join("launch.bat"), batch.as_bytes())?;
    write_file(&directory.join("launch.ps1"), powershell.as_bytes())?;
    Ok(())
}

pub fn absolute_native_path(path: &str) -> String {
    let path_buf = Path::new(path);
    let absolute = if path_buf.is_absolute() {
        path_buf.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_default()
            .join(path_buf)
    };
    native_path(&absolute.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vdf_library_paths() {
        let text = r#""libraryfolders"
{
    "0"
    {
        "path" "C:\\Program Files (x86)\\Steam"
    }
    "1"
    {
        "path" "/home/user/Games/SteamLibrary"
        "label" ""
    }
}"#;
        let paths = vdf_paths(text);
        assert_eq!(
            paths,
            vec![
                "C:\\Program Files (x86)\\Steam".to_string(),
                "/home/user/Games/SteamLibrary".to_string()
            ]
        );
    }

    #[test]
    fn strips_windows_verbatim_prefix() {
        assert_eq!(
            strip_verbatim_prefix(r"\\?\D:\SteamLibrary\steamapps\common\Age of History 3"),
            r"D:\SteamLibrary\steamapps\common\Age of History 3"
        );
        assert_eq!(
            strip_verbatim_prefix(r"\\?\UNC\server\share\game"),
            r"\\server\share\game"
        );
        assert_eq!(
            strip_verbatim_prefix(r"D:\SteamLibrary\game"),
            r"D:\SteamLibrary\game"
        );
    }

    #[test]
    fn parses_appmanifest_installdir() {
        let text = "\"AppState\"\n{\n\t\"appid\"\t\t\"2772750\"\n\t\"installdir\"\t\t\"Age of History 3\"\n}\n";
        assert_eq!(
            acf_install_dir(text),
            Some("Age of History 3".to_string())
        );
    }
}
