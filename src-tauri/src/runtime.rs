use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use fishbowl_core::AppState;

pub struct Live {
    pub app: AppState,
    /// Last visual wave clock. The swim thread writes it. Pose integration does not.
    pub wave_phase: f32,
    pub epoch: u64,
    pub quit: bool,
}

pub struct Shared {
    inner: Mutex<Live>,
    wake: Condvar,
}

impl Shared {
    pub fn new(app: AppState) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Live {
                app,
                wave_phase: 0.0,
                epoch: 0,
                quit: false,
            }),
            wake: Condvar::new(),
        })
    }

    pub fn lock(&self) -> MutexGuard<'_, Live> {
        self.inner.lock().unwrap_or_else(|err| err.into_inner())
    }

    pub fn bump<R>(&self, change: impl FnOnce(&mut Live) -> R) -> R {
        let mut live = self.lock();
        let result = change(&mut live);
        live.epoch = live.epoch.wrapping_add(1);
        drop(live);
        self.wake.notify_all();
        result
    }

    pub fn wait_while<'a>(
        &self,
        mut live: MutexGuard<'a, Live>,
        mut parked: impl FnMut(&Live) -> bool,
    ) -> MutexGuard<'a, Live> {
        while parked(&live) {
            live = self.wake.wait(live).unwrap_or_else(|err| err.into_inner());
        }
        live
    }
}
