//! Domain for desktop-fishbowl.
//!
//! The overlay, tray, and webview are shells around this crate. Pose, the
//! imported sprite, and app-data paths live here so a later drawing surface
//! can replace the webview without a second model of the fish.
//!
//! The body wave is a list of visual samples. Pose integration does not read it.

mod bounds;
mod instance;
mod paths;
mod photo;
mod pose;
mod render;
mod rng;
mod schedule;
mod state;
mod swim;
mod wave;

pub use bounds::Bounds;
pub use instance::{instance_lock_path, try_lock, InstanceLock};
pub use paths::{app_data_dir, resolve_app_data_dir, sprite_path, APP_DIR_NAME};
pub use photo::{import_png, inspect_png, load_sprite, ImportError, SpriteInfo};
pub use pose::{facing_from_heading, turn_toward, wrap_angle, Facing, Pose};
pub use render::{project, FishFrame, Frame};
pub use rng::XorShift64;
pub use schedule::{frame_wait, FrameWait, FRAME_INTERVAL};
pub use state::{AppState, Fish};
pub use swim::{
    advance, displayed_sprite_size, refit, starting_pose, step_pose, SwimMemory, SIM_DT,
};
pub use wave::{wave_offsets, wave_weight, WAVE_SAMPLES};

#[cfg(test)]
mod test_support {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static NEXT: AtomicU64 = AtomicU64::new(1);

    pub fn scratch(name: &str) -> PathBuf {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "desktop-fishbowl-{name}-{}-{nanos}-{n}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
