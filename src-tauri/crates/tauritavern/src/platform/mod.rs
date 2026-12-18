#[cfg(mobile)]
pub mod file_transfer;
#[cfg(mobile)]
pub mod generation_background;
pub mod identity;
#[cfg(target_os = "ios")]
pub mod ios_document_picker;
#[cfg(target_os = "ios")]
mod ios_drawer_bar;
#[cfg(target_os = "ios")]
pub mod ios_share_sheet;
#[cfg(target_os = "ios")]
pub mod ios_ui;
#[cfg(target_os = "ios")]
pub mod ios_window_layout;
pub mod ipc;
#[cfg(mobile)]
pub mod lan_discovery;
#[cfg(target_os = "android")]
pub mod speech_synthesis;
#[cfg(mobile)]
pub mod viewport_capture;
#[cfg(mobile)]
pub mod window_layout;
#[cfg(target_os = "android")]
mod window_layout_plugin;
