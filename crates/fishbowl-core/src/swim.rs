//! Wander, visible turns, horizontal flip, and edge avoidance.
//!
//! `step_pose` moves the sprite box. It does not read the wave phase.

use crate::bounds::Bounds;
use crate::pose::{facing_from_heading, turn_toward, wrap_angle, Facing, Pose};
use crate::rng::XorShift64;
use crate::state::{AppState, Fish};
use crate::wave::WAVE_SPEED;

pub const SIM_DT: f32 = 1.0 / 30.0;
pub const TURN_RATE: f32 = 2.8;

#[derive(Clone, Debug)]
pub struct SwimMemory {
    pub target_heading: f32,
    pub until_wander: f32,
    pub revision: u64,
    pub wave_phase: f32,
}

impl SwimMemory {
    pub fn idle() -> Self {
        Self {
            target_heading: -0.4,
            until_wander: 0.6,
            revision: 0,
            wave_phase: 0.0,
        }
    }

    pub fn for_fish(fish: &Fish) -> Self {
        Self {
            target_heading: fish.pose.heading,
            until_wander: 0.6,
            revision: fish.revision,
            wave_phase: 0.0,
        }
    }
}

/// Returns whether the pose and the wave clock advanced.
pub fn advance(state: &mut AppState, memory: &mut SwimMemory, rng: &mut XorShift64) -> bool {
    let Some(fish) = state.fish.as_ref() else {
        return false;
    };
    if memory.revision != fish.revision {
        *memory = SwimMemory::for_fish(fish);
    }
    if state.paused {
        return false;
    }
    let bounds = state.bounds;
    let fish = state.fish.as_mut().expect("fish checked above");
    step_pose(fish, memory, bounds, SIM_DT, rng);
    memory.wave_phase = (memory.wave_phase + WAVE_SPEED * SIM_DT) % std::f32::consts::TAU;
    true
}

pub fn step_pose(
    fish: &mut Fish,
    memory: &mut SwimMemory,
    bounds: Bounds,
    dt: f32,
    rng: &mut XorShift64,
) {
    if dt <= 0.0 || !dt.is_finite() {
        return;
    }
    let (display_w, display_h) =
        displayed_sprite_size(fish.native_width, fish.native_height, bounds);
    let half = (display_w * 0.5, display_h * 0.5);
    let margin = edge_margin(bounds);
    let target = if let Some(away) = avoidance_heading(&fish.pose, half, bounds, margin) {
        memory.target_heading = away;
        away
    } else {
        memory.until_wander -= dt;
        if memory.until_wander <= 0.0 {
            let delta = rng.range(0.5, 1.3) * if rng.coin() { 1.0 } else { -1.0 };
            memory.target_heading = wrap_angle(fish.pose.heading + delta);
            memory.until_wander = rng.range(1.1, 3.4);
        }
        memory.target_heading
    };
    let before = fish.pose.heading;
    fish.pose.heading = turn_toward(before, target, TURN_RATE * dt);
    fish.pose.facing = facing_from_heading(fish.pose.heading, fish.pose.facing);
    let speed = cruise_speed(bounds) * speed_scale(&fish.pose, half, bounds, margin);
    let (sin_h, cos_h) = fish.pose.heading.sin_cos();
    fish.pose.x += cos_h * speed * dt;
    fish.pose.y += sin_h * speed * dt;
    clamp_center(&mut fish.pose, half, bounds);
}

pub fn displayed_sprite_size(native_w: u32, native_h: u32, bounds: Bounds) -> (f32, f32) {
    let native_w = native_w.max(1) as f32;
    let native_h = native_h.max(1) as f32;
    let max_edge = (bounds.width.min(bounds.height) * 0.28).clamp(48.0, 320.0);
    let fit_w = (bounds.width * 0.42).max(1.0);
    let fit_h = (bounds.height * 0.42).max(1.0);
    let scale = (max_edge / native_w.max(native_h))
        .min(fit_w / native_w)
        .min(fit_h / native_h)
        .clamp(0.01, 8.0);
    (native_w * scale, native_h * scale)
}

pub fn starting_pose(bounds: Bounds, display: (f32, f32)) -> Pose {
    let mut pose = Pose {
        x: bounds.width * 0.5,
        y: bounds.height * 0.5,
        heading: -0.4,
        facing: Facing::Right,
    };
    clamp_center(&mut pose, (display.0 * 0.5, display.1 * 0.5), bounds);
    pose
}

pub fn refit(state: &mut AppState, bounds: Bounds) {
    state.bounds = Bounds::new(bounds.width, bounds.height);
    if let Some(fish) = state.fish.as_mut() {
        let (display_w, display_h) =
            displayed_sprite_size(fish.native_width, fish.native_height, state.bounds);
        clamp_center(
            &mut fish.pose,
            (display_w * 0.5, display_h * 0.5),
            state.bounds,
        );
    }
}

fn edge_margin(bounds: Bounds) -> f32 {
    (bounds.width.min(bounds.height) * 0.16).clamp(32.0, 180.0)
}

