use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn read_version(manifest: &Path) -> String {
    let version_file = manifest.join("../VERSION");
    if version_file.is_file() {
        println!("cargo:rerun-if-changed={}", version_file.display());
        if let Ok(version) = std::fs::read_to_string(&version_file) {
            let version = version.trim();
            if !version.is_empty() {
                return version.to_string();
            }
        }
    }
    std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.0.0".to_string())
}

fn find_loader_jar(manifest: &Path, version: &str) -> PathBuf {
    if let Some(path) = std::env::var_os("LOADER_JAR").filter(|value| !value.is_empty()) {
        let path = PathBuf::from(path);
        return if path.is_absolute() {
            path
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        };
    }
    manifest.join(format!("res/finality-loader-{version}.jar"))
}

fn loader_version_from_jar(path: &Path) -> String {
    let file = File::open(path)
        .unwrap_or_else(|error| panic!("failed to open loader JAR {}: {error}", path.display()));
    let mut archive = zip::ZipArchive::new(file)
        .unwrap_or_else(|error| panic!("failed to read loader JAR {}: {error}", path.display()));
    let mut entry = archive
        .by_name("META-INF/finality-loader.properties")
        .unwrap_or_else(|error| {
            panic!(
                "loader JAR {} has no META-INF/finality-loader.properties: {error}",
                path.display()
            )
        });
    let mut properties = String::new();
    entry
        .read_to_string(&mut properties)
        .expect("failed to read loader properties");
    properties
        .lines()
        .find_map(|line| line.strip_prefix("version=").map(str::trim))
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown")
        .to_string()
}

fn copy_asset(source: &Path, destination: &Path) {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent).expect("failed to create resource directory");
    }
    std::fs::copy(source, destination).unwrap_or_else(|error| {
        panic!(
            "failed to copy resource {} to {}: {error}",
            source.display(),
            destination.display()
        )
    });
}

fn generate_resources(manifest: &Path, out_dir: &Path) -> PathBuf {
    let resource_dir = out_dir.join("resources");
    let icon_dir = resource_dir.join("icons");
    std::fs::create_dir_all(&icon_dir).expect("failed to create resource directory");

    let assets = [
        ("res/logo.png", "logo.png"),
        ("res/default-background.jpg", "default-background.jpg"),
        ("res/aoh2de.png", "aoh2de.png"),
        ("res/aoh3.png", "aoh3.png"),
        ("res/noise.png", "noise.png"),
    ];
    let mut entries: Vec<String> = Vec::new();
    for (source, alias) in assets {
        let source_path = manifest.join(source);
        println!("cargo:rerun-if-changed={}", source_path.display());
        copy_asset(&source_path, &resource_dir.join(alias));
        entries.push(alias.to_string());
    }

    let qml_icons = manifest.join("res/icons");
    println!("cargo:rerun-if-changed={}", qml_icons.display());
    if let Ok(read_dir) = std::fs::read_dir(&qml_icons) {
        let mut icons: Vec<PathBuf> = read_dir
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                matches!(
                    path.extension().and_then(|ext| ext.to_str()),
                    Some("png") | Some("svg")
                )
            })
            .collect();
        icons.sort();
        for path in icons {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            copy_asset(&path, &icon_dir.join(&name));
            entries.push(format!("icons/{name}"));
        }
    }

    let mut qrc = String::from("<RCC>\n  <qresource prefix=\"/\">\n");
    for alias in &entries {
        qrc.push_str(&format!("    <file alias=\"{alias}\">{alias}</file>\n"));
    }
    qrc.push_str("  </qresource>\n</RCC>\n");
    let qrc_path = resource_dir.join("resources.qrc");
    std::fs::write(&qrc_path, qrc).expect("failed to write resources.qrc");
    qrc_path
}

fn generate_api_tables(manifest: &Path, out_dir: &Path, version: &str) -> Result<(), String> {
    let jars = [
        (format!("res/finality-api-aoh3-{version}.jar"), "api-aoh3.jar", "API_AOH3_JAR"),
        (format!("res/finality-api-aoh2de-{version}.jar"), "api-aoh2de.jar", "API_AOH2DE_JAR"),
    ];
    let mut generated = String::new();
    for (source, target, symbol) in jars {
        let source_path = manifest.join(&source);
        println!("cargo:rerun-if-changed={}", source_path.display());
        if !source_path.is_file() {
            return Err(format!(
                "API JAR missing at {}. Build the API project or provide the {} artifact.",
                source_path.display(),
                source
            ));
        }
        std::fs::copy(&source_path, out_dir.join(target)).map_err(|error| error.to_string())?;
        generated.push_str(&format!(
            "pub static {symbol}: &[u8] = include_bytes!(\"{target}\");\n"
        ));
    }
    std::fs::write(out_dir.join("api_data.rs"), generated).map_err(|error| error.to_string())
}

