use std::sync::Arc;

use crate::presentation::web_resources::tauri_resource_adapter::handle_tauri_web_resource_request;
use tt_application::services::host_resource_service::HostResourceService;

pub(super) fn create_main_window(
    app: &mut tauri::App,
    host_resource_service: Arc<HostResourceService>,
) -> Result<tauri::webview::WebviewWindow, Box<dyn std::error::Error>> {
    // Build the configured window with resource interception installed before the page loads.
    let window_config = app
        .config()
        .app
        .windows
        .iter()
        .find(|config| config.label == "main")
        .expect("Main window config with label 'main' is missing");

    let window = tauri::webview::WebviewWindowBuilder::from_config(app.handle(), window_config)?
        .initialization_script(crate::platform::identity::initialization_script())
        .on_web_resource_request(move |request, response| {
            handle_tauri_web_resource_request(host_resource_service.as_ref(), &request, response);
        })
        .build()?;

    #[cfg(target_os = "ios")]
    crate::infrastructure::ios_webview::configure_main_wkwebview(&window)?;

    Ok(window)
}
