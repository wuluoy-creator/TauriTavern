//! Runtime path resolution and publication.
//!
//! Runtime paths are the first managed state published during setup. Every later
//! host subsystem reads data/log/resource locations from this one snapshot, so
//! do not resolve paths again in sibling modules.

use crate::infrastructure::paths::{RuntimePaths, resolve_runtime_paths};
use tauri::Manager;

pub(super) fn install(
    app: &mut tauri::App,
    app_handle: &tauri::AppHandle,
) -> Result<RuntimePaths, Box<dyn std::error::Error>> {
    // Resolve once, ensure startup directories, then publish the exact clone
    // consumed by commands, resource services, and AppState initialization.
    let runtime_paths = resolve_runtime_paths(app_handle)?;
    app.manage(runtime_paths.clone());
    Ok(runtime_paths)
}
