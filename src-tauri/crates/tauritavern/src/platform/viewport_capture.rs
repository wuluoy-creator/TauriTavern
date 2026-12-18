use tt_domain::errors::DomainError;

pub async fn capture_png(webview: &tauri::Webview) -> Result<Vec<u8>, DomainError> {
    #[cfg(target_os = "ios")]
    let (platform, result) = (
        "iOS",
        crate::infrastructure::ios_webview_capture::capture_png(webview).await,
    );
    #[cfg(target_os = "android")]
    let (platform, result) = {
        use tauri::Manager;
        (
            "Android",
            super::window_layout_plugin::capture_viewport(webview.app_handle()).await,
        )
    };
    result.map_err(|error| {
        DomainError::InternalError(format!("{platform} viewport capture: {error}"))
    })
}
