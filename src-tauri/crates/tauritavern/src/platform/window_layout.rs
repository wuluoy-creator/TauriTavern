//! Mobile window policy and wallpaper publication. Image IO stays in tt-adapter-media.
use tauri::AppHandle;
use tauri::Manager;
use tt_contracts::window_layout::{DrawerBarItem, WindowBackdropRequest, WindowSnapshot};
use tt_domain::errors::DomainError;

#[cfg(target_os = "ios")]
use super::ios_window_layout as native;
#[cfg(target_os = "android")]
use super::window_layout_plugin as native;
#[cfg(target_os = "android")]
pub use super::window_layout_plugin::plugin;

/// Native acceptance binds an image render to the actual window and current wallpaper.
#[derive(serde::Deserialize)]
pub(super) struct WallpaperRenderTarget {
    pub window: WindowSnapshot,
    pub token: u64,
}

pub async fn snapshot(app: &AppHandle) -> Result<Option<WindowSnapshot>, DomainError> {
    native::snapshot(app).await.map(Some)
}

/// Only snapshots from the iOS host announce a drawer bar, so only it receives drawer items.
pub async fn set_drawer_bar_items(
    app: &AppHandle,
    items: Vec<DrawerBarItem>,
) -> Result<(), DomainError> {
    #[cfg(target_os = "ios")]
    return native::set_drawer_bar_items(app, items).await;
    #[cfg(target_os = "android")]
    {
        let _ = (app, items);
        Err(DomainError::InvalidData(
            "The native drawer bar is drawn by the iOS host".into(),
        ))
    }
}

pub async fn set_backdrop(
    app: &AppHandle,
    request: WindowBackdropRequest,
) -> Result<(), DomainError> {
    // Accept before waiting for the decoder: a new wallpaper invalidates old work now.
    let Some(target) = native::begin_backdrop(app, &request).await? else {
        // The window changed after the page took its snapshot; its next publication wins.
        return Ok(());
    };
    let Some(wallpaper) = request.wallpaper else {
        // Color does not affect transparent strips or an image render already in flight.
        return Ok(());
    };
    let renderer =
        app.state::<std::sync::Arc<tt_adapter_media::window_backdrop::WindowBackdropRenderer>>();
    let strips = renderer.render(target.window.clone(), wallpaper).await?;
    native::apply_backdrop(app, target, strips).await
}
