#![cfg(any(mobile, test, feature = "perf"))]
// Test and perf harnesses use the backend without registering the full native command surface.
#![cfg_attr(not(mobile), allow(dead_code))]

mod app;
mod infrastructure;
mod observability_targets;
#[cfg(feature = "perf")]
pub mod perf;
mod platform;
mod presentation;
mod product;

#[cfg(mobile)]
#[tauri::mobile_entry_point]
pub fn run() {
    app::host::run();
}
