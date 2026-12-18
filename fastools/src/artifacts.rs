use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub enum BuildArtifactsKind {
    AndroidSplitApk,
    IosRelease { testflight: bool },
}

pub struct CollectedArtifact {
    destination: PathBuf,
}

impl CollectedArtifact {
    pub fn destination(&self) -> &Path {
        &self.destination
    }
}

struct ArtifactCopy {
    source: PathBuf,
    destination_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TauriConfig {
    product_name: String,
    version: String,
}

pub fn collect(project_root: &Path, kind: BuildArtifactsKind) -> Result<Vec<CollectedArtifact>> {
    let config = load_tauri_config(project_root)?;
    let release_dir = project_root.join("release");
    fs::create_dir_all(&release_dir).with_context(|| {
        format!(
            "Failed to create release directory: {}",
            release_dir.display()
        )
    })?;

    let copies = match kind {
        BuildArtifactsKind::AndroidSplitApk => android_artifact_copies(project_root, &config)?,
        BuildArtifactsKind::IosRelease { testflight } => {
            ios_artifact_copies(project_root, &config, testflight)?
        }
    };

    let mut collected = Vec::with_capacity(copies.len());
    for copy in copies {
        let destination = release_dir.join(&copy.destination_name);
        fs::copy(&copy.source, &destination).with_context(|| {
            format!(
                "Failed to copy artifact from {} to {}",
                copy.source.display(),
                destination.display()
            )
        })?;
        collected.push(CollectedArtifact { destination });
    }

    Ok(collected)
}

fn load_tauri_config(project_root: &Path) -> Result<TauriConfig> {
    let config_path = project_root.join("src-tauri/crates/tauritavern/tauri.conf.json");
    let content = fs::read_to_string(&config_path)
        .with_context(|| format!("Failed to read {}", config_path.display()))?;
    serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse {}", config_path.display()))
}

fn android_artifact_copies(project_root: &Path, config: &TauriConfig) -> Result<Vec<ArtifactCopy>> {
    let apk_root =
        project_root.join("src-tauri/crates/tauritavern/gen/android/app/build/outputs/apk");
    ensure_dir(&apk_root)?;

    let mut abi_dirs = fs::read_dir(&apk_root)
        .with_context(|| format!("Failed to read {}", apk_root.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .with_context(|| format!("Failed to read {}", apk_root.display()))?;
    abi_dirs.sort_by_key(|entry| entry.file_name());

    let mut copies = Vec::new();
    for entry in abi_dirs {
        if !entry
            .file_type()
            .with_context(|| format!("Failed to inspect {}", entry.path().display()))?
            .is_dir()
        {
            continue;
        }

        let abi = entry.file_name();
        let abi = abi.to_str().with_context(|| {
            format!("Invalid Android ABI directory: {}", entry.path().display())
        })?;
        let Some(destination_name) = android_destination_name(config, abi) else {
            continue;
        };
        let release_dir = entry.path().join("release");
        if !release_dir.is_dir() {
            continue;
        }

        let mut apks = fs::read_dir(&release_dir)
            .with_context(|| format!("Failed to read {}", release_dir.display()))?
            .filter_map(std::result::Result::ok)
            .map(|item| item.path())
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("apk"))
            .collect::<Vec<_>>();

        apks.sort();

        let source = match apks.as_slice() {
            [source] => source.clone(),
            [] => continue,
            _ => {
                bail!(
                    "Expected exactly one APK in {}, found {}",
                    release_dir.display(),
                    apks.len()
                )
            }
        };

        copies.push(ArtifactCopy {
            source,
            destination_name,
        });
    }

    if copies.is_empty() {
        bail!(
            "No Android split APK artifacts were found in {}",
            apk_root.display()
        );
    }

    Ok(copies)
}

fn ios_artifact_copies(
    project_root: &Path,
    config: &TauriConfig,
    testflight: bool,
) -> Result<Vec<ArtifactCopy>> {
    let source = project_root
        .join("src-tauri/crates/tauritavern/gen/apple/build/arm64")
        .join(format!("{}.ipa", config.product_name));
    ensure_file(&source)?;

    Ok(vec![ArtifactCopy {
        source,
        destination_name: ios_destination_name(config, testflight),
    }])
}

fn release_asset_name(config: &TauriConfig, suffix: &str) -> String {
    format!("{}-{}-{suffix}", config.product_name, config.version)
}

fn android_destination_name(config: &TauriConfig, abi: &str) -> Option<String> {
    let abi = match abi {
        "arm" | "armeabi-v7a" => "armeabi-v7a",
        "arm64" | "arm64-v8a" => "arm64-v8a",
        _ => return None,
    };
    Some(release_asset_name(config, &format!("android-{abi}.apk")))
}

fn ios_destination_name(config: &TauriConfig, testflight: bool) -> String {
    release_asset_name(
        config,
        if testflight {
            "ios-arm64-TestFlight.ipa"
        } else {
            "ios-arm64.ipa"
        },
    )
}

fn ensure_dir(path: &Path) -> Result<()> {
    if path.is_dir() {
        Ok(())
    } else {
        bail!("Directory does not exist: {}", path.display())
    }
}

fn ensure_file(path: &Path) -> Result<()> {
    if path.is_file() {
        Ok(())
    } else {
        bail!("File does not exist: {}", path.display())
    }
}
