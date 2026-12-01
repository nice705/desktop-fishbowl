mod icon;
mod overlay;
mod runtime;
mod swim_loop;
mod tray;

use std::path::PathBuf;

use fishbowl_core::{load_sprite, AppState, Bounds};
use runtime::Shared;
use tauri::{Manager, WindowEvent};

pub fn run(data_dir: PathBuf) {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![swim_loop::bootstrap])
        .setup(move |app| {
            let shared = Shared::new(AppState::new(Bounds::new(1280.0, 720.0)));
            app.manage(std::sync::Arc::clone(&shared));
            let window = app
                .get_webview_window("overlay")
                .ok_or_else(|| -> Box<dyn std::error::Error> { "missing overlay window".into() })?;
            overlay::enforce(&window)?;
            overlay::place(&window, &shared)?;
            if let Some(sprite) = load_sprite(&data_dir) {
                shared.bump(|live| {
                    live.app
                        .replace_fish(sprite.path, sprite.width, sprite.height);
                });
            }
            tray::install(app, &shared, data_dir)?;

            let events_window = window.clone();
            let events_shared = std::sync::Arc::clone(&shared);
            let close_shared = std::sync::Arc::clone(&shared);
            let close_app = app.handle().clone();
            window.on_window_event(move |event| match event {
                WindowEvent::ScaleFactorChanged { .. } => {
                    let _ = overlay::place(&events_window, &events_shared);
                }
                WindowEvent::CloseRequested { .. } => {
                    close_shared.bump(|live| live.quit = true);
                    close_app.exit(0);
                }
                _ => {}
            });

            swim_loop::spawn(app.handle().clone(), shared);
            overlay::enforce(&window)?;
            window.show()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("desktop-fishbowl failed to start");
}
