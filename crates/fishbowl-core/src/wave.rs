//! Visual body wave. Samples are fractions of the sprite height, stronger at
//! the tail. The tail is the left side of a cutout that faces right.
//! Nothing in pose integration reads these values.

use std::f32::consts::TAU;

pub const WAVE_SAMPLES: usize = 24;
pub const WAVE_SPEED: f32 = 2.6;

pub fn wave_weight(from_tail: f32) -> f32 {
    let from_tail = from_tail.clamp(0.0, 1.0);
    0.22 + 0.78 * (1.0 - from_tail)
}

pub fn wave_sample(from_tail: f32, phase: f32) -> f32 {
    let from_tail = from_tail.clamp(0.0, 1.0);
    let theta = phase - from_tail * TAU * 0.85;
    theta.sin() * wave_weight(from_tail)
}

pub fn wave_offsets(phase: f32) -> [f32; WAVE_SAMPLES] {
    let mut offsets = [0.0; WAVE_SAMPLES];
    let last = (WAVE_SAMPLES - 1) as f32;
    for (index, sample) in offsets.iter_mut().enumerate() {
        *sample = wave_sample(index as f32 / last, phase);
    }
    offsets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tail_moves_more_than_the_head() {
        assert!(wave_weight(0.0) > wave_weight(1.0));
        assert!(wave_weight(0.0) <= 1.0);
        assert!(wave_weight(1.0) > 0.0);
    }

    #[test]
    fn offsets_vary_along_the_body() {
        let offsets = wave_offsets(0.7);
        assert_eq!(offsets.len(), WAVE_SAMPLES);
        let first = offsets[0];
        assert!(offsets.iter().any(|sample| (sample - first).abs() > 0.05));
        assert!(offsets.iter().all(|sample| sample.abs() <= 1.0));
    }
}
