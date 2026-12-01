//! Per-user paths. Photos are files under this directory and nowhere else.

use std::path::{Path, PathBuf};

pub const APP_DIR_NAME: &str = "desktop-fishbowl";

pub fn app_data_dir(base: &Path) -> PathBuf {
    base.join(APP_DIR_NAME)
}

pub fn sprite_path(app_data: &Path) -> PathBuf {
    app_data.join("sprites").join("fish.png")
}

pub fn resolve_app_data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("DESKTOP_FISHBOWL_DATA_DIR") {
        let path = PathBuf::from(dir);
        if !path.as_os_str().is_empty() {
            return path;
        }
    }
    platform_base().join(APP_DIR_NAME)
}

fn platform_base() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(roaming) = nonempty_env("APPDATA") {
            return roaming;
        }
        if let Some(home) = nonempty_env("USERPROFILE") {
            return home.join("AppData").join("Roaming");
        }
        return PathBuf::from(".");
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = nonempty_env("XDG_DATA_HOME") {
            return xdg;
        }
        if let Some(home) = nonempty_env("HOME") {
            return home.join(".local").join("share");
        }
        PathBuf::from(".")
    }
}

fn nonempty_env(key: &str) -> Option<PathBuf> {
    let value = std::env::var_os(key)?;
    if value.is_empty() {
        None
    } else {
        Some(PathBuf::from(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_path_stays_under_app_data() {
        let app = Path::new("app-data");
        let sprite = sprite_path(app);
        assert!(sprite.starts_with(app));
        assert_eq!(
            sprite.strip_prefix(app).unwrap(),
            Path::new("sprites").join("fish.png")
        );
    }

    #[test]
    fn app_dir_name_is_stable() {
        let dir = app_data_dir(Path::new("Roaming"));
        assert_eq!(
            dir.file_name().and_then(|name| name.to_str()),
            Some(APP_DIR_NAME)
        );
    }

    #[test]
    fn default_dir_uses_the_app_name_when_override_is_unset() {
        if std::env::var_os("DESKTOP_FISHBOWL_DATA_DIR").is_some() {
            return;
        }
        let dir = resolve_app_data_dir();
        assert_eq!(
            dir.file_name().and_then(|name| name.to_str()),
            Some(APP_DIR_NAME)
        );
    }
}
