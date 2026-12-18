//! Compile-target facts shared by native composition and the main WebView.

use tt_contracts::host::HostPlatform;

#[cfg(target_os = "android")]
pub const HOST_PLATFORM: HostPlatform = HostPlatform::Android;
#[cfg(target_os = "ios")]
pub const HOST_PLATFORM: HostPlatform = HostPlatform::Ios;

// Backend tests and the Chromium replay exercise Android's policy scope and transfer limits.
#[cfg(all(not(mobile), any(test, feature = "perf")))]
pub const HOST_PLATFORM: HostPlatform = HostPlatform::Android;

#[cfg(mobile)]
pub fn initialization_script() -> String {
    let identity = serde_json::json!({ "platform": HOST_PLATFORM, "kind": "mobile" });
    // Wry may inject into child frames or replay initialization on Android.
    format!(
        "if (window === window.top && !window.__TAURITAVERN_HOST__) {{ \
         Object.defineProperty(window, '__TAURITAVERN_HOST__', {{ value: Object.freeze({identity}) }}); \
         }}"
    )
}
