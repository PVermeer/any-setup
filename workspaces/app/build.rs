#![allow(dead_code, clippy::expect_used)]

use anyhow::{Context, Result, bail};
use common::{
    app_dirs::AppDirs,
    cli::{Cli, Parser},
    config::{self},
    desktop_assets,
    utils::{self, OnceLockExt},
};
use std::{
    fs::{self},
    path::{Path, PathBuf},
    process::Command,
};

fn main() -> Result<()> {
    println!("cargo:warning=Debug: App build script is running!");
    config::init();
    let app_dirs = AppDirs::new(&Cli::parse())?;
    let is_in_dev_container =
        option_env!("RUN_IN_VSCODE_DEVCONTAINER").is_some_and(|value| value == "true");

    if cfg!(debug_assertions) && is_in_dev_container {
        create_config_symlinks(&app_dirs);
        create_data_symlinks(&app_dirs);
        create_cache_symlinks(&app_dirs);
    }

    install_app_desktop_file(&app_dirs)?;
    install_app_icon(&app_dirs)?;
    create_app_polkit_policy_file(&app_dirs)?;
    create_app_metadata_file(&app_dirs)?;

    Ok(())
}

fn create_config_symlinks(app_dirs: &AppDirs) {
    let config_path = dev_config_path();
    let Ok(app_config_path) = app_dirs.app_user_config() else {
        return;
    };

    let _ = utils::files::create_symlink(&config_path, &app_config_path);
}

fn create_data_symlinks(app_dirs: &AppDirs) {
    let data_path = dev_data_path();
    let Ok(app_data_path) = app_dirs.app_user_data() else {
        return;
    };

    let _ = utils::files::create_symlink(&data_path, &app_data_path);
}

fn create_cache_symlinks(app_dirs: &AppDirs) {
    let cache_path = dev_cache_path();
    let Ok(app_cache_path) = app_dirs.app_cache() else {
        return;
    };

    let _ = utils::files::create_symlink(&cache_path, &app_cache_path);
}

fn install_app_desktop_file(app_dirs: &AppDirs) -> Result<()> {
    let desktop_file =
        desktop_assets::create_app_desktop_file().context("Failed to create desktop file")?;

    validate_desktop_file(&desktop_file).context("Failed to validate desktop file")?;

    let file_name = desktop_file
        .file_name()
        .context("No file name on app-desktop-file")?;
    let save_dir = app_dirs.user_data.join("applications");
    if !save_dir.is_dir() {
        fs::create_dir_all(&save_dir).context("Failed to create applications dir")?;
    }
    let save_file = save_dir.join(file_name);

    fs::copy(desktop_file, save_file).context("Desktop file copy failed")?;
    Ok(())
}

fn install_app_icon(app_dirs: &AppDirs) -> Result<()> {
    let icon_file = desktop_assets::create_app_icon().context("Failed to create app icon")?;
    let file_name = icon_file
        .file_name()
        .context("No file name on app-icon-file")?;

    let save_dir = app_dirs
        .user_data
        .join("icons")
        .join("hicolor")
        .join("512x512")
        .join("apps");
    if !save_dir.is_dir() {
        fs::create_dir_all(&save_dir).context("Failed to create icon dir")?;
    }

    let save_file = save_dir.join(file_name);

    fs::copy(icon_file, save_file).context("Icon copy failed")?;
    Ok(())
}

fn create_app_polkit_policy_file(_app_dirs: &AppDirs) -> Result<()> {
    // Cannot install this on build since this is system only (no user install)
    desktop_assets::create_app_polkit_policy_file()
        .context("Failed to create polkit policy file")?;

    Ok(())
}

fn create_app_metadata_file(_app_dirs: &AppDirs) -> Result<()> {
    let file_path =
        desktop_assets::create_app_metainfo_file().context("Failed to create metainfo file")?;
    validate_metainfo(&file_path).context("Failed to validate metainfo file")?;

    Ok(())
}

fn validate_metainfo(path: &PathBuf) -> Result<()> {
    let mut command = Command::new("appstreamcli");
    command.arg("validate");
    command.arg("--no-net");
    command.arg(path);

    let status = command
        .status()
        .context("Failed to run appstreamcli validate")?;

    if !status.success() {
        bail!("Metainfo file does not validate!")
    }

    Ok(())
}

fn validate_desktop_file(path: &PathBuf) -> Result<()> {
    let mut command = Command::new("desktop-file-validate");
    command.arg(path);

    let status = command
        .status()
        .context("Failed to run desktop-file-validate")?;

    if !status.success() {
        bail!("Desktop file file does not validate!")
    }

    Ok(())
}

fn project_path() -> PathBuf {
    Path::new("")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("Failed to canonicalize project path")
}

fn assets_path() -> PathBuf {
    project_path().join("assets")
}

fn dev_config_path() -> PathBuf {
    project_path().join("dev-config")
}

fn dev_data_path() -> PathBuf {
    project_path().join("dev-data")
}

fn dev_cache_path() -> PathBuf {
    project_path().join("dev-cache")
}

fn dev_assets_path() -> PathBuf {
    project_path().join("dev-assets")
}

fn desktop_file_name() -> String {
    let app_id = config::APP_ID.get_value();
    let extension = "desktop";
    let file_name = format!("{app_id}.{extension}");

    file_name
}

fn icon_file_name() -> String {
    let app_id = config::APP_ID.get_value();
    let extension = "png";
    let file_name = format!("{app_id}.{extension}");

    file_name
}
