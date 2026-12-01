//! Screen-space pose. Heading 0 points right. Positive heading turns clockwise,
//! which is downward, because the overlay's y axis points down.

use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    pub fn is_right(self) -> bool {
        matches!(self, Facing::Right)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub heading: f32,
    pub facing: Facing,
}

pub fn wrap_angle(mut radians: f32) -> f32 {
    if !radians.is_finite() {
        return 0.0;
    }
    let tau = PI * 2.0;
    radians %= tau;
    if radians <= -PI {
        radians += tau;
    } else if radians > PI {
        radians -= tau;
    }
    radians
}

/// Move `current` toward `target` by at most `max_step` radians, the short way.
pub fn turn_toward(current: f32, target: f32, max_step: f32) -> f32 {
    let max_step = if max_step.is_finite() {
        max_step.abs()
    } else {
        0.0
    };
    let delta = wrap_angle(target - current);
    wrap_angle(current + delta.clamp(-max_step, max_step))
}

/// Horizontal facing follows the heading, except in a small band around straight
/// up or down where the previous facing is kept so the sprite does not flicker.
pub fn facing_from_heading(heading: f32, previous: Facing) -> Facing {
    const COS_EPS: f32 = 0.08;
    let cosine = heading.cos();
    if cosine > COS_EPS {
        Facing::Right
    } else if cosine < -COS_EPS {
        Facing::Left
    } else {
        previous
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turn_is_gradual() {
        let target = PI;
        let mut heading = 0.2f32;
        let step = 0.08;
        let mut flips = 0;
        let mut facing = Facing::Right;
        let mut steps = 0;
        while facing == Facing::Right && steps < 200 {
            let next = turn_toward(heading, target, step);
            assert!((wrap_angle(next - heading)).abs() <= step + 1e-4);
            assert!(next < target - 0.2 || steps > 20);
            heading = next;
            let next_facing = facing_from_heading(heading, facing);
            if next_facing != facing {
                flips += 1;
                facing = next_facing;
            }
            steps += 1;
        }
        assert_eq!(facing, Facing::Left);
        assert_eq!(flips, 1);
        assert!(
            steps > 15,
            "a turn should take more than a few frames, took {steps}"
        );
    }

    #[test]
    fn turn_back_flips_once() {
        let mut heading = PI - 0.2;
        let mut facing = Facing::Left;
        let mut flips = 0;
        for _ in 0..200 {
            heading = turn_toward(heading, 0.0, 0.08);
            let next = facing_from_heading(heading, facing);
            if next != facing {
                flips += 1;
                facing = next;
            }
            if facing == Facing::Right && heading.abs() < 0.3 {
                break;
            }
        }
        assert_eq!(facing, Facing::Right);
        assert_eq!(flips, 1);
    }

    #[test]
    fn same_side_heading_does_not_flip() {
        let mut facing = Facing::Right;
        for heading in [0.0, 0.4, -0.5, 1.0] {
            facing = facing_from_heading(heading, facing);
            assert_eq!(facing, Facing::Right);
        }
    }

    #[test]
    fn vertical_heading_keeps_the_previous_facing() {
        let mut facing = Facing::Right;
        for _ in 0..10 {
            let wobble = if facing.is_right() {
                PI / 2.0 + 0.02
            } else {
                PI / 2.0 - 0.02
            };
            facing = facing_from_heading(wobble, facing);
            assert_eq!(facing, Facing::Right);
        }
        facing = Facing::Left;
        facing = facing_from_heading(-PI / 2.0, facing);
        assert_eq!(facing, Facing::Left);
    }

    #[test]
    fn short_way_across_the_wrap() {
        let next = turn_toward(3.0, -3.0, 0.2);
        let delta = wrap_angle(next - 3.0);
        assert!(delta > 0.0 && delta <= 0.2 + 1e-4, "{next}");
    }
}
