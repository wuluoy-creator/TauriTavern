#[cfg(mobile)]
use std::error::Error;
use std::path::PathBuf;
#[cfg(target_os = "android")]
use std::{io, path::Path};

#[cfg(mobile)]
use tauri::{AppHandle, Manager};

const DATA_ARCHIVE_ROOT_DIR: &str = ".data-archive";
const DATA_ARCHIVE_IMPORTS_DIR: &str = "imports";
const DATA_ARCHIVE_EXPORTS_DIR: &str = "exports";

#[derive(Debug, Clone)]
pub struct RuntimePaths {
    pub app_root: PathBuf,
    pub data_root: PathBuf,
    pub log_root: PathBuf,
    pub archive_imports_root: PathBuf,
    pub archive_exports_root: PathBuf,
}

impl RuntimePaths {
    pub(crate) fn new(app_root: PathBuf) -> Self {
        let data_root = app_root.join("data");
        let log_root = app_root.join("logs");
        let archive_root = app_root.join(DATA_ARCHIVE_ROOT_DIR);
        let archive_imports_root = archive_root.join(DATA_ARCHIVE_IMPORTS_DIR);
        let archive_exports_root = archive_root.join(DATA_ARCHIVE_EXPORTS_DIR);

        Self {
            app_root,
            data_root,
            log_root,
            archive_imports_root,
            archive_exports_root,
        }
    }
}

#[cfg(mobile)]
pub fn resolve_runtime_paths(app_handle: &AppHandle) -> Result<RuntimePaths, Box<dyn Error>> {
    let paths = RuntimePaths::new(resolve_app_data_dir(app_handle)?);
    std::fs::create_dir_all(&paths.data_root)?;
    std::fs::create_dir_all(&paths.log_root)?;
    tracing::info!(
        "data_root: {:?}, log_root: {:?}",
        paths.data_root,
        paths.log_root
    );
    Ok(paths)
}

#[cfg(target_os = "ios")]
fn resolve_app_data_dir(app_handle: &AppHandle) -> Result<PathBuf, Box<dyn Error>> {
    Ok(app_handle.path().app_data_dir()?)
}

#[cfg(target_os = "android")]
fn resolve_app_data_dir(app_handle: &AppHandle) -> Result<PathBuf, Box<dyn Error>> {
    let reported_app_data_dir = app_handle.path().app_data_dir().ok();

    if let Some(path) = reported_app_data_dir.as_ref() {
        if is_android_external_app_data_dir(path) {
            tracing::debug!(
                "Using Android app_data_dir from Tauri path resolver: {:?}",
                path
            );
            return Ok(path.clone());
        }

        if !is_android_internal_app_data_dir(path) {
            tracing::debug!(
                "Using Android app_data_dir from Tauri path resolver (non-internal path): {:?}",
                path
            );
            return Ok(path.clone());
        }
    }

    if let Ok(document_dir) = app_handle.path().document_dir()
        && let Some(derived_external_dir) = derive_android_external_app_data_dir(&document_dir)
    {
        tracing::debug!(
            "Using Android external app data directory derived from document_dir: {:?}",
            derived_external_dir
        );
        return Ok(derived_external_dir);
    }

    if let Some(path) = reported_app_data_dir {
        tracing::warn!(
            "Falling back to Android app_data_dir reported by Tauri path resolver: {:?}",
            path
        );
        return Ok(path);
    }

    Err(Box::new(io::Error::new(
        io::ErrorKind::NotFound,
        "Unable to resolve Android app data directory",
    )))
}

#[cfg(target_os = "android")]
fn derive_android_external_app_data_dir(document_dir: &Path) -> Option<PathBuf> {
    let leaf = document_dir.file_name()?.to_str()?;

    let candidate = if leaf.eq_ignore_ascii_case("documents") {
        let parent = document_dir.parent()?;
        let parent_leaf = parent.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if parent_leaf.eq_ignore_ascii_case("files") {
            parent.parent()?.to_path_buf()
        } else {
            parent.to_path_buf()
        }
    } else if leaf.eq_ignore_ascii_case("files") {
        document_dir.parent()?.to_path_buf()
    } else {
        return None;
    };

    if is_android_external_app_data_dir(&candidate) {
        Some(candidate)
    } else {
        None
    }
}

#[cfg(target_os = "android")]
fn is_android_external_app_data_dir(path: &Path) -> bool {
    let normalized = normalize_android_path(path);
    normalized.contains("/android/data/")
}

#[cfg(target_os = "android")]
fn is_android_internal_app_data_dir(path: &Path) -> bool {
    let normalized = normalize_android_path(path);
    normalized.starts_with("/data/user/") || normalized.starts_with("/data/data/")
}

#[cfg(target_os = "android")]
fn normalize_android_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}
