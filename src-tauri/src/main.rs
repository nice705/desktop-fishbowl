#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let data_dir = fishbowl_core::resolve_app_data_dir();
    let lock_path = fishbowl_core::instance_lock_path(&data_dir);
    match fishbowl_core::try_lock(&lock_path) {
        Ok(Some(_guard)) => desktop_fishbowl_lib::run(data_dir),
        Ok(None) => {
            // The running instance keeps the overlay. Do not stack a second one.
            std::process::exit(0);
        }
        Err(err) => {
            eprintln!("desktop-fishbowl could not lock its app data directory: {err}");
            std::process::exit(1);
        }
    }
}
