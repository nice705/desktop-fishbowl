use fishbowl_core::Bounds;
use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::runtime::Shared;

struct WorkArea {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

pub fn place(window: &WebviewWindow, shared: &Shared) -> tauri::Result<()> {
    if let Some(area) = primary_work_area(window) {
        let _ = window.set_position(PhysicalPosition::new(area.x, area.y));
        let _ = window.set_size(PhysicalSize::new(area.width, area.height));
        shared.bump(|live| {
            fishbowl_core::refit(
                &mut live.app,
                Bounds::new(area.width as f32, area.height as f32),
            );
        });
    }
    enforce(window)
}

pub fn enforce(window: &WebviewWindow) -> tauri::Result<()> {
    window.set_background_color(Some(tauri::window::Color(0, 0, 0, 0)))?;
    window.set_focusable(false)?;
    window.set_always_on_top(true)?;
    window.set_ignore_cursor_events(true)?;
    Ok(())
}

fn primary_work_area(window: &WebviewWindow) -> Option<WorkArea> {
    let monitor = window
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| {
            window
                .available_monitors()
                .ok()
                .and_then(|monitors| monitors.into_iter().next())
        })?;
    let area = monitor.work_area();
    if area.size.width == 0 || area.size.height == 0 {
        return None;
    }
    Some(WorkArea {
        x: area.position.x,
        y: area.position.y,
        width: area.size.width,
        height: area.size.height,
    })
}
