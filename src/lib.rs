//! Finality Manager Qt application logic, QML bridge and Rust modules.

use std::sync::atomic::{AtomicBool, Ordering};

static FLUENT_STYLE: AtomicBool = AtomicBool::new(false);

/// Selects whether the frontend should use FluentWinUI3-specific styling.
/// Linux falls back to the original Basic Qt Quick Controls look.
pub fn set_fluent_style(enabled: bool) {
    FLUENT_STYLE.store(enabled, Ordering::Relaxed);
}

pub fn fluent_style() -> bool {
    FLUENT_STYLE.load(Ordering::Relaxed)
}

pub mod config;
pub mod controller;
pub mod i18n;
pub mod keyfile;
pub mod mods;
pub mod platform;
pub mod playlists;
pub mod settings;
pub mod updater;

include!(concat!(env!("OUT_DIR"), "/loader_data.rs"));
include!(concat!(env!("OUT_DIR"), "/api_data.rs"));

extern "C" {
    fn cxx_qt_init_crate_finality_manager_qt() -> bool;
    fn cxx_qt_init_crate_cxx_qt_lib() -> bool;
    fn cxx_qt_init_crate_cxx_qt() -> bool;
}

/// Registers the compiled-in CXX-Qt types, QML module and resources.
pub fn init_qml() {
    unsafe {
        cxx_qt_init_crate_cxx_qt();
        cxx_qt_init_crate_cxx_qt_lib();
        cxx_qt_init_crate_finality_manager_qt();
    }
    cxx_qt::init_qml_module!("io.github.finalityframework.FinalityManager");
}

pub fn configure_application() {
    controller::configure_application();
}
