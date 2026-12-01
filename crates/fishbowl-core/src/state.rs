use std::path::PathBuf;

use crate::bounds::Bounds;
use crate::pose::Pose;

#[derive(Clone, Debug, PartialEq)]
pub struct Fish {
    pub sprite_path: PathBuf,
    pub native_width: u32,
    pub native_height: u32,
    pub pose: Pose,
    pub revision: u64,
}

/// The only shared model. `paused` and `fish` are the product state.
/// `bounds` is the overlay work area the fish is swimming in.
#[derive(Clone, Debug, PartialEq)]
pub struct AppState {
    pub paused: bool,
    pub fish: Option<Fish>,
    pub bounds: Bounds,
}

impl AppState {
    pub fn new(bounds: Bounds) -> Self {
        Self {
            paused: false,
            fish: None,
            bounds: Bounds::new(bounds.width, bounds.height),
        }
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.paused = !self.paused;
        self.paused
    }

    /// Adding a fish replaces the one already on screen. The new fish starts
    /// in the middle. Pause is left as it was.
    pub fn replace_fish(
        &mut self,
        sprite_path: PathBuf,
        native_width: u32,
        native_height: u32,
    ) -> u64 {
        let revision = self
            .fish
            .as_ref()
            .map(|fish| fish.revision)
            .unwrap_or(0)
            .saturating_add(1);
        let display = crate::swim::displayed_sprite_size(native_width, native_height, self.bounds);
        let pose = crate::swim::starting_pose(self.bounds, display);
        self.fish = Some(Fish {
            sprite_path,
            native_width,
            native_height,
            pose,
            revision,
        });
        revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn bounds() -> Bounds {
        Bounds::new(1280.0, 720.0)
    }

    #[test]
    fn pause_toggles_and_a_second_toggle_resumes() {
        let mut state = AppState::new(bounds());
        assert!(state.toggle_pause());
        assert!(state.paused);
        assert!(!state.toggle_pause());
        assert!(!state.paused);
    }

    #[test]
    fn replace_keeps_one_fish_and_does_not_clear_pause() {
        let mut state = AppState::new(bounds());
        state.paused = true;
        let first = state.replace_fish(PathBuf::from("a.png"), 200, 80);
        let second = state.replace_fish(PathBuf::from("b.png"), 120, 60);
        let fish = state.fish.unwrap();
        assert_eq!(first, 1);
        assert_eq!(second, 2);
        assert_eq!(fish.revision, 2);
        assert_eq!(fish.sprite_path, PathBuf::from("b.png"));
        assert!(state.paused);
        assert!(fish.pose.x > 0.0 && fish.pose.x < 1280.0);
        assert!(fish.pose.y > 0.0 && fish.pose.y < 720.0);
    }
}
