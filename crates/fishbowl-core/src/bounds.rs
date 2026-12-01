/// Overlay size in physical pixels. The origin is the top-left of the work area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub width: f32,
    pub height: f32,
}

impl Bounds {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width: finite_positive(width),
            height: finite_positive(height),
        }
    }
}

fn finite_positive(value: f32) -> f32 {
    if value.is_finite() && value >= 1.0 {
        value
    } else {
        1.0
    }
}
