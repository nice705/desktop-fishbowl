use std::sync::Arc;
use std::time::Instant;

use base64::Engine;
use fishbowl_core::{advance, frame_wait, project, FrameWait, SwimMemory, XorShift64};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::runtime::Shared;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEvent {
    revision: u64,
    data_url: String,
}

pub fn spawn(app: AppHandle, shared: Arc<Shared>) {
    std::thread::Builder::new()
        .name("swim".into())
        .spawn(move || run(app, shared))
        .expect("swim thread");
}

fn run(app: AppHandle, shared: Arc<Shared>) {
    let mut memory = SwimMemory::idle();
    let mut rng = XorShift64::from_clock();
    let mut sent_revision = 0u64;

    loop {
        let frame_started = Instant::now();
        let (frame, sprite, parked, seen_epoch) = {
            let mut live = shared.lock();
            if live.quit {
                break;
            }
            let stepped = advance(&mut live.app, &mut memory, &mut rng);
            live.wave_phase = memory.wave_phase;
            let frame = project(&live.app, memory.wave_phase);
            let sprite = live.app.fish.as_ref().and_then(|fish| {
                if fish.revision == sent_revision {
                    None
                } else {
                    Some((fish.revision, fish.sprite_path.clone()))
                }
            });
            let parked = !stepped;
            let seen_epoch = live.epoch;
            (frame, sprite, parked, seen_epoch)
        };

        if let Some((revision, path)) = sprite {
            if let Ok(bytes) = std::fs::read(&path) {
                let _ = app.emit(
                    "fishbowl-sprite",
                    SpriteEvent {
                        revision,
                        data_url: data_url(&bytes),
                    },
                );
                sent_revision = revision;
            }
        }
        let _ = app.emit("fishbowl-frame", &frame);

        if parked {
            let live = shared.lock();
            if live.quit {
                break;
            }
            let _live = shared.wait_while(live, |live| {
                !live.quit
                    && live.epoch == seen_epoch
                    && (live.app.paused || live.app.fish.is_none())
            });
        } else {
            match frame_wait(false, true, frame_started.elapsed()) {
                FrameWait::Sleep(duration) => std::thread::sleep(duration),
                FrameWait::Park => {}
            }
        }
    }
}

#[tauri::command]
pub fn bootstrap(shared: tauri::State<'_, Arc<Shared>>) -> Bootstrap {
    let live = shared.lock();
    let frame = project(&live.app, live.wave_phase);
    let sprite = live
        .app
        .fish
        .as_ref()
        .map(|fish| (fish.revision, fish.sprite_path.clone()));
    drop(live);
    let sprite = sprite.and_then(|(revision, path)| {
        std::fs::read(path).ok().map(|bytes| SpriteEvent {
            revision,
            data_url: data_url(&bytes),
        })
    });
    Bootstrap { frame, sprite }
}

#[derive(Clone, Serialize)]
pub(crate) struct Bootstrap {
    frame: fishbowl_core::Frame,
    sprite: Option<SpriteEvent>,
}

fn data_url(bytes: &[u8]) -> String {
    let mut url = String::from("data:image/png;base64,");
    base64::engine::general_purpose::STANDARD.encode_string(bytes, &mut url);
    url
}