fn generate_loader_table(manifest: &Path, out_dir: &Path, version: &str) -> Result<String, String> {
    let jar_path = find_loader_jar(manifest, version);
    println!("cargo:rerun-if-changed={}", jar_path.display());
    println!("cargo:rerun-if-env-changed=LOADER_JAR");
    if !jar_path.is_file() {
        return Err(format!(
            "loader JAR missing at {}. Build the loader or set LOADER_JAR.",
            jar_path.display()
        ));
    }
    let loader_version = loader_version_from_jar(&jar_path);
    std::fs::copy(&jar_path, out_dir.join("loader.jar")).expect("failed to copy loader JAR");
    std::fs::write(
        out_dir.join("loader_data.rs"),
        "pub static LOADER_JAR: &[u8] = include_bytes!(\"loader.jar\");\n",
    )
    .expect("failed to write loader_data.rs");
    Ok(loader_version)
}

fn configure_windows_resource(manifest: &Path, out_dir: &Path, version: &str) {
    let template_path = manifest.join("packaging/windows.rc");
    println!("cargo:rerun-if-changed={}", template_path.display());
    println!("cargo:rerun-if-changed={}", manifest.join("packaging/windows.manifest").display());
    println!("cargo:rerun-if-changed={}", manifest.join("packaging/io.github.finalityframework.FinalityManager.ico").display());
    let template = std::fs::read_to_string(&template_path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", template_path.display()));
    let components: Vec<&str> = version.split('.').collect();
    let mut numbers = [0u32; 4];
    for (index, component) in components.iter().take(4).enumerate() {
        numbers[index] = component.parse().unwrap_or(0);
    }
    let comma_version = format!("{},{},{},{}", numbers[0], numbers[1], numbers[2], numbers[3]);
    let rc = template
        .replace("@VERSION_COMMA@", &comma_version)
        .replace("@VERSION@", version);
    let rc_path = out_dir.join("windows-resource.rc");
    std::fs::write(&rc_path, rc).expect("failed to write Windows resource script");

    let obj_path = out_dir.join("windows-resource.o");
    let windres = std::env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".to_string());
    let packaging = manifest.join("packaging");
    let status = Command::new(&windres)
        .arg("-I")
        .arg(&packaging)
        .args(["-O", "coff", "-i"])
        .arg(&rc_path)
        .arg("-o")
        .arg(&obj_path)
        .status()
        .unwrap_or_else(|error| panic!("failed to run {windres}: {error}"));
    if !status.success() {
        panic!("{windres} failed with status {status}");
    }
    println!("cargo:rustc-link-arg={}", obj_path.display());
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=qml");
    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-env-changed=QMAKE");

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let version = read_version(&manifest);
    println!("cargo:rustc-env=FINALITY_VERSION={version}");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let loader_version = match generate_loader_table(&manifest, &out_dir, &version) {
        Ok(value) => value,
        Err(message) => {
            println!("cargo:warning={message}");
            panic!("{message}");
        }
    };
    println!("cargo:rustc-env=FINALITY_LOADER_VERSION={loader_version}");
    if let Err(message) = generate_api_tables(&manifest, &out_dir, &version) {
        println!("cargo:warning={message}");
        panic!("{message}");
    }

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        configure_windows_resource(&manifest, &out_dir, &version);
    }

    let qrc_path = generate_resources(&manifest, &out_dir);

    let qml_files = [
        "qml/Main.qml",
        "qml/Sidebar.qml",
        "qml/ActionButton.qml",
        "qml/PageHeader.qml",
        "qml/ManagePage.qml",
        "qml/InstancePage.qml",
        "qml/SettingsPage.qml",
        "qml/ModEditor.qml",
        "qml/IconButton.qml",
        "qml/ModSwitch.qml",
        "qml/LiveLog.qml",
    ];
    let mut builder = CxxQtBuilder::new_qml_module(
        QmlModule::new("io.github.finalityframework.FinalityManager")
            .qml_files(qml_files)
            .depend("QtQuick")
            .depend("QtQuick.Controls")
            .depend("QtQuick.Layouts")
            .depend("QtQuick.Dialogs")
            .depend("QtQuick.Effects"),
    )
    .qt_module("Gui")
    .qt_module("Qml")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .qt_module("Network")
    .files(["src/controller.rs"])
    .cpp_file("src/qt_helpers.cpp")
    .qrc(qrc_path);
    unsafe {
        builder = builder.cc_builder(|cc| {
            cc.include("src");
            cc.define("NDEBUG", None);
        });
    }
    builder.build();
}
