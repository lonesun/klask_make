/// Setup utilities.
pub mod setup;
/// Utilities for inspecting libraries and crates, etc.
pub mod inspector;

/// Initialize **winit backend** for Linux.
/// 
/// Since winit uses old wayland, this forces X11 on Linux. It should be called early,
/// **before creating any windows**.
pub fn initialize_winit_backend() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WINIT_UNIX_BACKEND").is_none() {
        // SAFETY: Called at the start of main before any threads are spawned.
        unsafe { std::env::set_var("WINIT_UNIX_BACKEND", "x11") };
    }
}


use std::path::{Component, /* Path */};

pub fn derive_filename(path: &std::path::PathBuf) -> String {
    path
    .file_name()
    .unwrap_or_default()
    .to_string_lossy()
    .into()
}

pub fn derive_dir_root(path: &std::path::PathBuf) -> String {
    path
    .components()
    .find_map
    ( // ---------------------------------------------------------------------------
        |comp| match
         comp { Component::Normal(name) => Some(name.to_string_lossy()), _ => None}
    ) // ---------------------------------------------------------------------------
    .unwrap_or_default()
    .to_string()
}

pub fn derive_file_dir(path: &std::path::Path) -> String {
    path
    .parent()
    .and_then(|parent| parent.file_name())
    .unwrap_or_default()
    .to_string_lossy()
    .into()
}
