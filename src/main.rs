#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};

#[cfg(not(target_os = "windows"))]
fn xdg_portal_available() -> bool {
    if std::env::var_os("FLATPAK_ID").is_some()
        || std::env::var_os("SNAP").is_some()
        || std::path::Path::new("/.flatpak-info").exists()
    {
        return true;
    }
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        return false;
    }
    let data_dirs = std::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
    for dir in data_dirs.split(':').chain(std::iter::once("/usr/share")) {
        if !dir.is_empty()
            && std::path::Path::new(dir)
                .join("dbus-1/services/org.freedesktop.portal.Desktop.service")
                .exists()
        {
            return true;
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        if std::path::Path::new(&home)
            .join(".local/share/dbus-1/services/org.freedesktop.portal.Desktop.service")
            .exists()
        {
            return true;
        }
    }
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        if std::path::Path::new(&runtime).join("bus").exists() {
            for portal in [
                "/usr/libexec/xdg-desktop-portal",
                "/usr/lib/xdg-desktop-portal",
                "/usr/lib64/xdg-desktop-portal",
            ] {
                if std::path::Path::new(portal).exists() {
                    return true;
                }
            }
        }
    }
    false
}

fn configure_platform_theme() {
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(theme) = std::env::var_os("FINALITY_QT_PLATFORMTHEME") {
            if !theme.is_empty() {
                std::env::set_var("QT_QPA_PLATFORMTHEME", theme);
            }
            return;
        }
        if xdg_portal_available() {
            std::env::set_var("QT_QPA_PLATFORMTHEME", "xdgdesktopportal");
        }
    }
}

fn configure_style() -> bool {
    if let Ok(style) = std::env::var("FINALITY_QT_STYLE") {
        let trimmed = style.trim();
        if !trimmed.is_empty() {
            QQuickStyle::set_style(&QString::from(trimmed));
            QQuickStyle::set_fallback_style(&QString::from("Basic"));
            return trimmed.eq_ignore_ascii_case("FluentWinUI3");
        }
    }

    #[cfg(target_os = "windows")]
    {
        // FluentWinUI3 is the Windows 11 style shipped with the Windows Qt
        // packages. If it is unavailable, fall back to the original Basic
        // style and matching QML styling.
        QQuickStyle::set_style(&QString::from("FluentWinUI3"));
        QQuickStyle::set_fallback_style(&QString::from("Basic"));
        true
    }

    #[cfg(not(target_os = "windows"))]
    {
        // FluentWinUI3 is not usable on Linux. Keep the original Basic Qt
        // Quick Controls look that the manager used before the Rust rewrite.
        QQuickStyle::set_style(&QString::from("Basic"));
        QQuickStyle::set_fallback_style(&QString::from("Basic"));
        false
    }
}

fn main() {
    configure_platform_theme();
    let mut application = QGuiApplication::new();
    let fluent_style = configure_style();
    finality_manager_qt::set_fluent_style(fluent_style);
    application
        .pin_mut()
        .set_application_name(&QString::from("Finality Manager"));
    application
        .pin_mut()
        .set_application_version(&QString::from(env!("FINALITY_VERSION")));
    application
        .pin_mut()
        .set_organization_name(&QString::from("Finality Framework"));
    QGuiApplication::set_desktop_file_name(&QString::from(
        "io.github.finalityframework.FinalityManager",
    ));

    finality_manager_qt::init_qml();
    finality_manager_qt::configure_application();
    let mut engine = QQmlApplicationEngine::new();
    engine.pin_mut().load(&QUrl::from(
        "qrc:/qt/qml/io/github/finalityframework/FinalityManager/qml/Main.qml",
    ));

    let code = application.pin_mut().exec();
    std::process::exit(code);
}
