//! Frame pacing. Pause and an empty tank park the loop. They do not spin.

use std::time::Duration;

/// 1/30 s. Integer nanoseconds stay just under a true 30 Hz so the cap is "about 30".
pub const FRAME_INTERVAL: Duration = Duration::from_nanos(33_333_333);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameWait {
    Sleep(Duration),
    Park,
}

pub fn frame_wait(paused: bool, has_fish: bool, work: Duration) -> FrameWait {
    if paused || !has_fish {
        FrameWait::Park
    } else if work >= FRAME_INTERVAL {
        FrameWait::Sleep(Duration::from_millis(1))
    } else {
        FrameWait::Sleep(FRAME_INTERVAL.saturating_sub(work))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_is_about_30hz() {
        let hz = 1.0 / FRAME_INTERVAL.as_secs_f64();
        assert!((hz - 30.0).abs() < 0.05, "{hz}");
    }

    #[test]
    fn paused_or_empty_parks() {
        assert_eq!(frame_wait(true, true, Duration::ZERO), FrameWait::Park);
        assert_eq!(
            frame_wait(false, false, Duration::from_millis(1)),
            FrameWait::Park
        );
    }

    #[test]
    fn swimming_sleeps_the_rest_of_the_frame() {
        match frame_wait(false, true, Duration::from_millis(5)) {
            FrameWait::Sleep(duration) => {
                let ms = duration.as_secs_f64() * 1000.0;
                assert!(ms > 20.0 && ms < 35.0, "{ms}");
            }
            FrameWait::Park => panic!("a swimming fish should keep the frame clock"),
        }
    }

    #[test]
    fn an_overrun_frame_still_yields() {
        match frame_wait(false, true, Duration::from_millis(80)) {
            FrameWait::Sleep(duration) => assert!(duration >= Duration::from_millis(1)),
            FrameWait::Park => panic!("overrun is not pause"),
        }
    }
}