fn cruise_speed(bounds: Bounds) -> f32 {
    (bounds.width.max(bounds.height) / 16.0).clamp(36.0, 140.0)
}

fn speed_scale(pose: &Pose, half: (f32, f32), bounds: Bounds, margin: f32) -> f32 {
    let gap = edge_gap(pose, half, bounds);
    if gap >= margin {
        1.0
    } else {
        let closeness = (gap / margin).clamp(0.0, 1.0);
        0.18 + 0.82 * closeness
    }
}

fn edge_gap(pose: &Pose, half: (f32, f32), bounds: Bounds) -> f32 {
    let left = pose.x - half.0;
    let right = bounds.width - (pose.x + half.0);
    let top = pose.y - half.1;
    let bottom = bounds.height - (pose.y + half.1);
    left.min(right).min(top).min(bottom)
}

fn avoidance_heading(pose: &Pose, half: (f32, f32), bounds: Bounds, margin: f32) -> Option<f32> {
    let left = pose.x - half.0;
    let right = bounds.width - (pose.x + half.0);
    let top = pose.y - half.1;
    let bottom = bounds.height - (pose.y + half.1);
    let mut steer_x = 0.0;
    let mut steer_y = 0.0;
    if left < margin {
        steer_x += margin - left;
    }
    if right < margin {
        steer_x -= margin - right;
    }
    if top < margin {
        steer_y += margin - top;
    }
    if bottom < margin {
        steer_y -= margin - bottom;
    }
    if steer_x == 0.0 && steer_y == 0.0 {
        None
    } else {
        Some(steer_y.atan2(steer_x))
    }
}

fn clamp_center(pose: &mut Pose, half: (f32, f32), bounds: Bounds) {
    pose.x = clamp_axis(pose.x, half.0, bounds.width);
    pose.y = clamp_axis(pose.y, half.1, bounds.height);
}

fn clamp_axis(value: f32, half: f32, span: f32) -> f32 {
    if !value.is_finite() || span <= half * 2.0 {
        span * 0.5
    } else {
        value.clamp(half, span - half)
    }
}

