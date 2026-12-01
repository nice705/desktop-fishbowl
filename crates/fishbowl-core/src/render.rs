//! What the renderer needs for one paint. The sprite file path stays in `Fish`.

use serde::Serialize;

use crate::state::AppState;
use crate::swim::displayed_sprite_size;
use crate::wave::wave_offsets;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    pub paused: bool,
    pub bounds_width: f32,
    pub bounds_height: f32,
    pub fish: Option<FishFrame>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FishFrame {
    pub x: f32,
    pub y: f32,
    pub facing_right: bool,
    pub display_width: f32,
    pub display_height: f32,
    pub revision: u64,
    /// Lateral offsets along the body, tail at index 0. Not a collision shape.
    pub wave: Vec<f32>,
}

pub fn project(state: &AppState, wave_phase: f32) -> Frame {
    let fish = state.fish.as_ref().map(|fish| {
        let (display_width, display_height) =
            displayed_sprite_size(fish.native_width, fish.native_height, state.bounds);
        FishFrame {
            x: fish.pose.x,
            y: fish.pose.y,
            facing_right: fish.pose.facing.is_right(),
            display_width,
            display_height,
            revision: fish.revision,
            wave: wave_offsets(wave_phase).to_vec(),
        }
    });
    Frame {
        paused: state.paused,
        bounds_width: state.bounds.width,
        bounds_height: state.bounds.height,
        fish,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bounds::Bounds;
    use std::path::PathBuf;

    #[test]
    fn wave_phase_does_not_move_the_fish() {
        let mut state = AppState::new(Bounds::new(1000.0, 700.0));
        state.replace_fish(PathBuf::from("sprites/fish.png"), 180, 70);
        let straight = project(&state, 0.2);
        let waved = project(&state, 1.6);
        let a = straight.fish.unwrap();
        let b = waved.fish.unwrap();
        assert_eq!(a.x, b.x);
        assert_eq!(a.y, b.y);
        assert_eq!(a.facing_right, b.facing_right);
        assert_eq!(a.display_width, b.display_width);
        assert_ne!(a.wave, b.wave);
        assert_eq!(a.wave.len(), crate::wave::WAVE_SAMPLES);
    }

    #[test]
    fn pause_keeps_the_fish_in_the_frame() {
        let mut state = AppState::new(Bounds::new(640.0, 480.0));
        state.replace_fish(PathBuf::from("sprites/fish.png"), 80, 40);
        state.paused = true;
        let frame = project(&state, 0.0);
        assert!(frame.paused);
        assert!(frame.fish.is_some());
    }
}
