/// Setup utilities.
pub mod setup;
/// Utilities for inspecting libraries and crates, etc.
pub mod inspector;

use std::path::Component;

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
