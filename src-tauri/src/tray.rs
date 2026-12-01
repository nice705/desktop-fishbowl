use std::path::PathBuf;
use std::sync::Arc;

use fishbowl_core::ImportError;
use tauri::menu::MenuItem;
use tauri::tray::TrayIconBuilder;
use tauri::{menu::Menu, AppHandle, Wry};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use crate::icon;
use crate::runtime::Shared;

const ADD: &str = "add";
const PAUSE: &str = "pause";
const QUIT: &str = "quit";

pub fn install(
    app: &tauri::App,
    shared: &Arc<Shared>,
    data_dir: PathBuf,
) -> tauri::Result<MenuItem<Wry>> {
    let add = MenuItem::with_id(app, ADD, "添加鱼", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, PAUSE, "暂停", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT, "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&add, &pause, &quit])?;
    let pause_for_events = pause.clone();
    let shared_for_events = Arc::clone(shared);
    let icon = tauri::image::Image::new_owned(icon::tray_rgba(), 32, 32);

    TrayIconBuilder::with_id("tray")
        .icon(icon)
        .tooltip("桌面鱼缸")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            ADD => pick_fish(app, &shared_for_events, &data_dir),
            PAUSE => {
                let paused = shared_for_events.bump(|live| live.app.toggle_pause());
                if let Err(err) =
                    pause_for_events.set_text(if paused { "继续" } else { "暂停" })
                {
                    eprintln!("desktop-fishbowl could not update the tray label: {err}");
                }
            }
            QUIT => {
                shared_for_events.bump(|live| live.quit = true);
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(pause)
}

fn pick_fish(app: &AppHandle, shared: &Arc<Shared>, data_dir: &std::path::Path) {
    let app = app.clone();
    let shared = Arc::clone(shared);
    let data_dir = data_dir.to_path_buf();
    app.dialog()
        .file()
        .add_filter("PNG", &["png"])
        .set_title("添加鱼")
        .pick_file(move |picked| {
            std::thread::spawn(move || match picked {
                None => {}
                Some(picked) => match picked.into_path() {
                    Ok(path) => match fishbowl_core::import_png(&data_dir, &path) {
                        Ok(sprite) => {
                            shared.bump(|live| {
                                live.app
                                    .replace_fish(sprite.path, sprite.width, sprite.height);
                            });
                        }
                        Err(err) => tell(&app, message(&err)),
                    },
                    Err(_) => tell(&app, "请选择本机上的 PNG 文件。"),
                },
            });
        });
}

fn tell(app: &AppHandle, text: &str) {
    app.dialog()
        .message(text)
        .title("桌面鱼缸")
        .kind(MessageDialogKind::Info)
        .blocking_show();
}

fn message(err: &ImportError) -> &'static str {
    match err {
        ImportError::Decode | ImportError::Empty => "这张图片无法作为 PNG 解码。",
        ImportError::NoAlpha => "这张 PNG 没有透明通道。请选择已经抠好背景的图。",
        ImportError::NoTransparency => "这张 PNG 的背景不是透明的。",
        ImportError::NoVisiblePixels => "这张 PNG 里没有可见的鱼。",
        ImportError::TooLarge => "这张图片太大了。",
        ImportError::Io(_) => "无法把图片保存到本机应用数据目录。",
    }
}