#[cfg(test)]
fn sprite_inside(pose: &Pose, half: (f32, f32), bounds: Bounds) -> bool {
    pose.x - half.0 >= -0.6
        && pose.y - half.1 >= -0.6
        && pose.x + half.0 <= bounds.width + 0.6
        && pose.y + half.1 <= bounds.height + 0.6
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fish_at(x: f32, y: f32, heading: f32) -> Fish {
        Fish {
            sprite_path: PathBuf::from("sprites/fish.png"),
            native_width: 200,
            native_height: 80,
            pose: Pose {
                x,
                y,
                heading,
                facing: Facing::Right,
            },
            revision: 1,
        }
    }

    #[test]
    fn display_size_uses_the_overlay_not_the_source_pixels() {
        let bounds = Bounds::new(1280.0, 720.0);
        let (width, height) = displayed_sprite_size(4000, 1600, bounds);
        assert!(width > height);
        assert!(width <= 320.0 + 0.1, "{width}");
        assert!(height < 200.0, "{height}");
    }

    #[test]
    fn paused_advance_does_not_move_or_wave() {
        let bounds = Bounds::new(900.0, 600.0);
        let mut state = AppState::new(bounds);
        state.replace_fish(PathBuf::from("fish.png"), 200, 80);
        state.paused = true;
        let before = state.fish.clone().unwrap();
        let mut memory = SwimMemory::for_fish(&before);
        memory.wave_phase = 0.4;
        let mut rng = XorShift64::seed(7);
        assert!(!advance(&mut state, &mut memory, &mut rng));
        assert_eq!(state.fish.unwrap().pose, before.pose);
        assert!((memory.wave_phase - 0.4).abs() < 1e-6);
    }

    #[test]
    fn zero_dt_does_not_move() {
        let bounds = Bounds::new(900.0, 600.0);
        let mut fish = fish_at(450.0, 300.0, 0.2);
        let before = fish.pose;
        let mut memory = SwimMemory::for_fish(&fish);
        step_pose(
            &mut fish,
            &mut memory,
            bounds,
            0.0,
            &mut XorShift64::seed(1),
        );
        assert_eq!(fish.pose, before);
    }

    #[test]
    fn one_step_turns_a_little_and_does_not_snap() {
        let bounds = Bounds::new(1600.0, 900.0);
        let mut fish = fish_at(800.0, 450.0, 0.0);
        let mut memory = SwimMemory::for_fish(&fish);
        memory.target_heading = std::f32::consts::PI;
        memory.until_wander = 10.0;
        step_pose(
            &mut fish,
            &mut memory,
            bounds,
            SIM_DT,
            &mut XorShift64::seed(1),
        );
        let delta = wrap_angle(fish.pose.heading);
        assert!(delta > 0.0 && delta <= TURN_RATE * SIM_DT + 1e-4, "{delta}");
        assert_eq!(fish.pose.facing, Facing::Right);
    }

    #[test]
    fn right_edge_turns_the_fish_around_without_leaving() {
        let bounds = Bounds::new(1280.0, 720.0);
        let (display_w, display_h) = displayed_sprite_size(200, 80, bounds);
        let half = (display_w * 0.5, display_h * 0.5);
        let mut fish = fish_at(bounds.width - half.0 - 8.0, 360.0, 0.0);
        let mut memory = SwimMemory::for_fish(&fish);
        let mut rng = XorShift64::seed(3);
        assert_eq!(fish.pose.facing, Facing::Right);
        for _ in 0..90 {
            step_pose(&mut fish, &mut memory, bounds, SIM_DT, &mut rng);
            assert!(
                sprite_inside(&fish.pose, half, bounds),
                "left the overlay at {:?}",
                fish.pose
            );
        }
        assert!(
            fish.pose.heading.cos() < 0.0,
            "heading should face away from the right edge, got {}",
            fish.pose.heading
        );
        assert_eq!(fish.pose.facing, Facing::Left);
    }

    #[test]
    fn each_edge_steers_inward() {
        let bounds = Bounds::new(1000.0, 800.0);
        let half = (40.0, 20.0);
        let margin = 100.0;
        let cases = [
            (bounds.width - 50.0, 400.0, -1.0, 0.0),
            (50.0, 400.0, 1.0, 0.0),
            (500.0, 30.0, 0.0, 1.0),
            (500.0, bounds.height - 30.0, 0.0, -1.0),
        ];
        for (x, y, expect_x, expect_y) in cases {
            let pose = Pose {
                x,
                y,
                heading: 0.0,
                facing: Facing::Right,
            };
            let heading = avoidance_heading(&pose, half, bounds, margin).unwrap();
            let (sin_h, cos_h) = heading.sin_cos();
            assert!(
                cos_h * expect_x + sin_h * expect_y > 0.7,
                "({x},{y}) steered to {heading}"
            );
        }
        let middle = Pose {
            x: 500.0,
            y: 400.0,
            heading: 0.2,
            facing: Facing::Right,
        };
        assert!(avoidance_heading(&middle, half, bounds, margin).is_none());
    }

    #[test]
    fn open_water_changes_course_instead_of_shuttling() {
        let bounds = Bounds::new(4000.0, 3000.0);
        let mut fish = fish_at(2000.0, 1500.0, 0.0);
        let mut memory = SwimMemory::for_fish(&fish);
        let mut rng = XorShift64::seed(11);
        let mut min_y = fish.pose.y;
        let mut max_y = fish.pose.y;
        let mut saw_diagonal = false;
        for _ in 0..(30 * 8) {
            step_pose(&mut fish, &mut memory, bounds, SIM_DT, &mut rng);
            min_y = min_y.min(fish.pose.y);
            max_y = max_y.max(fish.pose.y);
            if fish.pose.heading.sin().abs() > 0.35 {
                saw_diagonal = true;
            }
        }
        assert!(saw_diagonal, "heading stayed horizontal");
        assert!(max_y - min_y > 40.0, "y span {}", max_y - min_y);
        let (display_w, display_h) = displayed_sprite_size(200, 80, bounds);
        assert!(sprite_inside(
            &fish.pose,
            (display_w * 0.5, display_h * 0.5),
            bounds
        ));
    }

    #[test]
    fn a_long_swim_stays_inside_and_is_not_stuck() {
        let bounds = Bounds::new(1100.0, 700.0);
        let mut state = AppState::new(bounds);
        state.replace_fish(PathBuf::from("fish.png"), 240, 90);
        let start = state.fish.as_ref().unwrap().pose;
        let mut memory = SwimMemory::idle();
        let mut rng = XorShift64::seed(42);
        let mut min_x = start.x;
        let mut max_x = start.x;
        for _ in 0..(30 * 40) {
            assert!(advance(&mut state, &mut memory, &mut rng));
            let fish = state.fish.as_ref().unwrap();
            let (display_w, display_h) =
                displayed_sprite_size(fish.native_width, fish.native_height, bounds);
            assert!(sprite_inside(
                &fish.pose,
                (display_w * 0.5, display_h * 0.5),
                bounds
            ));
            min_x = min_x.min(fish.pose.x);
            max_x = max_x.max(fish.pose.x);
        }
        assert!(max_x - min_x > 80.0, "x span {}", max_x - min_x);
    }

    #[test]
    fn replacing_the_fish_resets_motion_memory_on_the_next_step() {
        let mut state = AppState::new(Bounds::new(800.0, 600.0));
        state.replace_fish(PathBuf::from("one.png"), 100, 40);
        let mut memory = SwimMemory::for_fish(state.fish.as_ref().unwrap());
        memory.wave_phase = 1.2;
        memory.target_heading = 2.0;
        state.replace_fish(PathBuf::from("two.png"), 80, 80);
        let mut rng = XorShift64::seed(5);
        assert!(advance(&mut state, &mut memory, &mut rng));
        assert_eq!(memory.revision, 2);
        assert!(memory.wave_phase < 0.2);
        assert_eq!(
            state.fish.as_ref().unwrap().sprite_path,
            PathBuf::from("two.png")
        );
    }
}
